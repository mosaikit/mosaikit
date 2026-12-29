//! The public feed and the events of what is public (requests R17 and R18 of the public Home).
//!
//! A **service key** belongs to a tenant and is made by its Tenant Manager: a machine (a product that builds a catalog
//! protocol such as CSW or OGC API Records, a service that opens or closes a map) holds it. It reads the feed and, when
//! the key has a `webhook_url`, receives the events.
//!
//! The **feed** lists what a visitor can see (the same set as the Home, descendants of a published folder included):
//! `snapshot` pages through all of it, `changes` returns what happened after a cursor. Every publication,
//! withdrawal, change of the sheet and removal is a row of `core.public_changes` (`seq` is the cursor); an item that
//! is no longer public comes back as a **tombstone** (`op = delete`), however it stopped being public.
//!
//! The **events** are the same rows pushed to the webhook of each key: `POST` with a JSON body, signed with
//! `X-Mosaikit-Signature: sha256=<hmac>` (key: the SHA-256 of the service key as hex, text of the hex; body: the bytes
//! sent). Delivery is *at least once*: a delivery that fails is tried again with a growing wait (10 s doubling, 9
//! tries), so the receiver must accept a repeated `seq`; the events of one item are sent in the order of `seq`
//! (a later event of the item waits while an earlier one is being retried).

use std::sync::{Arc, Weak};
use std::time::Duration;

use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use serde::Serialize;
use serde_json::{json, Map, Value};
use sha2::Sha256;
use uuid::Uuid;

use crate::acl::{self, Level};
use crate::util::{random_token, sha256};
use crate::{events, Caller, Error, Kernel, Result};

const PREFIX: &str = "msk_svc_";
/// tries of a delivery (the first included) and the first wait between two
const TRIES: i32 = 9;
const FIRST_WAIT: i64 = 10;
/// the largest page of the feed
pub const MAX_PAGE: i64 = 200;

#[derive(Debug, Clone, Serialize)]
pub struct KeyInfo {
    pub id: Uuid,
    pub name: String,
    /// the first characters of the key, to tell keys apart
    pub prefix: String,
    pub webhook_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub revoked: bool,
}

fn manager(c: &Caller) -> Result<()> {
    if c.anon || !c.is_manager() {
        return Err(Error::forbidden("only the Tenant Managers handle service keys"));
    }
    Ok(())
}

fn key_info(r: &mosaikit_db::Row) -> KeyInfo {
    KeyInfo {
        id: r.get(0),
        name: r.get(1),
        prefix: r.get(2),
        webhook_url: r.get(3),
        created_at: r.get(4),
        last_used_at: r.get(5),
        revoked: r.get::<Option<DateTime<Utc>>, _>(6).is_some(),
    }
}

const KEY_COLS: &str = "id, name, prefix, webhook_url, created_at, last_used_at, revoked_at";

pub async fn list_keys(k: &Kernel, c: &Caller) -> Result<Vec<KeyInfo>> {
    manager(c)?;
    let rows = mosaikit_db::query(format!(
        "select {KEY_COLS} from core.feed_keys where tenant_id = $1 order by created_at"
    ))
    .bind(c.tenant.tenant_id)
    .fetch_all(&k.db)
    .await?;
    Ok(rows.iter().map(key_info).collect())
}

/// Makes a key. The secret is returned once and never stored (only its hash).
pub async fn create_key(
    k: &Kernel,
    c: &Caller,
    name: &str,
    webhook_url: Option<&str>,
) -> Result<(KeyInfo, String)> {
    manager(c)?;
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(Error::bad("the name of the key is needed (80 characters at most)"));
    }
    let webhook = webhook_url.map(str::trim).filter(|u| !u.is_empty());
    if let Some(u) = webhook {
        let parsed = url::Url::parse(u).map_err(|_| Error::bad("the address of the webhook is not valid"))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(Error::bad("the address of the webhook must be http or https"));
        }
    }
    let token = format!("{PREFIX}{}", random_token(24));
    let id = Uuid::new_v4();
    mosaikit_db::query(
        "insert into core.feed_keys (id, tenant_id, name, prefix, key_hash, webhook_url, created_by)
         values ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(c.tenant.tenant_id)
    .bind(name)
    .bind(&token[..PREFIX.len() + 4])
    .bind(hex::encode(sha256(token.as_bytes())))
    .bind(webhook)
    .bind(c.user.user_id)
    .execute(&k.db)
    .await?;
    events::record(
        k,
        Some(c.tenant.tenant_id),
        Some(c.user.user_id),
        None,
        None,
        "feed_key.create",
        json!({ "name": name }),
    )
    .await;
    let row = mosaikit_db::query(format!("select {KEY_COLS} from core.feed_keys where id = $1"))
        .bind(id)
        .fetch_one(&k.db)
        .await?;
    Ok((key_info(&row), token))
}

pub async fn revoke_key(k: &Kernel, c: &Caller, id: Uuid) -> Result<()> {
    manager(c)?;
    let n = mosaikit_db::query(
        "update core.feed_keys set revoked_at = $3 where id = $1 and tenant_id = $2 and revoked_at is null",
    )
    .bind(id)
    .bind(c.tenant.tenant_id)
    .bind(Utc::now())
    .execute(&k.db)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(Error::not_found("no such key"));
    }
    mosaikit_db::query("delete from core.event_deliveries where key_id = $1 and delivered_at is null")
        .bind(id)
        .execute(&k.db)
        .await?;
    events::record(
        k,
        Some(c.tenant.tenant_id),
        Some(c.user.user_id),
        None,
        None,
        "feed_key.revoke",
        json!({ "id": id }),
    )
    .await;
    Ok(())
}

/// The tenant of a service key (`Authorization: Bearer msk_svc_...`), or `Unauthorized`.
pub async fn authenticate(k: &Kernel, token: &str) -> Result<(Uuid, Uuid)> {
    if !token.starts_with(PREFIX) {
        return Err(Error::unauthorized("a service key is needed"));
    }
    let row = mosaikit_db::query(
        "select id, tenant_id from core.feed_keys where key_hash = $1 and revoked_at is null",
    )
    .bind(hex::encode(sha256(token.as_bytes())))
    .fetch_optional(&k.db)
    .await?
    .ok_or_else(|| Error::unauthorized("the service key is not valid"))?;
    let id: Uuid = row.get(0);
    mosaikit_db::query("update core.feed_keys set last_used_at = $2 where id = $1")
        .bind(id)
        .bind(Utc::now())
        .execute(&k.db)
        .await?;
    Ok((id, row.get(1)))
}

// ---------------------------------------------------------------------------------------------- changes and events

/// What happened to an item that is (or was) public.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Upsert,
    Delete,
}

impl Op {
    fn as_str(self) -> &'static str {
        match self {
            Op::Upsert => "upsert",
            Op::Delete => "delete",
        }
    }
}

/// Writes the change of each item (and queues the event for every key with a webhook). `reason` says why: `publish`,
/// `unpublish`, `withdraw`, `sheet`, `delete`... Errors are logged, never returned: a change of the feed must not
/// undo the action that caused it.
pub async fn record(k: &Kernel, tenant: Uuid, plugin_id: &str, rids: &[Uuid], op: Op, reason: &str) {
    if let Err(e) = try_record(k, tenant, plugin_id, rids, op, reason).await {
        tracing::warn!("feed: the change of {} items was not recorded: {e}", rids.len());
    }
}

/// Like [`record`] for a change somebody made: the plugin that owns the item is told too, when its manifest has
/// `[publication] on_change = true` (the logic answers the hook `public_changed` with `values: { op, reason }`).
pub async fn record_by(
    k: &Kernel,
    c: &Caller,
    plugin_id: &str,
    kind: &str,
    rids: &[Uuid],
    op: Op,
    reason: &str,
) {
    record(k, c.tenant.tenant_id, plugin_id, rids, op, reason).await;
    let Some(p) = k.plugins.get(plugin_id) else { return };
    if !p.manifest.publication.on_change || p.module.is_none() {
        return;
    }
    for rid in rids {
        let run = async {
            let tx = k.db.begin_plugin_read(&p.id, &c.ctx()).await?;
            let msg = json!({
                "abi": 1, "kind": "hook", "hook": "public_changed", "resource": kind, "id": rid.to_string(),
                "values": { "op": op.as_str(), "reason": reason }, "previous": null,
                "ctx": crate::host::ctx_json(c, &p.id),
            });
            let mut notes = crate::host::Deferred::default();
            crate::host::run(k, c, &p, tx, msg, crate::host::FUEL_HOOK, 0, &mut notes).await.map(|_| ())
        };
        if let Err(e) = run.await {
            tracing::warn!("feed: the plugin {plugin_id} did not take the event of {rid}: {e}");
        }
    }
}

async fn try_record(
    k: &Kernel,
    tenant: Uuid,
    plugin_id: &str,
    rids: &[Uuid],
    op: Op,
    reason: &str,
) -> Result<()> {
    if rids.is_empty() {
        return Ok(());
    }
    let hooks = mosaikit_db::query(
        "select id from core.feed_keys where tenant_id = $1 and revoked_at is null and webhook_url is not null",
    )
    .bind(tenant)
    .fetch_all(&k.db)
    .await?;
    let slug: String = mosaikit_db::query_scalar("select slug from core.tenants where id = $1")
        .bind(tenant)
        .fetch_one(&k.db)
        .await?;
    for rid in rids {
        mark(k, tenant, *rid, op).await?;
        let seq: i64 = mosaikit_db::query_scalar(
            "insert into core.public_changes (tenant_id, resource_id, plugin_id, op, reason, at)
             values ($1, $2, $3, $4, $5, $6) returning seq",
        )
        .bind(tenant)
        .bind(*rid)
        .bind(plugin_id)
        .bind(op.as_str())
        .bind(reason)
        .bind(Utc::now())
        .fetch_one(&k.db)
        .await?;
        for h in &hooks {
            let payload = json!({
                "seq": seq, "tenant": slug, "id": rid, "op": op.as_str(), "reason": reason, "plugin": plugin_id,
            });
            mosaikit_db::query(
                "insert into core.event_deliveries (key_id, change_seq, payload, next_at) values ($1, $2, $3, $4)",
            )
            .bind(h.get::<Uuid, _>(0))
            .bind(seq)
            .bind(payload.to_string())
            .bind(Utc::now())
            .execute(&k.db)
            .await?;
        }
    }
    Ok(())
}

/// Keeps what the feed said about an item (a fingerprint while it is public, nothing once it is withdrawn).
async fn mark(k: &Kernel, tenant: Uuid, rid: Uuid, op: Op) -> Result<()> {
    mosaikit_db::query("delete from core.public_state where resource_id = $1")
        .bind(rid)
        .execute(&k.db)
        .await?;
    if op == Op::Upsert {
        if let Some(f) = fingerprint(k, rid).await? {
            mosaikit_db::query(
                "insert into core.public_state (resource_id, tenant_id, fingerprint) values ($1, $2, $3)",
            )
            .bind(rid)
            .bind(tenant)
            .bind(f)
            .execute(&k.db)
            .await?;
        }
    }
    Ok(())
}

/// What makes the public face of an item change: its title and date, its public sheet.
async fn fingerprint(k: &Kernel, rid: Uuid) -> Result<Option<String>> {
    let Some(r) = mosaikit_db::query(
        "select title, updated_at from core.resources where id = $1 and deleted_at is null",
    )
    .bind(rid)
    .fetch_optional(&k.db)
    .await?
    else {
        return Ok(None);
    };
    let (title, at): (String, DateTime<Utc>) = (r.get(0), r.get(1));
    let v: Option<i32> = mosaikit_db::query_scalar(
        "select version from core.resource_metadata_published where resource_id = $1",
    )
    .bind(rid)
    .fetch_optional(&k.db)
    .await?;
    Ok(Some(hex::encode(sha256(format!("{title}|{}|{}", at.to_rfc3339(), v.unwrap_or(0)).as_bytes()))))
}

/// The items below `rid` and `rid` itself, for the changes of a folder that is published or withdrawn.
pub async fn with_descendants(k: &Kernel, rid: Uuid, scope: crate::public_home::Scope) -> Vec<Uuid> {
    let mut all = vec![rid];
    let level = scope == crate::public_home::Scope::Level;
    let rows = if level {
        mosaikit_db::query("select id from core.resources where parent_id = $1 and deleted_at is null")
            .sqlite("select id from core_resources where deleted_at is null and parent_id = ?1")
    } else {
        mosaikit_db::query("select id from core.resources where $1 = any(ancestors) and deleted_at is null")
            .sqlite(
                "select id from core_resources where deleted_at is null
           and ?1 in (select value from json_each(ancestors))",
            )
    }
    .bind(rid)
    .fetch_all(&k.db)
    .await
    .unwrap_or_default();
    all.extend(rows.iter().map(|r| r.get::<Uuid, _>(0)));
    all
}

// ------------------------------------------------------------------------------------------------------- the feed

async fn anonymous_of(k: &Kernel, tenant: Uuid) -> Result<Option<Caller>> {
    let slug: String = mosaikit_db::query_scalar("select slug from core.tenants where id = $1")
        .bind(tenant)
        .fetch_one(&k.db)
        .await?;
    match crate::tenancy::anonymous(k, &slug).await {
        Ok(c) => Ok(Some(c)),
        Err(e) if matches!(e.kind, crate::Kind::Unauthorized | crate::Kind::Forbidden) => Ok(None),
        Err(e) => Err(e),
    }
}

/// An item of the feed, as DCAT-style JSON: the identity and dates of the item, its public sheet and its filter values.
/// `None` when the item is not (any more) visible to a visitor.
pub async fn item(k: &Kernel, anon: &Caller, rid: Uuid) -> Result<Option<Value>> {
    if acl::require_level(k, anon, rid, Level::Read).await.is_err() {
        return Ok(None);
    }
    let Some(r) = mosaikit_db::query(
        "select plugin_id, kind, title, created_at, updated_at from core.resources
         where id = $1 and tenant_id = $2 and deleted_at is null",
    )
    .bind(rid)
    .bind(anon.tenant.tenant_id)
    .fetch_optional(&k.db)
    .await?
    else {
        return Ok(None);
    };
    let (plugin, kind, title): (String, String, String) = (r.get(0), r.get(1), r.get(2));
    let (created, updated): (DateTime<Utc>, DateTime<Utc>) = (r.get(3), r.get(4));
    let mut attrs = Map::new();
    for a in
        mosaikit_db::query("select key, value from core.resource_attrs where resource_id = $1 order by key")
            .bind(rid)
            .fetch_all(&k.db)
            .await?
    {
        let v: String = a.get(1);
        if !v.is_empty() {
            attrs.insert(a.get::<String, _>(0), serde_json::from_str(&v).unwrap_or(Value::String(v)));
        }
    }
    let sheet = crate::metadata::published(k, rid).await?;
    let data = sheet.as_ref().map(|p| p["data"].clone()).unwrap_or_else(|| json!({}));
    let text = |key: &str| data.get(key).cloned().filter(|v| !v.is_null() && v != "");
    let mut dcat = Map::new();
    dcat.insert("dct:identifier".into(), json!(rid));
    dcat.insert("dct:title".into(), json!(title));
    dcat.insert("dct:issued".into(), json!(created));
    dcat.insert("dct:modified".into(), json!(updated));
    for (from, to) in [
        ("keywords", "dcat:keyword"),
        ("licence", "dct:license"),
        ("language", "dct:language"),
        ("bbox", "dct:spatial"),
        ("created", "dct:created"),
        ("updated", "dct:updated"),
    ] {
        if let Some(v) = text(from) {
            dcat.insert(to.into(), v);
        }
    }
    // the description is the property of the item itself, kept with its attributes
    if let Some(v) = attrs.get("description").filter(|v| *v != "") {
        dcat.insert("dct:description".into(), v.clone());
    }
    let contact: Map<String, Value> =
        [("name", "vcard:fn"), ("email", "vcard:hasEmail"), ("url", "vcard:hasURL")]
            .iter()
            .filter_map(|(f, t)| text(&format!("contact_{f}")).map(|v| ((*t).to_string(), v)))
            .collect();
    if !contact.is_empty() {
        dcat.insert("dcat:contactPoint".into(), Value::Object(contact));
    }
    // a folder with an `index.html` that the visitor may read is a site, not a collection: the page to open
    let site = if kind == "folder" { site_index(k, anon, rid).await? } else { None };
    Ok(Some(json!({
        "id": rid, "plugin": plugin, "kind": kind, "title": title, "created_at": created, "updated_at": updated,
        "dcat": dcat, "sheet": data, "attrs": attrs,
        "sheet_version": sheet.as_ref().map(|p| p["version"].clone()),
        "site": site.map(|index| json!({ "index": index })),
    })))
}

/// The `index.html` of a folder (a file directly inside it, the name matched without regard to case) when the
/// caller may read it.
async fn site_index(k: &Kernel, anon: &Caller, folder: Uuid) -> Result<Option<Uuid>> {
    let ids: Vec<Uuid> = mosaikit_db::query_scalar(
        "select id from core.resources
         where parent_id = $1 and tenant_id = $2 and kind = 'file' and lower(title) = 'index.html' and deleted_at is null",
    )
    .bind(folder)
    .bind(anon.tenant.tenant_id)
    .fetch_all(&k.db)
    .await?;
    for id in ids {
        if acl::require_level(k, anon, id, Level::Read).await.is_ok() {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

/// The cursor now: the `seq` after which the changes are still to come.
async fn head(k: &Kernel, tenant: Uuid) -> Result<i64> {
    Ok(mosaikit_db::query_scalar::<Option<i64>>(
        "select max(seq) from core.public_changes where tenant_id = $1",
    )
    .bind(tenant)
    .fetch_one(&k.db)
    .await?
    .unwrap_or(0))
}

/// All that is public, a page at a time (`offset`, `limit` of at most [`MAX_PAGE`]). The `cursor` of the first page is
/// the one to keep: ask `changes` with it afterwards.
pub async fn snapshot(k: &Kernel, tenant: Uuid, offset: i64, limit: i64) -> Result<Value> {
    let limit = limit.clamp(1, MAX_PAGE);
    let cursor = head(k, tenant).await?;
    let Some(anon) = anonymous_of(k, tenant).await? else {
        return Ok(
            json!({ "enabled": false, "cursor": cursor, "items": [], "total": 0, "next_offset": null }),
        );
    };
    let q = crate::catalog::CatalogQuery { deep: true, sort: "title".into(), ..Default::default() };
    let all = crate::catalog::catalog(k, &anon, &q).await?;
    let ids: Vec<Uuid> = all.items.iter().map(|i| i.id).collect();
    let total = ids.len() as i64;
    let mut items = Vec::new();
    for rid in ids.iter().skip(offset.max(0) as usize).take(limit as usize) {
        if let Some(i) = item(k, &anon, *rid).await? {
            items.push(i);
        }
    }
    let next = offset.max(0) + limit;
    Ok(json!({
        "enabled": true, "cursor": cursor, "items": items, "total": total,
        "next_offset": if next < total { json!(next) } else { Value::Null },
    }))
}

/// What happened after `cursor`, oldest first, at most `limit` changes. An item changed several times shows once, at its
/// last change; a withdrawn or removed item is a tombstone. `more`: ask again with the new `cursor`.
pub async fn changes(k: &Kernel, tenant: Uuid, cursor: i64, limit: i64) -> Result<Value> {
    let limit = limit.clamp(1, MAX_PAGE);
    let anon = anonymous_of(k, tenant).await?;
    let rows = mosaikit_db::query(
        "select c.seq, c.resource_id, c.reason, c.at from core.public_changes c
         where c.tenant_id = $1 and c.seq > $2
           and c.seq = (select max(c2.seq) from core.public_changes c2
                         where c2.resource_id = c.resource_id and c2.tenant_id = c.tenant_id)
         order by c.seq limit $3",
    )
    .bind(tenant)
    .bind(cursor)
    .bind(limit + 1)
    .fetch_all(&k.db)
    .await?;
    let more = rows.len() as i64 > limit;
    let mut out = Vec::new();
    let mut last = cursor;
    for r in rows.iter().take(limit as usize) {
        let (seq, rid): (i64, Uuid) = (r.get(0), r.get(1));
        last = seq;
        // the truth now decides: still public: the item; else a tombstone
        let now = match &anon {
            Some(a) => item(k, a, rid).await?,
            None => None,
        };
        out.push(match now {
            Some(i) => {
                json!({ "seq": seq, "op": "upsert", "id": rid, "reason": r.get::<String, _>(2), "item": i })
            }
            None => json!({ "seq": seq, "op": "delete", "id": rid, "reason": r.get::<String, _>(2) }),
        });
    }
    // with nothing to say the cursor still advances to the head, so a later call starts there
    if out.is_empty() {
        last = last.max(head(k, tenant).await?);
    }
    Ok(json!({ "enabled": anon.is_some(), "cursor": last, "more": more, "changes": out }))
}

/// Compares what is public now with what the feed last said, for every tenant that has or had public items, and records
/// the difference: an item that appeared, changed (title, date, public sheet) or is gone (removed, in the bin, moved
/// out of a published folder, public access turned off). Returns the number of changes. The worker runs it once a
/// minute; the hooks of publish, withdraw and sheet make their changes at once and are not repeated by it.
pub async fn reconcile(k: &Kernel) -> Result<usize> {
    let tenants = mosaikit_db::query(
        "select tenant_id from core.public_items union select tenant_id from core.public_state",
    )
    .fetch_all(&k.db)
    .await?;
    let mut n = 0;
    for t in tenants {
        let tenant: Uuid = t.get(0);
        let now: Vec<Uuid> = match anonymous_of(k, tenant).await? {
            Some(anon) => {
                let q = crate::catalog::CatalogQuery { deep: true, ..Default::default() };
                crate::catalog::catalog(k, &anon, &q).await?.items.iter().map(|i| i.id).collect()
            }
            None => Vec::new(),
        };
        let known =
            mosaikit_db::query("select resource_id, fingerprint from core.public_state where tenant_id = $1")
                .bind(tenant)
                .fetch_all(&k.db)
                .await?;
        let known: std::collections::HashMap<Uuid, String> =
            known.iter().map(|r| (r.get::<Uuid, _>(0), r.get::<String, _>(1))).collect();
        for rid in &now {
            let f = fingerprint(k, *rid).await?;
            match (known.get(rid), f) {
                (None, Some(_)) => {
                    record(k, tenant, "", &[*rid], Op::Upsert, "appeared").await;
                    n += 1;
                }
                (Some(old), Some(new)) if *old != new => {
                    record(k, tenant, "", &[*rid], Op::Upsert, "changed").await;
                    n += 1;
                }
                _ => {}
            }
        }
        let gone: Vec<Uuid> = known.keys().filter(|r| !now.contains(r)).copied().collect();
        for rid in gone {
            record(k, tenant, "", &[rid], Op::Delete, "gone").await;
            n += 1;
        }
    }
    Ok(n)
}

// ---------------------------------------------------------------------------------------------------- the webhooks

fn sign(key_hash: &str, body: &[u8]) -> String {
    let mut m = Hmac::<Sha256>::new_from_slice(key_hash.as_bytes()).expect("a key of any length");
    m.update(body);
    format!("sha256={}", hex::encode(m.finalize().into_bytes()))
}

/// Sends the deliveries that are due; returns how many were sent. Called by the worker, and by the tests.
pub async fn deliver(k: &Kernel) -> Result<usize> {
    let now = Utc::now();
    let due = mosaikit_db::query(
        "select d.id, d.payload, d.attempts, s.webhook_url, s.key_hash, d.change_seq, d.key_id
         from core.event_deliveries d join core.feed_keys s on s.id = d.key_id
         where d.delivered_at is null and d.next_at <= $1 and s.revoked_at is null and s.webhook_url is not null
         order by d.id limit 50",
    )
    .bind(now)
    .fetch_all(&k.db)
    .await?;
    let mut sent = 0;
    let mut stuck: Vec<(Uuid, String)> = Vec::new();
    for d in &due {
        let (id, payload, attempts): (i64, String, i32) = (d.get(0), d.get(1), d.get(2));
        let (url, key_hash, seq, key): (String, String, i64, Uuid) = (d.get(3), d.get(4), d.get(5), d.get(6));
        // the events of an item go in order: one that waits for its retry holds back the later ones of the same item
        let rid = serde_json::from_str::<Value>(&payload)
            .ok()
            .and_then(|v| v["id"].as_str().map(str::to_string))
            .unwrap_or_default();
        if stuck.iter().any(|(kid, r)| *kid == key && *r == rid) {
            continue;
        }
        let earlier: i64 = mosaikit_db::query_scalar(
            "select count(*) from core.event_deliveries e where e.key_id = $1 and e.delivered_at is null
               and e.change_seq < $2 and e.payload like $3 and e.id <> $4",
        )
        .bind(key)
        .bind(seq)
        .bind(format!("%\"id\":\"{rid}\"%"))
        .bind(id)
        .fetch_one(&k.db)
        .await?;
        if earlier > 0 {
            continue;
        }
        let headers = vec![
            ("X-Mosaikit-Signature".to_string(), sign(&key_hash, payload.as_bytes())),
            ("X-Mosaikit-Delivery".to_string(), format!("{id}")),
            ("Content-Type".to_string(), "application/json".to_string()),
        ];
        let sent_ok =
            crate::webfetch::request(k, reqwest::Method::POST, &url, &headers, Some(payload), 64 * 1024, &[])
                .await
                .map_err(|e| e.message)
                .and_then(|r| {
                    if (200..300).contains(&r.status) {
                        Ok(())
                    } else {
                        Err(format!("the receiver answered {}", r.status))
                    }
                });
        match sent_ok {
            Ok(()) => {
                mosaikit_db::query("update core.event_deliveries set delivered_at = $2, attempts = attempts + 1, last_error = null where id = $1")
                    .bind(id)
                    .bind(Utc::now())
                    .execute(&k.db)
                    .await?;
                sent += 1;
            }
            Err(why) => {
                let wait = FIRST_WAIT * (1i64 << attempts.min(12));
                let give_up = attempts + 1 >= TRIES;
                mosaikit_db::query("update core.event_deliveries set attempts = attempts + 1, next_at = $2, last_error = $3, delivered_at = $4 where id = $1")
                    .bind(id)
                    .bind(Utc::now() + chrono::Duration::seconds(wait))
                    .bind(why.chars().take(300).collect::<String>())
                    // a delivery given up is closed (never delivered: `last_error` says why)
                    .bind(if give_up { Some(Utc::now()) } else { None })
                    .execute(&k.db)
                    .await?;
                stuck.push((key, rid));
            }
        }
    }
    Ok(sent)
}

pub(crate) fn spawn_worker(k: &Arc<Kernel>) {
    let weak: Weak<Kernel> = Arc::downgrade(k);
    tokio::spawn(async move {
        let mut tick: u64 = 0;
        loop {
            tokio::time::sleep(Duration::from_secs(5)).await;
            let Some(k) = weak.upgrade() else { break };
            tick += 1;
            if tick.is_multiple_of(12) {
                if let Err(e) = reconcile(&k).await {
                    tracing::warn!("feed: reconciliation: {e}");
                }
            }
            if let Err(e) = deliver(&k).await {
                tracing::warn!("events of the public items: {e}");
            }
        }
    });
}
