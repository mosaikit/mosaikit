//! SDK for the logic of Mosaikit plugins.
//!
//! ```ignore
//! use mosaikit_plugin_sdk::prelude::*;
//!
//! fn before_create(ctx: &Ctx, hook: &Hook) -> Result<Option<Values>> {
//!     let mut v = hook.values.clone();
//!     if v.str("tag").is_empty() { v.set("tag", "personal"); }
//!     ctx.log("default tag applied");
//!     Ok(Some(v))
//! }
//!
//! fn count_by_tag(ctx: &Ctx, _args: Value) -> Result<Value> {
//!     Ok(Value::Array(ctx.db().query("select tag, count(*) as n from notes group by tag", &[])?))
//! }
//!
//! mosaikit_plugin_sdk::plugin! {
//!     hooks: { "notes.before_create" => before_create },
//!     commands: { "notes.count_by_tag" => count_by_tag },
//! }
//! ```
//!
//! On the `wasm32` target the macro generates the exports of the ABI; on the other targets
//! the logic is tested with [`testing`] and a simulated host.

#![allow(unsafe_code)] // the WASM ABI requires raw pointers: confined to `abi`

#[doc(hidden)]
pub mod abi;
mod host;
pub mod testing;
mod values;

pub use serde_json::{self, json, Map, Value};
pub use values::Values;

pub mod prelude {
    pub use crate::{json, Ctx, Error, Group, Hook, Notice, NoticeRef, Result, Value, Values};
}

/// Error returned to the kernel: it rolls back the transaction of the operation.
///
/// `message` is shown to the person; the optional `code` is a stable name of the error (`[a-z][a-z0-9_]*`,
/// at most 48 characters, e.g. `invoice_locked`) that reaches the UI of the plugin as `BridgeError.code`,
/// so the UI can react or translate without parsing the text.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Error {
    pub message: String,
    pub code: Option<String>,
}

impl Error {
    pub fn msg(m: impl Into<String>) -> Error {
        Error { message: m.into(), code: None }
    }
    /// An error with a code: `Error::coded("invoice_locked", "the invoice is closed")`.
    pub fn coded(code: &str, m: impl Into<String>) -> Error {
        Error { message: m.into(), code: Some(code.to_string()) }
    }
    /// The same error with a code.
    pub fn with_code(mut self, code: &str) -> Error {
        self.code = Some(code.to_string());
        self
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for Error {}

impl From<String> for Error {
    fn from(s: String) -> Error {
        Error::msg(s)
    }
}
impl From<&str> for Error {
    fn from(s: &str) -> Error {
        Error::msg(s)
    }
}
impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Error {
        Error::msg(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// Context of the call: who makes it, in which tenant, for which plugin.
/// New fields may appear in a minor version: build one with `Ctx::default()`, never with a literal.
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
#[non_exhaustive]
pub struct Ctx {
    #[serde(default)]
    pub user: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub tenant: Option<String>,
    #[serde(default)]
    pub plugin: String,
    /// Permissions of the caller in the plugin: the standard ones of the kernel (`use`, `create`,
    /// `delete`, `share`) and the `[[user_permissions]]` of the manifest that the caller has.
    #[serde(default)]
    pub perms: Vec<String>,
    /// Groups of the tenant the caller belongs to, by name (empty when none).
    #[serde(default)]
    pub groups: Vec<Group>,
    /// Settings of the plugin chosen by the Administrator (`[[config]]` of the manifest), secrets
    /// included: key -> value (`null` when not set).
    #[serde(default)]
    pub config: serde_json::Value,
    /// `true` when a visitor of a public link runs the command (`[[public_commands]]`): there is no
    /// user, `config` has no secrets, and only `db.query` (read), `http.fetch` and `key.get` work.
    #[serde(default)]
    pub public: bool,
    /// The item of the public link: the only id a public command may work on. Never take the id of
    /// the item from the arguments of a public command (a visitor chooses them).
    #[serde(default)]
    link_resource: Option<String>,
    /// The run a call on behalf of a run ticket belongs to (`permissions.run_commands`); see `on_behalf()`.
    #[serde(default)]
    on_behalf: Option<OnBehalf>,
}

/// The run a command is called for, when a service of a distribution calls it with a run ticket.
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct OnBehalf {
    /// the service's own name for the run
    pub run_ref: String,
    /// `Some(name)` when the run was started by a schedule of the plugin (`[[schedules]]`): the `name` of
    /// its declaration. `None` for a run a person started with a run ticket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<String>,
    /// the id of that schedule
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule_id: Option<String>,
}

impl Ctx {
    /// `Some` when the command is called on behalf of a run ticket (a background process of a
    /// distribution) rather than by the person at the keyboard; `None` otherwise. The user is still the
    /// person who started the run, and the kernel limits what the command reads to what they may see
    /// (and to the resources of the ticket, if it has any); it cannot limit what the command returns.
    /// Use it to be stricter, never looser. Needs `[permissions] run_commands` and
    /// `[requires] mosaikit = ">=1.0"`.
    pub fn on_behalf(&self) -> Option<&OnBehalf> {
        self.on_behalf.as_ref()
    }

    /// The item of the public link that runs this command (`None` outside a public command). The
    /// kernel lets a public command read this item and what is inside it, nothing else.
    pub fn link_resource(&self) -> Option<&str> {
        self.link_resource.as_deref()
    }
}

/// A group of the tenant the caller belongs to (`ctx.groups`).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct Group {
    pub id: String,
    pub name: String,
    /// `true` for the built-in group «All members» (every member of the tenant), as `Directory::groups` finds it
    #[serde(default)]
    pub all_members: bool,
}

/// Which notifications of the caller a plugin has done with (`ctx.notify_done`).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct NoticeRef {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
}

impl NoticeRef {
    /// The notifications about an item.
    pub fn resource(id: &str) -> NoticeRef {
        NoticeRef { resource: Some(id.into()), ..NoticeRef::default() }
    }
    /// ... that open this place.
    pub fn at(mut self, at: &str) -> NoticeRef {
        self.at = Some(at.into());
        self
    }
    /// ... sent by another plugin (declared in `[permissions] notify_done`).
    pub fn plugin(mut self, id: &str) -> NoticeRef {
        self.plugin = Some(id.into());
        self
    }
}

/// A notification of the logic (`ctx.notify`). The plugin never names the recipients: with `resource`
/// they are the people who can see that item of the plugin (the caller needs the write level on it, the
/// caller is left out); without it, the caller alone.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct Notice {
    pub title: String,
    pub body: String,
    /// a place inside the plugin (e.g. `notes/2f1c...`): letters, digits and `/_-.=&?%:`, at most 200
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// id of an item of the plugin
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    /// with `resource`: only these people (user ids), among the ones who can see the item
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Vec<String>>,
}

impl Notice {
    pub fn new(title: &str) -> Notice {
        Notice { title: title.into(), ..Notice::default() }
    }
    pub fn body(mut self, body: &str) -> Notice {
        self.body = body.into();
        self
    }
    pub fn at(mut self, at: &str) -> Notice {
        self.at = Some(at.into());
        self
    }
    /// Notify the people who can see this item instead of the caller.
    pub fn resource(mut self, id: &str) -> Notice {
        self.resource = Some(id.into());
        self
    }
    /// Limits the notification of an item to some of the people who see it (the intersection, never more people;
    /// needs `resource`; at most 200). A kernel that does not know the field notifies all of them.
    pub fn to(mut self, users: &[String]) -> Notice {
        self.to = Some(users.to_vec());
        self
    }
}

impl Ctx {
    /// The caller has the permission `key` (a `[[user_permissions]]` of the manifest, or a standard one).
    pub fn can(&self, key: &str) -> bool {
        self.perms.iter().any(|p| p == key)
    }

    /// The caller may do `action` (one of `[[resources]] actions` of the plugin) on the item `id`: manage level,
    /// or a share of the caller (own, or of a group, on the item or a folder above it) that lists the action.
    /// The item is of this plugin or of one in `[permissions] resources_read`. Errors carry a code:
    /// `permission_denied`, `not_found`, `invalid_argument`.
    pub fn can_on(&self, id: &str, action: &str) -> Result<bool> {
        let v = host::call("resource.can", json!({ "id": id, "action": action }))?;
        Ok(v.get("allowed").and_then(Value::as_bool).unwrap_or(false))
    }

    /// A setting of the plugin (`[[config]]`), if it has a value.
    pub fn setting(&self, key: &str) -> Option<&serde_json::Value> {
        self.config.get(key).filter(|v| !v.is_null())
    }
    pub fn db(&self) -> Db {
        Db(())
    }
    pub fn resources(&self) -> Resources {
        Resources(())
    }
    pub fn http(&self) -> Http {
        Http(())
    }
    /// The Files area, read with the permissions of the caller (needs `[permissions] files_read = true`).
    pub fn files(&self) -> Files {
        Files(())
    }
    /// The people and groups of the tenant (needs `[permissions] directory = true`).
    pub fn directory(&self) -> Directory {
        Directory(())
    }
    /// Run tickets for a run this command starts (needs `[permissions] run_commands`; the plugins it may
    /// reach are `run_targets`).
    pub fn runs(&self) -> Runs {
        Runs(())
    }
    pub fn log(&self, msg: &str) {
        host::log(msg);
    }
    /// The key of an outside service (declared in `[[service_keys]]` of the manifest) in use for the
    /// caller: their own, else the tenant's, else the platform's; `None` when there is none. Never
    /// send it to the UI.
    pub fn service_key(&self, service: &str) -> Result<Option<String>> {
        match host::call("key.get", serde_json::json!({ "service": service }))? {
            Value::String(s) => Ok(Some(s)),
            _ => Ok(None),
        }
    }
    /// Notifies the caller or the people who see an item (needs `[permissions] notify = true`). Rules
    /// and limits are the ones of `msk.notify` in the UI (30 a minute per person and plugin, title 160
    /// and text 600 characters). The notification is sent when the operation commits: if it fails and
    /// rolls back, nobody is notified. A refusal on the item (no write level, other plugin) does not
    /// fail the operation: it is logged.
    pub fn notify(&self, n: &Notice) -> Result<()> {
        host::call("notify", serde_json::to_value(n)?)?;
        Ok(())
    }
    /// The notifications of the caller about an item (`resource`) or a place (`at`) are done with: they are
    /// marked as read when the operation commits (the red dot goes off). The plugin's own are always allowed;
    /// another plugin's (`plugin`) must be in `[permissions] notify_done`. One of `resource` or `at` is needed.
    pub fn notify_done(&self, r: &NoticeRef) -> Result<()> {
        host::call("notify.done", serde_json::to_value(r)?)?;
        Ok(())
    }
    /// Writes the values the Home filters on for an item of this plugin (fields with `filter = true` of `resource`), when the
    /// metadata changes outside the save of the item (a plugin that keeps it in tables of its own). Written when the operation
    /// commits, for an item the caller may change; a `null` removes a value. A later save of the item writes the values it holds.
    pub fn set_attrs(&self, resource: &str, id: &str, attrs: Value) -> Result<()> {
        host::call("resource.set_attrs", json!({ "resource": resource, "id": id, "attrs": attrs }))?;
        Ok(())
    }
    /// Writes fields of the metadata sheet of an item of this plugin: the base profile (`description`, `keywords`, `licence`,
    /// `contact_name`, ...) and the `[[metadata]]` fields of its kind. The other fields of the sheet stay; a `null` removes
    /// one. Written when the operation commits, for an item the caller may change, with the checks of a person's save.
    pub fn set_metadata(&self, id: &str, data: Value) -> Result<()> {
        host::call("resource.set_metadata", json!({ "id": id, "data": data }))?;
        Ok(())
    }
    /// Sets the picture of the card of an item of this plugin on the Home (a `data:` png, jpeg, webp or gif of at most 400000
    /// characters), or removes it with `None`. Written when the operation commits.
    pub fn set_thumbnail(&self, id: &str, data: Option<&str>) -> Result<()> {
        host::call("resource.set_thumbnail", json!({ "id": id, "data": data }))?;
        Ok(())
    }
    /// Command of another plugin (declared in `permissions.calls`), with the
    /// same user: the called plugin applies its own access rules.
    pub fn call_plugin(&self, plugin: &str, name: &str, args: Value) -> Result<Value> {
        host::call("plugin.call", serde_json::json!({ "plugin": plugin, "name": name, "args": args }))
    }
}

/// SQL access to the schema of the plugin. The queries go through the guard of the kernel and
/// run with the role of the plugin: Row-Level Security filters the rows.
pub struct Db(());

impl Db {
    /// `SELECT` (or DML with `RETURNING`): rows as JSON objects.
    /// The parameters `$1..$n` are text/numbers/bool/null: cast in SQL (`$1::uuid`).
    pub fn query(&self, sql: &str, params: &[Value]) -> Result<Vec<Value>> {
        match host::call("db.query", json!({ "sql": sql, "params": params }))? {
            Value::Array(rows) => Ok(rows),
            other => Err(Error::msg(format!("unexpected answer: {other}"))),
        }
    }

    /// First row, if any.
    pub fn query_one(&self, sql: &str, params: &[Value]) -> Result<Option<Value>> {
        Ok(self.query(sql, params)?.into_iter().next())
    }

    /// `INSERT/UPDATE/DELETE` without `RETURNING`: number of rows affected.
    pub fn exec(&self, sql: &str, params: &[Value]) -> Result<u64> {
        let v = host::call("db.exec", json!({ "sql": sql, "params": params }))?;
        Ok(v.get("rows").and_then(Value::as_u64).unwrap_or(0))
    }
}

/// Resources of the kernel (ownership, sharing, hierarchy).
pub struct Resources(());

impl Resources {
    /// Creates a resource of the plugin: owner = user of the call.
    pub fn create(&self, kind: &str, title: &str, parent: Option<&str>) -> Result<String> {
        let v = host::call("resource.create", json!({ "kind": kind, "title": title, "parent": parent }))?;
        v.as_str().map(str::to_string).ok_or_else(|| Error::msg("missing resource id"))
    }

    /// Deletes a resource (the manage level is required).
    pub fn delete(&self, id: &str) -> Result<()> {
        host::call("resource.delete", json!({ "id": id }))?;
        Ok(())
    }
}

/// Read access to the Files area as the caller sees it (host operations `files.list`, `files.describe`,
/// `files.read`). A file the caller does not see is `not_found`, the same as one that does not exist.
/// Errors carry a code: `permission_denied` (no `files_read` in the manifest), `not_found`,
/// `invalid_argument`. Rows have `id`, `name`, `is_dir`, `size`, `mime`, `created`, `modified`,
/// `owner_id`, `owner_name`, `my_level`, `shared` and `parent_id`; never a storage path.
pub struct Files(());

impl Resources {
    /// The contributions of the plugins on in the tenant to a point you declared in `[permissions]
    /// contributions`: `[{ plugin, id, label, data }]` (the plugins the caller may use). The contributors can
    /// then be called with `ctx.call`, as if they were in `calls`.
    pub fn contributions(&self, point: &str) -> Result<Value> {
        host::call("contributions.list", json!({ "point": point }))
    }

    /// The resources of another plugin that the caller sees (needs the plugin in `[permissions]
    /// resources_read`): `{ "entries": [{ id, plugin, kind, title, owner_name, my_level, visibility, updated_at }],
    /// "truncated": bool }`, newest first. `kind` and `q` (a part of the title) narrow the list; `limit`
    /// is 50 by default and at most 200. Errors carry a code: `permission_denied`, `invalid_argument`.
    pub fn list(
        &self,
        plugin: &str,
        kind: Option<&str>,
        q: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Value> {
        host::call("resources.list", json!({ "plugin": plugin, "kind": kind, "q": q, "limit": limit }))
    }

    /// Like [`Resources::list`], keeping the items on which the caller may do `action` (see [`Ctx::can_on`]).
    pub fn list_with_action(
        &self,
        plugin: &str,
        action: &str,
        kind: Option<&str>,
        q: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Value> {
        host::call(
            "resources.list",
            json!({ "plugin": plugin, "kind": kind, "q": q, "limit": limit, "with_action": action }),
        )
    }

    /// The platform's summary of how visible items are (`private`, `shared`, `organization`, `public`), for ids the
    /// plugin already read: `{ "<id>": "shared", .. }`, at most 500 ids a call. Only items of this plugin (or of one in
    /// `[permissions] resources_read`) that the caller can see are answered; any other id is missing from the map.
    /// Use it to put the same badge as `resources.list` on a list built by the plugin's own command.
    pub fn visibility(&self, ids: &[String]) -> Result<Value> {
        let v = host::call("resource.visibility", json!({ "ids": ids }))?;
        Ok(v.get("visibility").cloned().unwrap_or_else(|| json!({})))
    }

    /// Who an item is shared with, for a caller who manages it (the sharing dialog's rule): `{ id, visibility,
    /// "shares": [{ principal_type, principal_id, name, level, all_members }], "links": [{ id, created_at,
    /// expires_at, has_password, view_count, active }] }`. The item is of this plugin or of one in `[permissions]
    /// resources_read`; a link's token is never returned. Errors carry a code: `permission_denied` (not
    /// managing it, or not an item of the plugin), `not_found`, `invalid_argument`.
    pub fn shares(&self, id: &str) -> Result<Value> {
        host::call("resource.shares", json!({ "id": id }))
    }

    /// Shares an item with a person (`principal_type = "user"`), a group (`"group"`) or every member (`"all"`, no id
    /// needed) at `level` (`read`, `write`, `manage`), or changes that share. `actions`: the ones the plugin declares
    /// for the kind of the item (`[[resources]] actions`); `Some` replaces the stored ones (`Some(&[])` clears
    /// them), `None` keeps them. The rules of the sharing dialog: the caller manages the item and the plugin has the
    /// `share` permission; the people are notified. The item is of this plugin or of one in `resources_read`.
    /// Errors carry a code: `permission_denied`, `forbidden`, `not_found`, `invalid_argument`.
    pub fn set_share(
        &self,
        id: &str,
        principal_type: &str,
        principal_id: Option<&str>,
        level: &str,
        actions: Option<&[&str]>,
    ) -> Result<()> {
        host::call(
            "resource.share_set",
            json!({ "id": id, "principal_type": principal_type, "principal_id": principal_id, "level": level, "actions": actions }),
        )
        .map(|_| ())
    }

    /// Removes the share of a person, a group or every member (see [`Resources::set_share`]).
    pub fn remove_share(&self, id: &str, principal_type: &str, principal_id: Option<&str>) -> Result<()> {
        host::call(
            "resource.share_remove",
            json!({ "id": id, "principal_type": principal_type, "principal_id": principal_id }),
        )
        .map(|_| ())
    }
}

impl Files {
    /// Rows the caller sees in a folder (the root if `None`): `{ "entries": [...], "truncated": bool }`
    /// (at most 1000 rows).
    pub fn list(&self, parent: Option<&str>) -> Result<Value> {
        host::call("files.list", json!({ "parent": parent }))
    }
    /// Metadata of one file or folder.
    pub fn describe(&self, id: &str) -> Result<Value> {
        host::call("files.describe", json!({ "id": id }))
    }
    /// The first `max_bytes` of a file (at most 4 MiB, whatever is asked):
    /// `{ "entry": {...}, "base64": "...", "size": <bytes returned>, "truncated": bool }`.
    pub fn read(&self, id: &str, max_bytes: usize) -> Result<Value> {
        host::call("files.read", json!({ "id": id, "max_bytes": max_bytes }))
    }
}

/// A person found by [`Directory::users`]: nothing else of them is ever given (no email).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct DirectoryUser {
    pub id: String,
    pub username: String,
    pub name: String,
}

/// Search in the people and groups of the tenant the command runs in (host operation `directory.search`).
/// Needs `[permissions] directory = true` and `[requires] mosaikit = ">=1.0"`. The kernel lets in only a
/// caller who is a Tenant Manager or holds the `share` permission of the plugin, only active members, never
/// another tenant, and answers `permission_denied` in a public command and in a call on behalf of a run.
/// `q` is 1 to 64 characters (case-insensitive substring of the username or name); `limit` is 20 by
/// default and at most 50. Errors carry a code: `permission_denied`, `invalid_argument`, `rate_limited`.
/// The plugin must keep what it gets only as long as the editor on screen needs it.
pub struct Directory(());

impl Directory {
    /// Active members of the tenant whose username or name contains `q`, in name order.
    pub fn users(&self, q: &str, limit: Option<u32>) -> Result<Vec<DirectoryUser>> {
        let v = host::call("directory.search", json!({ "kind": "user", "q": q, "limit": limit }))?;
        Ok(serde_json::from_value(v)?)
    }
    /// Active members of the tenant who hold the permission `permission` of this plugin (a key of its
    /// `[[user_permissions]]`, or a standard one), in name order: through their profile, a grant to them or to a
    /// group of theirs, or because they are Tenant Managers. `q` narrows the list (empty: all of them); up to
    /// 200 rows, 200 by default. The same right is needed as for `users` (Tenant Manager or `share`), and a
    /// key the plugin does not declare is refused (`invalid_argument`). For a review flow: «ask the reviewers».
    pub fn users_with(&self, permission: &str, q: &str, limit: Option<u32>) -> Result<Vec<DirectoryUser>> {
        let v = host::call(
            "directory.search",
            json!({ "kind": "user", "permission": permission, "q": q, "limit": limit }),
        )?;
        Ok(serde_json::from_value(v)?)
    }
    /// Groups of the tenant whose name contains `q`, in name order.
    pub fn groups(&self, q: &str, limit: Option<u32>) -> Result<Vec<Group>> {
        let v = host::call("directory.search", json!({ "kind": "group", "q": q, "limit": limit }))?;
        Ok(serde_json::from_value(v)?)
    }
}

/// A plugin that a run ticket may also call, with its commands (each in the target's own `run_commands`) and,
/// optionally, the items of the target the entry is limited to.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct RunTarget {
    pub plugin: String,
    pub commands: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<Vec<String>>,
}

/// What `ctx.runs().mint` asks for.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct RunMint {
    /// commands of this plugin (in `permissions.run_commands`) the ticket may call
    pub commands: Vec<String>,
    /// the service's own name for the run (1 to 128 characters), shown in the Log
    pub run_ref: String,
    /// minutes of life, 1 to 60 (default 15)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl_minutes: Option<u32>,
    /// calls allowed, 1 to 1000 (default 100)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uses: Option<u32>,
    /// items of this plugin the ticket is limited to (none: the rights of the person)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<Vec<String>>,
    /// other plugins the run may call (each in `permissions.run_targets`, at most 8)
    pub targets: Vec<RunTarget>,
}

/// A run ticket the kernel has checked. It is valid once the command that minted it has committed (a
/// command that fails mints nothing): give it to the service after the command, or let the service retry
/// `run_ticket_invalid` for a moment.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct RunTicket {
    pub id: String,
    /// the bearer secret, shown only now: never log it, never send it to the UI
    pub token: String,
    pub expires_at: String,
    pub uses: u32,
}

/// Mint run tickets (host operation `runs.mint`) for the person who called the command, for this plugin and
/// the targets it declares in `[permissions] run_targets`. Needs `[permissions] run_commands` and
/// `[requires] mosaikit = ">=1.0"`. Refused in a public command, in a nested call and in a call on behalf of
/// a run (a ticket cannot mint a ticket). The rights stay the person's: the kernel checks that they use
/// every plugin named, that it is on in the tenant and that each command is declared by its plugin.
pub struct Runs(());

impl Runs {
    pub fn mint(&self, ask: &RunMint) -> Result<RunTicket> {
        let v = host::call("runs.mint", serde_json::to_value(ask)?)?;
        Ok(serde_json::from_value(v)?)
    }
}

/// HTTP towards the origins declared in `permissions.network` (and the address of an address service of
/// `[[service_keys]]`) only, through the host: public addresses only.
pub struct Http(());

#[derive(Debug, Clone, PartialEq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

impl HttpResponse {
    pub fn json(&self) -> Result<Value> {
        Ok(serde_json::from_str(&self.body)?)
    }
}

impl Http {
    pub fn get(&self, url: &str) -> Result<HttpResponse> {
        self.fetch("GET", url, None)
    }

    pub fn fetch(&self, method: &str, url: &str, body: Option<&str>) -> Result<HttpResponse> {
        self.send(json!({ "method": method, "url": url, "body": body }))
    }

    /// Like [`Http::fetch`], and the host adds the key of the service `service` (declared in
    /// `[[service_keys]]`) in use for the caller as `Authorization: Bearer ...`: the logic never reads it.
    /// Fails if no key is set. The address is an origin of `permissions.network` or the one the
    /// Administrator set for an address service of `[[service_keys]]`.
    pub fn fetch_with_key(
        &self,
        method: &str,
        url: &str,
        body: Option<&str>,
        service: &str,
    ) -> Result<HttpResponse> {
        self.send(json!({ "method": method, "url": url, "body": body, "key": service }))
    }

    fn send(&self, req: Value) -> Result<HttpResponse> {
        let v = host::call("http.fetch", req)?;
        Ok(HttpResponse {
            status: v.get("status").and_then(Value::as_u64).unwrap_or(0) as u16,
            body: v.get("body").and_then(Value::as_str).unwrap_or_default().to_string(),
        })
    }
}

/// Hook on a CRUD resource.
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Hook {
    /// `before_create`, `before_update`, `after_delete`
    pub hook: String,
    pub resource: String,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub values: Values,
    /// previous values (`before_update` only)
    #[serde(default)]
    pub previous: Option<Values>,
}

#[doc(hidden)]
pub type CommandFn = fn(&Ctx, Value) -> Result<Value>;
/// Returns `Some(values)` to change them, `None` to leave them as they are, `Err` to refuse.
#[doc(hidden)]
pub type HookFn = fn(&Ctx, &Hook) -> Result<Option<Values>>;

/// Commands and hooks of the plugin (generated by [`plugin!`]).
#[doc(hidden)]
pub struct Registry {
    pub commands: &'static [(&'static str, CommandFn)],
    pub hooks: &'static [(&'static str, HookFn)],
}

impl Registry {
    /// Handles a message of the kernel and produces the answer `{"ok":..}` / `{"err":..}`.
    pub fn dispatch(&self, msg: &Value) -> Value {
        match self.dispatch_inner(msg) {
            Ok(v) => json!({ "ok": v }),
            Err(e) => match e.code {
                Some(code) => json!({ "err": e.message, "code": code }),
                None => json!({ "err": e.message }),
            },
        }
    }

    fn dispatch_inner(&self, msg: &Value) -> Result<Value> {
        let ctx: Ctx =
            serde_json::from_value(msg.get("ctx").cloned().unwrap_or(Value::Null)).unwrap_or_default();
        match msg.get("kind").and_then(Value::as_str) {
            Some("command") => {
                let name = msg.get("name").and_then(Value::as_str).unwrap_or_default();
                let f = self
                    .commands
                    .iter()
                    .find(|(n, _)| *n == name)
                    .ok_or_else(|| Error::msg(format!("unknown command: {name}")))?
                    .1;
                f(&ctx, msg.get("args").cloned().unwrap_or(Value::Null))
            }
            Some("hook") => {
                let hook: Hook = serde_json::from_value(msg.clone())?;
                let key = format!("{}.{}", hook.resource, hook.hook);
                match self.hooks.iter().find(|(n, _)| *n == key) {
                    Some((_, f)) => Ok(match f(&ctx, &hook)? {
                        Some(v) => json!({ "values": v }),
                        None => Value::Null,
                    }),
                    None => Ok(Value::Null),
                }
            }
            other => Err(Error::msg(format!("unknown message type: {other:?}"))),
        }
    }

    pub fn command_names(&self) -> Vec<&'static str> {
        self.commands.iter().map(|c| c.0).collect()
    }
}

/// Declares hooks and commands of the plugin and, on wasm32, generates the exports of the ABI.
#[macro_export]
macro_rules! plugin {
    (
        $( hooks: { $( $hk:literal => $hf:path ),* $(,)? } $(,)? )?
        $( commands: { $( $ck:literal => $cf:path ),* $(,)? } $(,)? )?
    ) => {
        pub fn __msk_registry() -> $crate::Registry {
            $crate::Registry {
                commands: &[ $( $( ($ck, $cf as $crate::CommandFn) ),* )? ],
                hooks: &[ $( $( ($hk, $hf as $crate::HookFn) ),* )? ],
            }
        }

        #[cfg(target_arch = "wasm32")]
        #[allow(unsafe_code)]
        #[no_mangle]
        pub extern "C" fn msk_alloc(len: i32) -> i32 {
            $crate::abi::alloc(len)
        }

        #[cfg(target_arch = "wasm32")]
        #[allow(unsafe_code)]
        #[no_mangle]
        pub extern "C" fn msk_call(ptr: i32, len: i32) -> i64 {
            $crate::abi::call(ptr, len, &__msk_registry())
        }
    };
}
