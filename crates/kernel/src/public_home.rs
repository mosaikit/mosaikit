//! Public access: what is published on the Home of a tenant is visible to everybody, also to people who are not
//! signed in (read only). The owner, or anyone with the manage level, publishes and withdraws an item; the Tenant
//! Manager sees every published item and withdraws one only as an exception (with a reason the owner receives).
//!
//! The access rule itself lives in the database (`core.level_for`, `core.levels_for`: the publication gives level
//! 1 to the item and its descendants while the tenant setting `public_access_enabled` is on); this module keeps
//! the table `core.public_items`, checks who may change it and records the events.

use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::acl::{require_level, Level};
use crate::{events, Caller, Error, Kernel, Result};

/// What publishing an item did.
#[derive(Debug, Clone, Serialize)]
pub struct Published {
    pub resource_id: Uuid,
    /// items below it that are public now too (and so will be the ones added later)
    pub inside: i64,
    /// `published`, or `requested`: the tenant asks for a review and a reviewer decides
    pub status: crate::publication_review::Outcome,
}

/// The manifest lets items of this type be published on the Home (`public_read` and `listable` of the resource;
/// a type the manifest does not declare, like a folder, may).
pub fn type_publishable(k: &Kernel, plugin_id: &str, kind: &str) -> bool {
    k.plugins
        .get(plugin_id)
        .and_then(|p| p.manifest.resources.iter().find(|r| r.name == kind).map(|r| r.publishable()))
        .unwrap_or(true)
}

fn not_anonymous(c: &Caller) -> Result<()> {
    if c.anon {
        return Err(Error::unauthorized("sign-in required"));
    }
    Ok(())
}

/// How a published folder covers what is in it: the whole `tree` below it (default) or only the items directly in it
/// (`level`). What is added to it later is covered all the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    #[default]
    Tree,
    Level,
}

impl Scope {
    pub fn as_str(self) -> &'static str {
        match self {
            Scope::Tree => "tree",
            Scope::Level => "level",
        }
    }

    /// `level` or `tree` (anything else: `tree`).
    pub fn parse(s: &str) -> Scope {
        if s.trim().eq_ignore_ascii_case("level") {
            Scope::Level
        } else {
            Scope::Tree
        }
    }
}

/// How an item is published (`None`: it is not published itself).
pub async fn scope_of(k: &Kernel, rid: Uuid) -> Result<Option<Scope>> {
    let s: Option<String> =
        mosaikit_db::query_scalar("select scope from core.public_items where resource_id = $1")
            .bind(rid)
            .fetch_optional(&k.db)
            .await?;
    Ok(s.map(|s| Scope::parse(&s)))
}

/// Whether a published folder above the resource (or the resource itself) makes it public.
pub async fn covered(k: &Kernel, rid: Uuid) -> bool {
    mosaikit_db::query_scalar(
        "select exists (select 1 from core.resources r join core.public_items p on
             (p.resource_id = r.id
              or (p.scope = 'tree' and p.resource_id = any(r.ancestors))
              or (p.scope = 'level' and p.resource_id = r.parent_id))
           where r.id = $1)",
    )
    .sqlite(
        "select exists (select 1 from core_resources r join core_public_items p on
             (p.resource_id = r.id
              or (p.scope = 'tree' and p.resource_id in (select value from json_each(r.ancestors)))
              or (p.scope = 'level' and p.resource_id = r.parent_id))
           where r.id = ?1)",
    )
    .bind(rid)
    .fetch_one(&k.db)
    .await
    .unwrap_or(false)
}

/// Items below a resource that are not in the trash (`level`: only the ones directly in it).
pub async fn inside(k: &Kernel, rid: Uuid, scope: Scope) -> Result<i64> {
    let n: i64 = match scope {
        Scope::Tree => {
            mosaikit_db::query_scalar(
                "select count(*) from core.resources where $1 = any(ancestors) and deleted_at is null",
            )
            .sqlite(
                "select count(*) from core_resources
                 where deleted_at is null and exists (select 1 from json_each(ancestors) where value = ?1)",
            )
            .bind(rid)
            .fetch_one(&k.db)
            .await?
        }
        Scope::Level => {
            mosaikit_db::query_scalar(
                "select count(*) from core.resources where parent_id = $1 and deleted_at is null",
            )
            .sqlite("select count(*) from core_resources where parent_id = ?1 and deleted_at is null")
            .bind(rid)
            .fetch_one(&k.db)
            .await?
        }
    };
    Ok(n)
}

/// Publishes an item (and with it what is inside it) on the Home. Needs the manage level on the item, and the
/// Tenant Manager role when the tenant keeps publishing for the managers.
pub async fn publish(k: &Kernel, c: &Caller, rid: Uuid) -> Result<Published> {
    publish_scoped(k, c, rid, Scope::Tree).await
}

/// Like [`publish`], choosing how a folder covers what is in it. Publishing again with the other scope changes it.
pub async fn publish_scoped(k: &Kernel, c: &Caller, rid: Uuid, scope: Scope) -> Result<Published> {
    not_anonymous(c)?;
    let m = require_level(k, c, rid, Level::Manage).await?;
    if !type_publishable(k, &m.plugin_id, &m.kind) {
        return Err(Error::forbidden("items of this type cannot be published on the Home")
            .with_code("kind_not_public"));
    }
    let s = &c.tenant.settings;
    if !s.public_access_enabled {
        return Err(
            Error::forbidden("public access is turned off for this tenant").with_code("public_access_off")
        );
    }
    if s.public_publish_managers_only && !c.is_manager() {
        return Err(Error::forbidden("only the Tenant Managers publish on the Home")
            .with_code("public_managers_only"));
    }
    let published_already = is_published(k, c, rid).await?;
    if !published_already && crate::publication_review::required_for(s, &m.plugin_id, &m.kind) {
        crate::publication_review::request(k, c, rid, "publish", scope).await?;
        return Ok(Published {
            resource_id: rid,
            inside: inside(k, rid, scope).await?,
            status: crate::publication_review::Outcome::Requested,
        });
    }
    if !published_already {
        crate::publication_review::check_can_publish(k, c, &m.plugin_id, &m.kind, rid).await?;
    }
    let n = insert_public(k, c.tenant.tenant_id, rid, Some(c.user.user_id), scope).await?;
    let inside = inside(k, rid, scope).await?;
    if n > 0 {
        let all = crate::feed::with_descendants(k, rid, scope).await;
        crate::feed::record_by(k, c, &m.plugin_id, &m.kind, &all, crate::feed::Op::Upsert, "publish").await;
        events::record(
            k,
            Some(c.tenant.tenant_id),
            Some(c.user.user_id),
            Some(&m.plugin_id),
            Some(rid),
            "public.publish",
            json!({ "inside": inside }),
        )
        .await;
    }
    Ok(Published { resource_id: rid, inside, status: crate::publication_review::Outcome::Published })
}

/// Puts the item on the Home (no check: the callers decide who may). Returns the rows inserted (0: it was public).
pub(crate) async fn insert_public(
    k: &Kernel,
    tenant: Uuid,
    rid: Uuid,
    by: Option<Uuid>,
    scope: Scope,
) -> Result<u64> {
    let inserted = mosaikit_db::query(
        "insert into core.public_items (resource_id, tenant_id, published_by, scope) values ($1, $2, $3, $4)
         on conflict (resource_id) do update set scope = excluded.scope where core.public_items.scope <> excluded.scope",
    )
    .sqlite(
        "insert into core_public_items (resource_id, tenant_id, published_by, scope) values (?1, ?2, ?3, ?4)
         on conflict (resource_id) do update set scope = excluded.scope where core_public_items.scope <> excluded.scope",
    )
    .bind(rid)
    .bind(tenant)
    .bind(by)
    .bind(scope.as_str())
    .execute(&k.db)
    .await?
    .rows_affected();
    if inserted > 0 {
        // the metadata sheet as it is now is the public one
        crate::metadata::snapshot(k, rid).await?;
    }
    Ok(inserted)
}

/// Withdraws an item from the Home. The owner (anyone with the manage level) does it; the Tenant Manager does it
/// as an exception, and the owner is told why.
pub async fn unpublish(k: &Kernel, c: &Caller, rid: Uuid, reason: Option<&str>) -> Result<()> {
    not_anonymous(c)?;
    // an open request is taken back first (the owner changed their mind)
    let had_request = crate::publication_review::withdraw_open(k, c, rid).await.unwrap_or(false);
    let row = mosaikit_db::query(
        "select r.owner_id, r.title, r.plugin_id from core.public_items p
         join core.resources r on r.id = p.resource_id where p.resource_id = $1 and p.tenant_id = $2",
    )
    .bind(rid)
    .bind(c.tenant.tenant_id)
    .fetch_optional(&k.db)
    .await?;
    let Some(row) = row else {
        if had_request {
            return Ok(());
        }
        return Err(Error::not_found("the item is not published on the Home"));
    };
    let (owner, title, plugin): (Uuid, String, String) = (row.get(0), row.get(1), row.get(2));
    let by_manager = match require_level(k, c, rid, Level::Manage).await {
        Ok(_) => false,
        Err(e) if c.is_manager() && matches!(e.kind, crate::Kind::Forbidden | crate::Kind::NotFound) => true,
        Err(e) => return Err(e),
    };
    let reason = reason.map(str::trim).filter(|r| !r.is_empty());
    let scope: String =
        mosaikit_db::query_scalar("select scope from core.public_items where resource_id = $1")
            .bind(rid)
            .fetch_one(&k.db)
            .await?;
    let covered = crate::feed::with_descendants(k, rid, Scope::parse(&scope)).await;
    mosaikit_db::query("delete from core.public_items where resource_id = $1")
        .bind(rid)
        .execute(&k.db)
        .await?;
    crate::metadata::drop_published(k, rid).await?;
    let kind: String = mosaikit_db::query_scalar("select kind from core.resources where id = $1")
        .bind(rid)
        .fetch_one(&k.db)
        .await
        .unwrap_or_default();
    crate::feed::record_by(
        k,
        c,
        &plugin,
        &kind,
        &covered,
        crate::feed::Op::Delete,
        if by_manager { "withdraw" } else { "unpublish" },
    )
    .await;
    events::record(
        k,
        Some(c.tenant.tenant_id),
        Some(c.user.user_id),
        Some(&plugin),
        Some(rid),
        "public.unpublish",
        json!({ "by_manager": by_manager, "reason": reason }),
    )
    .await;
    if by_manager && owner != c.user.user_id {
        crate::notify::public_removed(k, c, rid, owner, &title, reason).await;
    }
    Ok(())
}

/// Is the item itself published (not only an ancestor of it)?
pub async fn is_published(k: &Kernel, c: &Caller, rid: Uuid) -> Result<bool> {
    require_level(k, c, rid, Level::Read).await?;
    let n: i64 = mosaikit_db::query_scalar(
        "select count(*) from core.public_items where resource_id = $1 and tenant_id = $2",
    )
    .bind(rid)
    .bind(c.tenant.tenant_id)
    .fetch_one(&k.db)
    .await?;
    Ok(n > 0)
}

/// An item published on the Home, for the Tenant Manager's overview.
#[derive(Debug, Clone, Serialize)]
pub struct PublishedItem {
    pub resource_id: Uuid,
    pub plugin_id: String,
    pub plugin: String,
    pub kind: String,
    pub title: String,
    pub owner: String,
    pub published_by: Option<String>,
    pub published_at: DateTime<Utc>,
    pub inside: i64,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct PublishedFilter {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub plugin: String,
    #[serde(default)]
    pub offset: i64,
    #[serde(default)]
    pub limit: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublishedPage {
    pub total: i64,
    pub items: Vec<PublishedItem>,
}

/// Every item published in the tenant (Tenant Manager), newest first, filtered by title or owner and by app.
pub async fn published(k: &Kernel, c: &Caller, f: &PublishedFilter) -> Result<PublishedPage> {
    not_anonymous(c)?;
    c.require_manager()?;
    let limit = if f.limit <= 0 { 25 } else { f.limit.min(100) };
    let q = format!("%{}%", f.q.trim().to_lowercase());
    let plugin = f.plugin.trim().to_string();
    let rows = mosaikit_db::query(
        "select r.id, r.plugin_id, r.kind, r.title, coalesce(nullif(o.display_name, ''), o.username),
                coalesce(nullif(b.display_name, ''), b.username), p.published_at,
                (select count(*) from core.resources x where r.id = any(x.ancestors) and x.deleted_at is null),
                count(*) over ()
         from core.public_items p
         join core.resources r on r.id = p.resource_id
         join core.users o on o.id = r.owner_id
         left join core.users b on b.id = p.published_by
         where p.tenant_id = $1 and not core.in_trash(r.id)
           and ($2 = '%%' or lower(r.title) like $2 or lower(o.username) like $2 or lower(o.display_name) like $2)
           and ($3 = '' or r.plugin_id = $3)
         order by p.published_at desc limit $4 offset $5",
    )
    .sqlite(
        "select r.id, r.plugin_id, r.kind, r.title, coalesce(nullif(o.display_name, ''), o.username),
                coalesce(nullif(b.display_name, ''), b.username), p.published_at,
                (select count(*) from core_resources x where x.deleted_at is null
                   and exists (select 1 from json_each(x.ancestors) where value = r.id)),
                count(*) over ()
         from core_public_items p
         join core_resources r on r.id = p.resource_id
         join core_users o on o.id = r.owner_id
         left join core_users b on b.id = p.published_by
         where p.tenant_id = ?1 and r.deleted_at is null
           and (?2 = '%%' or lower(r.title) like ?2 or lower(o.username) like ?2 or lower(o.display_name) like ?2)
           and (?3 = '' or r.plugin_id = ?3)
         order by p.published_at desc limit ?4 offset ?5",
    )
    .bind(c.tenant.tenant_id)
    .bind(&q)
    .bind(&plugin)
    .bind(limit)
    .bind(f.offset.max(0))
    .fetch_all(&k.db)
    .await?;
    let total = rows.first().map(|r| r.get::<i64, _>(8)).unwrap_or(0);
    let items = rows
        .iter()
        .map(|r| {
            let pid: String = r.get(1);
            PublishedItem {
                resource_id: r.get(0),
                plugin: k
                    .plugins
                    .get(&pid)
                    .map(|p| p.manifest.contribution.label.clone())
                    .unwrap_or_else(|| pid.clone()),
                plugin_id: pid,
                kind: r.get(2),
                title: r.get(3),
                owner: r.get(4),
                published_by: r.get(5),
                published_at: r.get(6),
                inside: r.get(7),
            }
        })
        .collect();
    Ok(PublishedPage { total, items })
}
