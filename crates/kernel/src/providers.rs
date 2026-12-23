//! Resource providers (docs/architecture.md, "Resource providers"). An app lists, for other apps, things that are not
//! resources of the platform (layers of a map server, records of a registry): it declares `[[resource_provider]]` and its logic
//! answers the commands `resource.list`, `resource.describe` and `resource.open`. A reference is `{ provider, kind, id }`
//! (`provider` is the id of the plugin). The platform runs the commands as the caller (a person, a scheduled run, the ticket
//! of a run: always their own rights), keeps the index «where is it used» and offers the picker.

use serde_json::{json, Map, Value};
use uuid::Uuid;

use crate::acl::{self, Level};
use crate::{crud, Caller, Error, Kernel, Result};

/// Most rows of a list, most references of an item.
const MAX_ITEMS: usize = 200;
const MAX_REFS: usize = 500;
const MAX_TEXT: usize = 200;

/// The providers the caller may use: the plugins that are on, that the caller uses, with their declared kinds.
pub async fn providers(k: &Kernel, c: &Caller) -> Result<Value> {
    let mut plugins = k.plugins.list();
    plugins.sort_by(|a, b| a.id.cmp(&b.id));
    let mut out = Vec::new();
    for p in plugins {
        if p.manifest.resource_providers.is_empty()
            || !p.is_active()
            || crate::access::require(k, c, &p.id, crate::access::USE).await.is_err()
        {
            continue;
        }
        for d in &p.manifest.resource_providers {
            out.push(json!({ "provider": p.id, "plugin": p.manifest.name, "kind": d.kind, "label": d.label, "icon": d.icon }));
        }
    }
    Ok(Value::Array(out))
}

fn declared(k: &Kernel, provider: &str, kind: &str) -> Result<()> {
    let p = k.plugins.active(provider)?;
    if p.manifest.resource_providers.iter().any(|d| d.kind == kind) {
        Ok(())
    } else {
        Err(Error::not_found("the app does not list this kind").with_code("provider_unknown_kind"))
    }
}

fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or_default().chars().take(MAX_TEXT).collect()
}

/// One item as the picker shows it: only the fields of the contract, cut to size.
fn item(provider: &str, kind: &str, v: &Value) -> Option<Value> {
    let id = text(v, "id");
    if id.is_empty() {
        return None;
    }
    Some(json!({
        "provider": provider, "kind": kind, "id": id,
        "title": if text(v, "title").is_empty() { id.clone() } else { text(v, "title") },
        "subtitle": text(v, "subtitle"), "icon": text(v, "icon"), "updated_at": v.get("updated_at").cloned().unwrap_or(Value::Null),
    }))
}

/// `resource.list`: `{ q?, limit?, cursor? }` to `{ items: [{ id, title, subtitle?, icon?, updated_at? }], next? }`.
pub async fn list(
    k: &Kernel,
    c: &Caller,
    provider: &str,
    kind: &str,
    q: &str,
    limit: usize,
    cursor: Option<&str>,
) -> Result<Value> {
    declared(k, provider, kind)?;
    let limit = limit.clamp(1, MAX_ITEMS);
    let args = json!({ "kind": kind, "q": q.chars().take(MAX_TEXT).collect::<String>(), "limit": limit, "cursor": cursor });
    let out = crud::call(k, c, provider, "resource.list", args).await?;
    let items: Vec<Value> = out
        .get("items")
        .and_then(Value::as_array)
        .map(|a| a.iter().take(limit).filter_map(|v| item(provider, kind, v)).collect())
        .unwrap_or_default();
    Ok(json!({ "items": items, "next": out.get("next").and_then(Value::as_str) }))
}

/// `resource.describe`: `{ id }` to `{ id, title, description?, ... }` (what the plugin says, cut to size).
pub async fn describe(k: &Kernel, c: &Caller, provider: &str, kind: &str, id: &str) -> Result<Value> {
    declared(k, provider, kind)?;
    let out = crud::call(k, c, provider, "resource.describe", json!({ "kind": kind, "id": id })).await?;
    let mut m = Map::new();
    m.insert("provider".into(), json!(provider));
    m.insert("kind".into(), json!(kind));
    m.insert("id".into(), json!(id));
    for key in ["title", "subtitle", "description", "icon"] {
        m.insert(key.into(), json!(text(&out, key)));
    }
    for key in ["updated_at", "bbox", "attrs"] {
        if let Some(v) = out.get(key) {
            m.insert(key.into(), v.clone());
        }
    }
    Ok(Value::Object(m))
}

/// `resource.open`: `{ id }` to `{ route }` (a route inside the app) or `{ url }` (an address with http or https).
pub async fn open(k: &Kernel, c: &Caller, provider: &str, kind: &str, id: &str) -> Result<Value> {
    declared(k, provider, kind)?;
    let out = crud::call(k, c, provider, "resource.open", json!({ "kind": kind, "id": id })).await?;
    if let Some(u) = out.get("url").and_then(Value::as_str) {
        let ok = url::Url::parse(u).is_ok_and(|u| matches!(u.scheme(), "http" | "https"));
        if !ok {
            return Err(Error::bad("the app answered an address that is not http or https"));
        }
        return Ok(json!({ "url": u }));
    }
    match out.get("route").and_then(Value::as_str) {
        Some(r) if !r.is_empty() && r.len() <= 500 => Ok(json!({ "route": r, "provider": provider })),
        _ => Err(Error::bad("the app did not say how to open it")),
    }
}

/// A reference to something a provider lists.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, PartialEq, Eq)]
pub struct Ref {
    pub provider: String,
    pub kind: String,
    pub id: String,
}

/// Sets the references of an item (the whole list: what is not in it is dropped). The caller needs the write level on it.
pub async fn set_refs(k: &Kernel, c: &Caller, holder: Uuid, refs: &[Ref]) -> Result<()> {
    acl::require_level(k, c, holder, Level::Write).await?;
    if refs.len() > MAX_REFS {
        return Err(Error::bad(format!("at most {MAX_REFS} references per item")));
    }
    for r in refs {
        declared(k, &r.provider, &r.kind)?;
        if r.id.is_empty() || r.id.chars().count() > MAX_TEXT {
            return Err(Error::bad("a reference needs an id (200 characters at most)"));
        }
    }
    let mut tx = k.db.begin_app().await?;
    mosaikit_db::query("delete from core.resource_refs where holder_id = $1 and tenant_id = $2")
        .bind(holder)
        .bind(c.tenant.tenant_id)
        .execute(&mut *tx)
        .await?;
    for r in refs {
        mosaikit_db::query(
            "insert into core.resource_refs (tenant_id, holder_id, provider, kind, ref_id) values ($1, $2, $3, $4, $5)
             on conflict do nothing",
        )
        .bind(c.tenant.tenant_id)
        .bind(holder)
        .bind(&r.provider)
        .bind(&r.kind)
        .bind(&r.id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// The references of an item.
pub async fn refs_of(k: &Kernel, c: &Caller, holder: Uuid) -> Result<Vec<Ref>> {
    acl::require_level(k, c, holder, Level::Read).await?;
    let rows = mosaikit_db::query(
        "select provider, kind, ref_id from core.resource_refs where holder_id = $1 and tenant_id = $2 order by provider, kind, ref_id",
    )
    .bind(holder)
    .bind(c.tenant.tenant_id)
    .fetch_all(&k.db)
    .await?;
    Ok(rows.iter().map(|r| Ref { provider: r.get(0), kind: r.get(1), id: r.get(2) }).collect())
}

/// «Where is it used»: the items of the tenant that refer to the thing and that the caller can see (never the others, not even
/// their number).
pub async fn used_by(k: &Kernel, c: &Caller, provider: &str, kind: &str, id: &str) -> Result<Value> {
    let rows = mosaikit_db::query(
        "select r.holder_id from core.resource_refs r where r.tenant_id = $1 and r.provider = $2 and r.kind = $3 and r.ref_id = $4
         order by r.holder_id limit 1000",
    )
    .bind(c.tenant.tenant_id)
    .bind(provider)
    .bind(kind)
    .bind(id)
    .fetch_all(&k.db)
    .await?;
    let mut out = Vec::new();
    for row in rows {
        let rid: Uuid = row.get(0);
        if acl::require_level(k, c, rid, Level::Read).await.is_err() {
            continue;
        }
        if let Some(m) = mosaikit_db::query(
            "select plugin_id, kind, title from core.resources where id = $1 and tenant_id = $2 and deleted_at is null",
        )
        .bind(rid)
        .bind(c.tenant.tenant_id)
        .fetch_optional(&k.db)
        .await?
        {
            out.push(json!({ "id": rid, "plugin": m.get::<String, _>(0), "kind": m.get::<String, _>(1), "title": m.get::<String, _>(2) }));
        }
    }
    Ok(Value::Array(out))
}
