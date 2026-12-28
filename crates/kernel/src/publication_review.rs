//! Review of publications on the Home (a generic workflow of the kernel).
//!
//! When the tenant asks for review (`publication_review_required`, with a per-kind override), publishing an item
//! does not make it public: it creates a request. A reviewer (a Tenant Manager, or a person or group that holds the
//! permission to review publications) approves it, which publishes the item, or refuses it with a reason. The
//! reviewer reads the item while the request is open (`core.level_for`). A change of a published item asks again;
//! the item stays public meanwhile. The history of requests and decisions is `core.publication_requests` and the Log.
//!
//! States: `requested` -> `approved` | `refused` | `withdrawn`.

use crate::public_home::Scope;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::acl::{require_level, Level};
use crate::{events, Caller, Error, Kernel, Result, TenantSettings};

pub const MAX_REASON: usize = 500;

/// A request to publish, or to confirm the change of a published item, with its decision.
#[derive(Debug, Clone, Serialize)]
pub struct Request {
    pub id: Uuid,
    pub resource_id: Uuid,
    pub plugin_id: String,
    pub plugin: String,
    pub kind: String,
    pub title: String,
    pub requested_by: Option<Uuid>,
    pub requester: String,
    /// `publish` (first publication) or `change` (a published item was changed)
    pub request_type: String,
    /// `requested`, `approved`, `refused` or `withdrawn`
    pub state: String,
    pub reason: String,
    pub decided_by: Option<String>,
    pub decided_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// What publishing did: the item is public, or a request waits for a reviewer.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Published,
    Requested,
}

/// The tenant asks for a review of the items of this type (`plugin_id` and resource `kind`).
pub fn required_for(s: &TenantSettings, plugin_id: &str, kind: &str) -> bool {
    s.publication_review_kinds
        .get(&format!("{plugin_id}/{kind}"))
        .copied()
        .unwrap_or(s.publication_review_required)
}

/// Is the person a reviewer of the tenant (a Tenant Manager, or listed, or in a listed group)?
pub async fn is_reviewer(k: &Kernel, c: &Caller) -> Result<bool> {
    if c.anon {
        return Ok(false);
    }
    if c.is_manager() {
        return Ok(true);
    }
    let n: i64 = mosaikit_db::query_scalar(
        "select count(*) from core.publication_reviewers r
         where r.tenant_id = $1 and ((r.principal_type = 'user' and r.principal_id = $2)
            or (r.principal_type = 'group' and r.principal_id in
                  (select gm.group_id from core.group_members gm where gm.user_id = $2)))",
    )
    .sqlite(
        "select count(*) from core_publication_reviewers r
         where r.tenant_id = ?1 and ((r.principal_type = 'user' and r.principal_id = ?2)
            or (r.principal_type = 'group' and r.principal_id in
                  (select gm.group_id from core_group_members gm where gm.user_id = ?2)))",
    )
    .bind(c.tenant.tenant_id)
    .bind(c.user.user_id)
    .fetch_one(&k.db)
    .await?;
    Ok(n > 0)
}

/// The people to tell about a new request: the Tenant Managers and the listed reviewers, with the members of the
/// listed groups.
pub async fn reviewer_ids(k: &Kernel, tenant: Uuid) -> Result<Vec<Uuid>> {
    let rows = mosaikit_db::query(
        "select m.user_id from core.memberships m where m.tenant_id = $1 and m.role = 'tenant_manager'
         union
         select r.principal_id from core.publication_reviewers r where r.tenant_id = $1 and r.principal_type = 'user'
         union
         select gm.user_id from core.publication_reviewers r
           join core.group_members gm on gm.group_id = r.principal_id
           where r.tenant_id = $1 and r.principal_type = 'group'",
    )
    .sqlite(
        "select m.user_id from core_memberships m where m.tenant_id = ?1 and m.role = 'tenant_manager'
         union
         select r.principal_id from core_publication_reviewers r where r.tenant_id = ?1 and r.principal_type = 'user'
         union
         select gm.user_id from core_publication_reviewers r
           join core_group_members gm on gm.group_id = r.principal_id
           where r.tenant_id = ?1 and r.principal_type = 'group'",
    )
    .bind(tenant)
    .fetch_all(&k.db)
    .await?;
    Ok(rows.iter().map(|r| r.get::<Uuid, _>(0)).collect())
}

/// A reviewer of the tenant, for the settings page.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Reviewer {
    /// `user` or `group`
    pub principal_type: String,
    pub principal_id: Uuid,
    #[serde(default, skip_deserializing)]
    pub name: String,
}

/// The people and groups that review publications besides the Tenant Managers (Tenant Manager).
pub async fn reviewers(k: &Kernel, c: &Caller) -> Result<Vec<Reviewer>> {
    c.require_manager()?;
    let rows = mosaikit_db::query(
        "select r.principal_type, r.principal_id,
                coalesce(nullif(u.display_name, ''), u.username, g.name, '')
         from core.publication_reviewers r
         left join core.users u on r.principal_type = 'user' and u.id = r.principal_id
         left join core.groups g on r.principal_type = 'group' and g.id = r.principal_id
         where r.tenant_id = $1 order by 3",
    )
    .sqlite(
        "select r.principal_type, r.principal_id,
                coalesce(nullif(u.display_name, ''), u.username, g.name, '')
         from core_publication_reviewers r
         left join core_users u on r.principal_type = 'user' and u.id = r.principal_id
         left join core_groups g on r.principal_type = 'group' and g.id = r.principal_id
         where r.tenant_id = ?1 order by 3",
    )
    .bind(c.tenant.tenant_id)
    .fetch_all(&k.db)
    .await?;
    Ok(rows
        .iter()
        .map(|r| Reviewer { principal_type: r.get(0), principal_id: r.get(1), name: r.get(2) })
        .collect())
}

/// Sets the reviewers of the tenant (Tenant Manager). Only people and groups of the tenant are accepted.
pub async fn set_reviewers(k: &Kernel, c: &Caller, list: &[Reviewer]) -> Result<()> {
    c.require_manager()?;
    for r in list {
        let ok: i64 = match r.principal_type.as_str() {
            "user" => mosaikit_db::query_scalar(
                "select count(*) from core.memberships where tenant_id = $1 and user_id = $2",
            )
            .sqlite("select count(*) from core_memberships where tenant_id = ?1 and user_id = ?2"),
            "group" => {
                mosaikit_db::query_scalar("select count(*) from core.groups where tenant_id = $1 and id = $2")
                    .sqlite("select count(*) from core_groups where tenant_id = ?1 and id = ?2")
            }
            _ => return Err(Error::bad("a reviewer is a user or a group")),
        }
        .bind(c.tenant.tenant_id)
        .bind(r.principal_id)
        .fetch_one(&k.db)
        .await?;
        if ok == 0 {
            return Err(Error::bad("a reviewer must belong to the tenant"));
        }
    }
    mosaikit_db::query("delete from core.publication_reviewers where tenant_id = $1")
        .sqlite("delete from core_publication_reviewers where tenant_id = ?1")
        .bind(c.tenant.tenant_id)
        .execute(&k.db)
        .await?;
    for r in list {
        mosaikit_db::query(
            "insert into core.publication_reviewers (tenant_id, principal_type, principal_id) values ($1, $2, $3)
             on conflict do nothing",
        )
        .sqlite(
            "insert into core_publication_reviewers (tenant_id, principal_type, principal_id) values (?1, ?2, ?3)
             on conflict do nothing",
        )
        .bind(c.tenant.tenant_id)
        .bind(&r.principal_type)
        .bind(r.principal_id)
        .execute(&k.db)
        .await?;
    }
    events::record(
        k,
        Some(c.tenant.tenant_id),
        Some(c.user.user_id),
        None,
        None,
        "public.reviewers",
        json!({ "count": list.len() }),
    )
    .await;
    Ok(())
}

/// What the Reviews section and the share dialog need to know about the review in this tenant.
#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    /// the tenant asks for review for at least some items
    pub review_on: bool,
    pub is_reviewer: bool,
    /// requests waiting for a decision (all of them for a reviewer, the own ones for anybody else)
    pub pending: i64,
    /// review is on and nobody besides the Tenant Managers holds the permission
    pub only_managers: bool,
    /// a Tenant Manager sees this warning: review is on and there is no reviewer at all
    pub nobody: bool,
}

pub async fn summary(k: &Kernel, c: &Caller) -> Result<Summary> {
    let s = &c.tenant.settings;
    let review_on = s.publication_review_required || s.publication_review_kinds.values().any(|v| *v);
    let reviewer = is_reviewer(k, c).await?;
    let pending: i64 = if reviewer {
        mosaikit_db::query_scalar(
            "select count(*) from core.publication_requests where tenant_id = $1 and state = 'requested'",
        )
        .sqlite("select count(*) from core_publication_requests where tenant_id = ?1 and state = 'requested'")
        .bind(c.tenant.tenant_id)
        .fetch_one(&k.db)
        .await?
    } else {
        0
    };
    let extra = if c.is_manager() { reviewer_ids(k, c.tenant.tenant_id).await?.len() } else { 1 };
    Ok(Summary {
        review_on,
        is_reviewer: reviewer,
        pending,
        only_managers: review_on && extra <= 1,
        nobody: review_on && extra == 0,
    })
}

const SELECT_REQUEST: &str = "select q.id, q.resource_id, q.plugin_id, q.kind, q.title, q.requested_by,
        coalesce(nullif(u.display_name, ''), u.username, ''), q.request_type, q.state, q.reason,
        coalesce(nullif(d.display_name, ''), d.username), q.decided_at, q.created_at";

fn request_of(k: &Kernel, r: &mosaikit_db::Row) -> Request {
    let pid: String = r.get(2);
    Request {
        id: r.get(0),
        resource_id: r.get(1),
        plugin: k
            .plugins
            .get(&pid)
            .map(|p| p.manifest.contribution.label.clone())
            .unwrap_or_else(|| pid.clone()),
        plugin_id: pid,
        kind: r.get(3),
        title: r.get(4),
        requested_by: r.get(5),
        requester: r.get(6),
        request_type: r.get(7),
        state: r.get(8),
        reason: r.get(9),
        decided_by: r.get(10),
        decided_at: r.get(11),
        created_at: r.get(12),
    }
}

/// The open request of an item, if any.
async fn open_of(k: &Kernel, tenant: Uuid, rid: Uuid) -> Result<Option<Request>> {
    let sql = format!(
        "{SELECT_REQUEST} from core.publication_requests q
         left join core.users u on u.id = q.requested_by left join core.users d on d.id = q.decided_by
         where q.tenant_id = $1 and q.resource_id = $2 and q.state = 'requested'"
    );
    let lite = format!(
        "{SELECT_REQUEST} from core_publication_requests q
         left join core_users u on u.id = q.requested_by left join core_users d on d.id = q.decided_by
         where q.tenant_id = ?1 and q.resource_id = ?2 and q.state = 'requested'"
    );
    let row = mosaikit_db::query(sql).sqlite(lite).bind(tenant).bind(rid).fetch_optional(&k.db).await?;
    Ok(row.map(|r| request_of(k, &r)))
}

/// The latest request of an item (open or decided), for the page of the item.
pub async fn latest(k: &Kernel, c: &Caller, rid: Uuid) -> Result<Option<Request>> {
    require_level(k, c, rid, Level::Read).await?;
    let sql = format!(
        "{SELECT_REQUEST} from core.publication_requests q
         left join core.users u on u.id = q.requested_by left join core.users d on d.id = q.decided_by
         where q.tenant_id = $1 and q.resource_id = $2 order by q.created_at desc limit 1"
    );
    let lite = format!(
        "{SELECT_REQUEST} from core_publication_requests q
         left join core_users u on u.id = q.requested_by left join core_users d on d.id = q.decided_by
         where q.tenant_id = ?1 and q.resource_id = ?2 order by q.created_at desc limit 1"
    );
    let row =
        mosaikit_db::query(sql).sqlite(lite).bind(c.tenant.tenant_id).bind(rid).fetch_optional(&k.db).await?;
    Ok(row.map(|r| request_of(k, &r)))
}

async fn get(k: &Kernel, tenant: Uuid, id: Uuid) -> Result<Request> {
    let sql = format!(
        "{SELECT_REQUEST} from core.publication_requests q
         left join core.users u on u.id = q.requested_by left join core.users d on d.id = q.decided_by
         where q.tenant_id = $1 and q.id = $2"
    );
    let lite = format!(
        "{SELECT_REQUEST} from core_publication_requests q
         left join core_users u on u.id = q.requested_by left join core_users d on d.id = q.decided_by
         where q.tenant_id = ?1 and q.id = ?2"
    );
    mosaikit_db::query(sql)
        .sqlite(lite)
        .bind(tenant)
        .bind(id)
        .fetch_optional(&k.db)
        .await?
        .map(|r| request_of(k, &r))
        .ok_or_else(|| Error::not_found("no such request"))
}

/// Asks the logic of the plugin (when its manifest has `[publication]`): `can_publish` answers `{ ok, issues }`,
/// `describe_publication` answers `{ becomes_public }`. A plugin that does not answer is treated as ok.
async fn ask(k: &Kernel, c: &Caller, plugin_id: &str, kind: &str, rid: Uuid, hook: &str) -> Result<Value> {
    let Some(p) = k.plugins.get(plugin_id) else { return Ok(json!({})) };
    let on = match hook {
        "can_publish" => p.manifest.publication.can_publish,
        _ => p.manifest.publication.describe,
    };
    if !on || p.module.is_none() {
        return Ok(json!({}));
    }
    let tx = k.db.begin_plugin_read(&p.id, &c.ctx()).await?;
    let msg = json!({
        "abi": 1, "kind": "hook", "hook": hook, "resource": kind, "id": rid.to_string(),
        "values": {}, "previous": null, "ctx": crate::host::ctx_json(c, &p.id),
    });
    let mut notes = crate::host::Deferred::default();
    let (out, _tx) = crate::host::run(k, c, &p, tx, msg, crate::host::FUEL_HOOK, 0, &mut notes).await?;
    Ok(unwrap_values(out))
}

/// The Rust SDK wraps the answer of a hook as `{ "values": V }`: the answer is `V` itself, as the hooks
/// `can_publish` and `describe_publication` define it. A bare answer is left as it is.
fn unwrap_values(out: Value) -> Value {
    match out {
        Value::Object(mut m) if m.len() == 1 && m.get("values").is_some_and(Value::is_object) => {
            m.remove("values").unwrap_or(Value::Null)
        }
        other => other,
    }
}

/// The issues the plugin finds that keep an item from being published (none: it may), and where the item can be
/// completed (`link` of the answer, see [`link_of`]).
async fn issues(
    k: &Kernel,
    c: &Caller,
    plugin_id: &str,
    kind: &str,
    rid: Uuid,
) -> Result<(Vec<String>, Option<Value>)> {
    let out = ask(k, c, plugin_id, kind, rid, "can_publish").await?;
    if out.get("ok").and_then(Value::as_bool).unwrap_or(true) {
        return Ok((Vec::new(), None));
    }
    let list: Vec<String> = out
        .get("issues")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    let list =
        if list.is_empty() { vec!["the plugin does not allow publishing this item".into()] } else { list };
    // the way to complete the item only for a person who may edit it
    let link = if require_level(k, c, rid, Level::Write).await.is_ok() {
        link_of(&out, plugin_id, rid)
    } else {
        None
    };
    Ok((list, link))
}

/// The optional `link: { label, route }` of the answer of `can_publish`: where the person completes the item. `route`
/// is a place of the page of the plugin (`{id}` is replaced by the id of the item); anything else is dropped.
fn link_of(out: &Value, plugin_id: &str, rid: Uuid) -> Option<Value> {
    let l = out.get("link")?;
    let label = l.get("label")?.as_str()?.trim();
    let route = l.get("route")?.as_str()?.replace("{id}", &rid.to_string());
    if label.is_empty() || label.chars().count() > 80 || !mosaikit_mskp::is_place(&route) {
        return None;
    }
    Some(json!({ "plugin": plugin_id, "label": label, "route": route }))
}

/// Refuses with the list of issues when the plugin says the item cannot be published (error code `cannot_publish`;
/// `data.link` says where to complete the item, when the plugin knows and the person may edit it).
pub async fn check_can_publish(k: &Kernel, c: &Caller, plugin_id: &str, kind: &str, rid: Uuid) -> Result<()> {
    // the fields of the metadata sheet the plugin marks `required`
    crate::metadata::check_complete(k, plugin_id, kind, rid).await?;
    let (list, link) = issues(k, c, plugin_id, kind, rid).await?;
    if list.is_empty() {
        return Ok(());
    }
    let e =
        Error::bad(format!("the item cannot be published: {}", list.join("; "))).with_code("cannot_publish");
    Err(match link {
        Some(l) => e.with_data(json!({ "link": l })),
        None => e,
    })
}

/// What becomes public when the request is approved (the plugin tells; none: the title and the item itself).
pub async fn describe(k: &Kernel, c: &Caller, id: Uuid) -> Result<Vec<String>> {
    let r = get(k, c.tenant.tenant_id, id).await?;
    if !is_reviewer(k, c).await? && r.requested_by != Some(c.user.user_id) {
        return Err(Error::not_found("no such request"));
    }
    let out = ask(k, c, &r.plugin_id, &r.kind, r.resource_id, "describe_publication").await?;
    Ok(out
        .get("becomes_public")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_default())
}

fn note_to(
    c: &Caller,
    user: Uuid,
    rid: Uuid,
    title: String,
    body: String,
    code: &str,
    data: Value,
) -> crate::notify::New {
    crate::notify::New {
        user,
        tenant: Some(c.tenant.tenant_id),
        kind: crate::notify::NoteKind::Link,
        title,
        body,
        link: format!("#/t/{}/reviews", c.tenant.slug),
        source: "kernel".into(),
        resource: Some(rid),
        data: {
            let mut d = data;
            d["code"] = json!(code);
            d
        },
    }
}

fn who(c: &Caller) -> String {
    if c.user.display_name.is_empty() {
        c.user.username.clone()
    } else {
        c.user.display_name.clone()
    }
}

/// Creates a request for the item (the review is on for its type) and tells the reviewers. Asks the plugin first.
/// One open request per item: asking again returns it.
pub async fn request(k: &Kernel, c: &Caller, rid: Uuid, request_type: &str, scope: Scope) -> Result<Request> {
    let m = require_level(k, c, rid, Level::Manage).await?;
    if let Some(open) = open_of(k, c.tenant.tenant_id, rid).await? {
        return Ok(open);
    }
    check_can_publish(k, c, &m.plugin_id, &m.kind, rid).await?;
    let id = Uuid::new_v4();
    mosaikit_db::query(
        "insert into core.publication_requests (id, tenant_id, resource_id, plugin_id, kind, title, requested_by, request_type, scope)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .sqlite(
        "insert into core_publication_requests (id, tenant_id, resource_id, plugin_id, kind, title, requested_by, request_type, scope)
         values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
    )
    .bind(id)
    .bind(c.tenant.tenant_id)
    .bind(rid)
    .bind(&m.plugin_id)
    .bind(&m.kind)
    .bind(&m.title)
    .bind(c.user.user_id)
    .bind(request_type)
    .bind(scope.as_str())
    .execute(&k.db)
    .await?;
    events::record(
        k,
        Some(c.tenant.tenant_id),
        Some(c.user.user_id),
        Some(&m.plugin_id),
        Some(rid),
        "public.request",
        json!({ "request": id, "type": request_type }),
    )
    .await;
    let me = who(c);
    for u in reviewer_ids(k, c.tenant.tenant_id).await? {
        if u == c.user.user_id && !c.tenant.settings.publication_review_self {
            continue;
        }
        crate::notify::emit(
            k,
            note_to(
                c,
                u,
                rid,
                format!("{me} asks to publish «{}» on the Home", m.title),
                String::new(),
                "public.request",
                json!({ "by": me, "item": m.title }),
            ),
        )
        .await;
    }
    get(k, c.tenant.tenant_id, id).await
}

/// A published item was changed: the item stays public, and a reviewer is asked to confirm the change. No request
/// when the review is off for its type, or one is open already. Called by the data layer; failures are logged only.
pub async fn changed(k: &Kernel, c: &Caller, rid: Uuid, plugin_id: &str, kind: &str) {
    if !required_for(&c.tenant.settings, plugin_id, kind) {
        return;
    }
    let published: i64 = mosaikit_db::query_scalar(
        "select count(*) from core.public_items where resource_id = $1 and tenant_id = $2",
    )
    .sqlite("select count(*) from core_public_items where resource_id = ?1 and tenant_id = ?2")
    .bind(rid)
    .bind(c.tenant.tenant_id)
    .fetch_one(&k.db)
    .await
    .unwrap_or(0);
    if published == 0 {
        return;
    }
    if let Err(e) = request(k, c, rid, "change", Scope::Tree).await {
        tracing::warn!("request to confirm a change not made: {e}");
    }
}

/// Approves (`approve`) or refuses a request (a reason is required to refuse). Approving publishes the item; refusing a
/// change withdraws it from the Home (the content cannot go back to the version that was approved). The requester is told.
pub async fn decide(k: &Kernel, c: &Caller, id: Uuid, approve: bool, reason: &str) -> Result<Request> {
    if !is_reviewer(k, c).await? {
        return Err(Error::forbidden("only a reviewer decides on a publication").with_code("not_a_reviewer"));
    }
    let r = get(k, c.tenant.tenant_id, id).await?;
    if r.state != "requested" {
        return Err(Error::bad("the request has been decided already").with_code("already_decided"));
    }
    if r.requested_by == Some(c.user.user_id) && !c.tenant.settings.publication_review_self {
        return Err(
            Error::forbidden("another reviewer has to decide on your own request").with_code("own_request")
        );
    }
    let reason = reason.trim();
    if !approve && reason.is_empty() {
        return Err(Error::bad("a reason is required to refuse").with_code("reason_required"));
    }
    if reason.chars().count() > MAX_REASON {
        return Err(Error::bad(format!("the reason has at most {MAX_REASON} characters")));
    }
    if approve {
        // the plugin is asked again, as the reviewer, before the approval
        check_can_publish(k, c, &r.plugin_id, &r.kind, r.resource_id).await?;
        if r.request_type == "publish" {
            let scope: String =
                mosaikit_db::query_scalar("select scope from core.publication_requests where id = $1")
                    .bind(r.id)
                    .fetch_one(&k.db)
                    .await?;
            let scope = Scope::parse(&scope);
            crate::public_home::insert_public(k, c.tenant.tenant_id, r.resource_id, r.requested_by, scope)
                .await?;
            let all = crate::feed::with_descendants(k, r.resource_id, scope).await;
            crate::feed::record_by(k, c, &r.plugin_id, &r.kind, &all, crate::feed::Op::Upsert, "publish")
                .await;
        } else {
            // the changed sheet is the public one from now on
            crate::metadata::snapshot(k, r.resource_id).await?;
            crate::feed::record_by(
                k,
                c,
                &r.plugin_id,
                &r.kind,
                &[r.resource_id],
                crate::feed::Op::Upsert,
                "sheet",
            )
            .await;
        }
    } else if r.request_type == "change" {
        mosaikit_db::query("delete from core.public_items where resource_id = $1")
            .sqlite("delete from core_public_items where resource_id = ?1")
            .bind(r.resource_id)
            .execute(&k.db)
            .await?;
        crate::metadata::drop_published(k, r.resource_id).await?;
        let all = crate::feed::with_descendants(k, r.resource_id, Scope::Tree).await;
        crate::feed::record_by(k, c, &r.plugin_id, &r.kind, &all, crate::feed::Op::Delete, "refused").await;
    }
    let state = if approve { "approved" } else { "refused" };
    mosaikit_db::query(
        "update core.publication_requests set state = $2, reason = $3, decided_by = $4, decided_at = now() where id = $1",
    )
    .sqlite(
        "update core_publication_requests set state = ?2, reason = ?3, decided_by = ?4,
                decided_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') where id = ?1",
    )
    .bind(id)
    .bind(state)
    .bind(reason)
    .bind(c.user.user_id)
    .execute(&k.db)
    .await?;
    events::record(
        k,
        Some(c.tenant.tenant_id),
        Some(c.user.user_id),
        Some(&r.plugin_id),
        Some(r.resource_id),
        if approve { "public.approve" } else { "public.refuse" },
        json!({ "request": id, "type": r.request_type, "reason": reason }),
    )
    .await;
    if let Some(to) = r.requested_by {
        let me = who(c);
        let (title, code) = if approve {
            (format!("{me} approved «{}» for the Home", r.title), "public.approved")
        } else {
            (format!("{me} refused «{}» for the Home", r.title), "public.refused")
        };
        let body = if reason.is_empty() { String::new() } else { format!("Reason: {reason}") };
        crate::notify::emit(
            k,
            note_to(
                c,
                to,
                r.resource_id,
                title,
                body,
                code,
                json!({ "by": me, "item": r.title, "reason": reason }),
            ),
        )
        .await;
    }
    get(k, c.tenant.tenant_id, id).await
}

/// The author (or anyone with the manage level) takes back an open request. Returns whether there was one.
pub async fn withdraw_open(k: &Kernel, c: &Caller, rid: Uuid) -> Result<bool> {
    require_level(k, c, rid, Level::Manage).await?;
    let Some(open) = open_of(k, c.tenant.tenant_id, rid).await? else { return Ok(false) };
    mosaikit_db::query(
        "update core.publication_requests set state = 'withdrawn', decided_by = $2, decided_at = now() where id = $1",
    )
    .sqlite(
        "update core_publication_requests set state = 'withdrawn', decided_by = ?2,
                decided_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') where id = ?1",
    )
    .bind(open.id)
    .bind(c.user.user_id)
    .execute(&k.db)
    .await?;
    events::record(
        k,
        Some(c.tenant.tenant_id),
        Some(c.user.user_id),
        Some(&open.plugin_id),
        Some(rid),
        "public.request_withdrawn",
        json!({ "request": open.id }),
    )
    .await;
    Ok(true)
}

/// The filter of the page «Reviews».
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ListFilter {
    /// `todo` (open requests, default) or `decided`
    #[serde(default)]
    pub tab: String,
    #[serde(default)]
    pub plugin: String,
    #[serde(default)]
    pub kind: String,
    /// `approved`, `refused` or `withdrawn` (tab `decided`)
    #[serde(default)]
    pub decision: String,
    /// name of who decided or asked
    #[serde(default)]
    pub person: String,
    #[serde(default)]
    pub q: String,
    /// only the requests of the caller (every other person always gets only their own)
    #[serde(default)]
    pub mine: bool,
    #[serde(default)]
    pub offset: i64,
    #[serde(default)]
    pub limit: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Page {
    pub total: i64,
    pub items: Vec<Request>,
}

/// The requests of the tenant: every reviewer sees the whole history (audit), the others only their own.
pub async fn list(k: &Kernel, c: &Caller, f: &ListFilter) -> Result<Page> {
    if c.anon {
        return Err(Error::unauthorized("sign-in required"));
    }
    let reviewer = is_reviewer(k, c).await?;
    let only_mine = f.mine || !reviewer;
    let limit = if f.limit <= 0 { 25 } else { f.limit.min(100) };
    let like = format!("%{}%", f.q.trim().to_lowercase());
    let person = format!("%{}%", f.person.trim().to_lowercase());
    let decided = f.tab == "decided";
    let sql = format!(
        "{SELECT_REQUEST}, count(*) over ()
         from core.publication_requests q
         left join core.users u on u.id = q.requested_by left join core.users d on d.id = q.decided_by
         where q.tenant_id = $1
           and (($2 and q.state <> 'requested') or (not $2 and q.state = 'requested'))
           and ($3 = '' or q.plugin_id = $3) and ($4 = '' or q.kind = $4) and ($5 = '' or q.state = $5)
           and ($6 = '%%' or lower(q.title) like $6)
           and ($7 = '%%' or lower(coalesce(u.display_name, u.username, '')) like $7
                          or lower(coalesce(d.display_name, d.username, '')) like $7)
           and (not $8 or q.requested_by = $9)
         order by case when $2 then q.decided_at else q.created_at end desc limit $10 offset $11"
    );
    let lite = format!(
        "{SELECT_REQUEST}, count(*) over ()
         from core_publication_requests q
         left join core_users u on u.id = q.requested_by left join core_users d on d.id = q.decided_by
         where q.tenant_id = ?1
           and ((?2 and q.state <> 'requested') or (not ?2 and q.state = 'requested'))
           and (?3 = '' or q.plugin_id = ?3) and (?4 = '' or q.kind = ?4) and (?5 = '' or q.state = ?5)
           and (?6 = '%%' or lower(q.title) like ?6)
           and (?7 = '%%' or lower(coalesce(u.display_name, u.username, '')) like ?7
                          or lower(coalesce(d.display_name, d.username, '')) like ?7)
           and (not ?8 or q.requested_by = ?9)
         order by case when ?2 then q.decided_at else q.created_at end desc limit ?10 offset ?11"
    );
    let rows = mosaikit_db::query(sql)
        .sqlite(lite)
        .bind(c.tenant.tenant_id)
        .bind(decided)
        .bind(f.plugin.trim())
        .bind(f.kind.trim())
        .bind(if decided { f.decision.trim() } else { "" })
        .bind(&like)
        .bind(&person)
        .bind(only_mine)
        .bind(c.user.user_id)
        .bind(limit)
        .bind(f.offset.max(0))
        .fetch_all(&k.db)
        .await?;
    let total = rows.first().map(|r| r.get::<i64, _>(13)).unwrap_or(0);
    Ok(Page { total, items: rows.iter().map(|r| request_of(k, r)).collect() })
}

#[cfg(test)]
mod tests {
    use super::unwrap_values;
    use serde_json::json;

    #[test]
    fn the_sdk_wrapper_of_a_hook_answer_is_removed() {
        assert_eq!(
            unwrap_values(json!({"values": {"ok": false, "issues": ["x"]}})),
            json!({"ok": false, "issues": ["x"]})
        );
        assert_eq!(
            unwrap_values(json!({"ok": false, "issues": ["x"]})),
            json!({"ok": false, "issues": ["x"]})
        );
        assert_eq!(unwrap_values(json!(null)), json!(null));
    }

    #[test]
    fn the_link_of_a_refusal_is_checked() {
        let id = uuid::Uuid::nil();
        let ok = json!({"ok": false, "link": {"label": "Open the metadata", "route": "item/{id}/meta"}});
        assert_eq!(
            super::link_of(&ok, "com.x.p", id),
            Some(
                json!({"plugin": "com.x.p", "label": "Open the metadata", "route": format!("item/{id}/meta")})
            )
        );
        for bad in [
            json!({"link": {"label": "", "route": "a"}}),
            json!({"link": {"label": "x", "route": "javascript:alert(1)"}}),
            json!({"link": {"label": "x", "route": "../a b"}}),
            json!({"link": "x"}),
            json!({}),
        ] {
            assert_eq!(super::link_of(&bad, "p", id), None, "{bad}");
        }
    }
}
