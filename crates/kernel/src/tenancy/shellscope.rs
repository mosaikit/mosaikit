//! Restricted access: a person limited to one app of a tenant, or to one resource of it (docs/shell-scope-plan.md).
//!
//! The Tenant Manager keeps a list of assignments in the tenant setting `access.scopes`:
//!
//! ```json
//! [{ "id": "a1", "subject": { "kind": "user", "id": "<uuid>" }, "app": "maps", "resource": "<uuid>", "level": "read" }]
//! ```
//!
//! - `subject`: a person (`user`) or a group (`group`; the built-in group «All members» stands for a role).
//! - `app`: the plugin the person is limited to. Every other plugin is missing from their permissions
//!   (`access::effective_all`), so the kernel refuses it, whatever the shell draws.
//! - `resource` (optional): the person reaches only this resource of the app and what is inside it. The caller
//!   carries it as a resource scope, which the database enforces (`Ctx::scope`).
//! - `level` (with a resource): `read` (default) or `write`; given as a share when the person has none yet.
//!
//! A person's own assignment wins over a group's; among groups the first of the list. A Tenant Manager is never
//! restricted.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::levels;
use crate::acl::{self, Level};
use crate::{Caller, Error, Kernel, Result, Role};

/// The setting that holds the assignments.
pub const KEY: &str = "access.scopes";

const MAX_ASSIGNMENTS: usize = 200;

/// What a restricted person may reach: sent to the shell and applied by the kernel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShellScope {
    pub app: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Subject {
    kind: String,
    id: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Assignment {
    id: String,
    subject: Subject,
    app: String,
    #[serde(default)]
    resource: Option<Uuid>,
    #[serde(default)]
    level: Option<String>,
}

impl Assignment {
    fn scope(&self) -> ShellScope {
        ShellScope { app: self.app.clone(), resource: self.resource }
    }
    fn level(&self) -> Level {
        if self.level.as_deref() == Some("write") {
            Level::Write
        } else {
            Level::Read
        }
    }
}

fn parse(v: &Value) -> std::result::Result<Vec<Assignment>, String> {
    let list: Vec<Assignment> =
        serde_json::from_value(v.clone()).map_err(|_| "a list of assignments".to_string())?;
    if list.len() > MAX_ASSIGNMENTS {
        return Err(format!("at most {MAX_ASSIGNMENTS} assignments"));
    }
    let mut ids = HashSet::new();
    let mut subjects = HashSet::new();
    for a in &list {
        let id_ok = !a.id.is_empty()
            && a.id.len() <= 40
            && a.id.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b));
        let app_ok = !a.app.is_empty()
            && a.app.len() <= 100
            && a.app.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b));
        if !id_ok || !app_ok {
            return Err("an assignment with an id and an app".into());
        }
        if !matches!(a.subject.kind.as_str(), "user" | "group") {
            return Err("a person or a group".into());
        }
        if !matches!(a.level.as_deref(), None | Some("read") | Some("write")) {
            return Err("a level (read or write)".into());
        }
        if !ids.insert(a.id.clone()) {
            return Err("assignments with different ids".into());
        }
        if !subjects.insert((a.subject.kind.clone(), a.subject.id)) {
            return Err("one assignment for each person or group".into());
        }
    }
    Ok(list)
}

/// Shape check of the setting (the checks that need the database are in [`prepare`]).
pub fn check(v: &Value) -> std::result::Result<(), String> {
    parse(v).map(|_| ())
}

async fn assignments(k: &Kernel, tenant: Uuid) -> Result<Vec<Assignment>> {
    let Some(v) = levels::stored(k, tenant, KEY).await? else { return Ok(Vec::new()) };
    Ok(parse(&v).unwrap_or_default())
}

/// The scope of a person in a tenant (`None`: not restricted).
pub async fn resolve(k: &Kernel, tenant: Uuid, user: Uuid, role: Role) -> Result<Option<ShellScope>> {
    if role == Role::TenantManager {
        return Ok(None);
    }
    let list = assignments(k, tenant).await?;
    if list.is_empty() {
        return Ok(None);
    }
    if let Some(a) = list.iter().find(|a| a.subject.kind == "user" && a.subject.id == user) {
        return Ok(Some(a.scope()));
    }
    let groups: Vec<Uuid> = list.iter().filter(|a| a.subject.kind == "group").map(|a| a.subject.id).collect();
    if groups.is_empty() {
        return Ok(None);
    }
    let mine: HashSet<Uuid> = mosaikit_db::query_scalar::<Uuid>(
        "select g.id from core.groups g where g.tenant_id = $1 and g.id = any($2)
           and (g.builtin = 'all'
                or exists (select 1 from core.group_members gm where gm.group_id = g.id and gm.user_id = $3))",
    )
    .bind(tenant)
    .bind(&groups)
    .bind(user)
    .fetch_all(&k.db)
    .await?
    .into_iter()
    .collect();
    Ok(list.iter().find(|a| a.subject.kind == "group" && mine.contains(&a.subject.id)).map(Assignment::scope))
}

/// The checks of a new list that need the database, then the shares the people of a resource assignment need.
/// Called before the setting is written, with the Tenant Manager as caller.
pub async fn prepare(k: &Kernel, c: &Caller, v: &Value) -> Result<()> {
    let bad = |m: String| Error::bad(m).with_code("scope_invalid");
    let list =
        parse(v).map_err(|e| Error::bad(format!("invalid value: {e}")).with_code("setting_invalid"))?;
    let tenant = c.tenant.tenant_id;
    for a in &list {
        let plugin =
            k.plugins.active(&a.app).map_err(|_| bad(format!("the app {} is not available", a.app)))?;
        if !crate::plugins::tenants::is_on(k, tenant, &a.app).await? {
            return Err(bad(format!(
                "{} is not turned on in this tenant",
                plugin.manifest.contribution.label
            )));
        }
        let found: Option<i32> = if a.subject.kind == "user" {
            mosaikit_db::query_scalar(
                "select 1 from core.memberships where tenant_id = $1 and user_id = $2 and role = 'user' and status = 'active'",
            )
            .bind(tenant)
            .bind(a.subject.id)
            .fetch_optional(&k.db)
            .await?
        } else {
            mosaikit_db::query_scalar("select 1 from core.groups where tenant_id = $1 and id = $2")
                .bind(tenant)
                .bind(a.subject.id)
                .fetch_optional(&k.db)
                .await?
        };
        if found.is_none() {
            let what = if a.subject.kind == "user" {
                "an active member who is not a Tenant Manager"
            } else {
                "a group of the tenant"
            };
            return Err(bad(format!("the subject of an assignment must be {what}")));
        }
        if let Some(rid) = a.resource {
            let ok: Option<i32> = mosaikit_db::query_scalar(
                "select 1 from core.resources where id = $1 and tenant_id = $2 and plugin_id = $3 and deleted_at is null",
            )
            .bind(rid)
            .bind(tenant)
            .bind(&a.app)
            .fetch_optional(&k.db)
            .await?;
            if ok.is_none() {
                return Err(bad(format!("the resource of an assignment must be an item of {}", a.app)));
            }
        }
    }
    // the person must be able to see the resource: a share when there is none for them yet
    for a in &list {
        let Some(rid) = a.resource else { continue };
        let has: Option<i32> = mosaikit_db::query_scalar(
            "select 1 from core.grants where resource_id = $1 and principal_type = $2 and principal_id = $3",
        )
        .bind(rid)
        .bind(&a.subject.kind)
        .bind(a.subject.id)
        .fetch_optional(&k.db)
        .await?;
        if has.is_none() {
            acl::set_grant(k, c, rid, &a.subject.kind, a.subject.id, Some(a.level())).await?;
        }
    }
    Ok(())
}
