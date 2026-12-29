//! Host services for the WASM logic: SQL (guard + RLS), resources, HTTP.
//!
//! The guest runs in a blocking thread (`spawn_blocking`); the database
//! operations use the transaction of the call (role of the plugin, context
//! of the user) through `Handle::block_on`.

use std::sync::Arc;

use mosaikit_db::Tx;
use mosaikit_runtime::Host;
use serde_json::{json, Value};

use crate::plugins::LoadedPlugin;
use crate::{Error, Kernel, Result};

pub const FUEL_COMMAND: u64 = 2_000_000_000;
pub const FUEL_HOOK: u64 = 500_000_000;
/// Fuel of a public command: anonymous visitors get a quarter of the budget of a command.
pub const FUEL_PUBLIC: u64 = 500_000_000;
const MAX_HTTP_BODY: usize = 4 << 20;

/// Maximum depth of the calls between plugins (A -> B -> C).
const MAX_CALL_DEPTH: u8 = 3;

pub(crate) struct KernelHost {
    rt: tokio::runtime::Handle,
    kernel: Option<Arc<Kernel>>,
    /// who runs the call; `None` for a public command (a visitor of a public link has no user)
    caller: Option<crate::Caller>,
    /// the tenant of the call
    tenant: uuid::Uuid,
    /// public mode: only `db.query` (SELECT, read only), `http.fetch` and `key.get` are available, and
    /// a key resolves only to the tenant's shared key or the platform's, never to a personal one
    public: bool,
    /// a public command declared with `write = true`: besides reading it may INSERT (never update or delete) into the
    /// tables the plugin declares with `insert_for = "visitor"`; the policies of the tables enforce which
    public_write: bool,
    calls: Vec<String>,
    depth: u8,
    tx: Option<Tx>,
    schema: String,
    plugin_id: String,
    network: Vec<String>,
    /// the services of `[[service_keys]]` the plugin declares: the only keys it may read
    service_keys: Vec<String>,
    /// the services of `service_keys` whose value is an address: its origin may be fetched
    address_services: Vec<String>,
    /// `[permissions] notify`: the plugin may notify
    notify: bool,
    /// `[permissions] notify_done`: other plugins whose notifications the logic may mark as read
    notify_done: Vec<String>,
    /// `[permissions] files_read`: the logic may read the Files area as the caller
    files_read: bool,
    /// `[permissions] resources_read`: the plugins whose resources the logic may list as the caller
    resources_read: Vec<String>,
    /// `[permissions] contributions`: the points whose contributions the logic may list and call
    contributions: Vec<String>,
    /// the resources the plugin declares (what `resource.set_attrs` checks the values against)
    resources: Vec<mosaikit_mskp::ResourceDecl>,
    /// code of the last error given to the logic (`Host::error_code`)
    last_code: Option<String>,
    /// notifications asked by the logic: sent after the commit of the operation
    deferred: Deferred,
}

/// Filter values of one item: field, value (`None` removes it).
pub(crate) type AttrValues = Vec<(String, Option<String>)>;

/// What the logic asked for during an operation and that happens once the operation has committed
/// (a rolled back operation does nothing): notifications and run tickets.
#[derive(Default)]
pub(crate) struct Deferred {
    pub(crate) notes: Vec<crate::notify::PluginNote>,
    /// notifications of the caller the logic has done with (`notify.done`), with the plugins it may touch
    pub(crate) done: Vec<crate::notify::NoteRef>,
    pub(crate) done_allowed: Vec<String>,
    pub(crate) tickets: Vec<crate::run_tickets::Prepared>,
    /// filter values of items (`resource.set_attrs`): item, field, value (`None` removes it)
    pub(crate) attrs: Vec<(uuid::Uuid, AttrValues)>,
    /// pictures of items for the cards of the Home (`resource.set_thumbnail`): item, `data:` image (`None` removes it)
    pub(crate) thumbs: Vec<(uuid::Uuid, Option<String>)>,
    /// changes of the metadata sheet of items (`resource.set_metadata`): item, fields (a `null` removes one)
    pub(crate) sheets: Vec<(uuid::Uuid, serde_json::Map<String, Value>)>,
}

impl Deferred {
    pub(crate) fn extend(&mut self, other: Deferred) {
        self.notes.extend(other.notes);
        self.done.extend(other.done);
        if !other.done_allowed.is_empty() {
            self.done_allowed = other.done_allowed;
        }
        self.tickets.extend(other.tickets);
        self.attrs.extend(other.attrs);
        self.thumbs.extend(other.thumbs);
        self.sheets.extend(other.sheets);
    }

    /// Sends the notifications and writes the tickets. A ticket that cannot be written is logged: the
    /// token the logic was given then never works (`run_ticket_invalid`).
    pub(crate) async fn flush(self, k: &Kernel, c: &crate::Caller, plugin: &str) {
        for t in &self.tickets {
            if let Err(e) = crate::run_tickets::insert(k, t).await {
                tracing::warn!(target: "plugin", plugin, "run ticket not written: {}", e.message);
            }
        }
        // the filter values and pictures the logic wrote: only for an item of the plugin the caller may change
        for id in self
            .attrs
            .iter()
            .map(|a| a.0)
            .chain(self.thumbs.iter().map(|t| t.0))
            .chain(self.sheets.iter().map(|t| t.0))
            .collect::<std::collections::BTreeSet<_>>()
        {
            let ok = crate::acl::meta(k, c, id)
                .await
                .is_ok_and(|m| m.plugin_id == plugin && matches!(m.my_level, "write" | "manage"));
            if !ok {
                tracing::warn!(target: "plugin", plugin, "attributes of {id} not written: not an item of the plugin the caller may change");
                continue;
            }
            for (_, list) in self.attrs.iter().filter(|a| a.0 == id) {
                crate::crud::store_attrs(k, id, list).await;
            }
            for (_, data) in self.thumbs.iter().filter(|t| t.0 == id) {
                crate::crud::store_thumb(k, id, data.as_deref()).await;
            }
            for (_, patch) in self.sheets.iter().filter(|a| a.0 == id) {
                if let Err(e) = crate::metadata::merge(k, c, id, patch).await {
                    tracing::warn!(target: "plugin", plugin, "metadata sheet of {id} not written: {}", e.message);
                }
            }
        }
        crate::notify::flush(k, c, plugin, self.notes).await;
        crate::notify::flush_done(k, c, plugin, &self.done_allowed, self.done).await;
    }
}

type Params = Vec<Value>;

fn params(req: &Value) -> Params {
    req.get("params").and_then(Value::as_array).cloned().unwrap_or_default()
}

/// Binds the JSON parameters: null, bool, integers, decimals, text; objects/arrays as json.
pub(crate) fn bind_json(mut q: mosaikit_db::Query, params: &[Value]) -> mosaikit_db::Query {
    for p in params {
        q = q.bind(mosaikit_db::Param::from_json(p));
    }
    q
}

impl KernelHost {
    /// The person who runs the call (not available to a public command).
    fn user(&self) -> std::result::Result<crate::Caller, String> {
        self.caller.clone().ok_or_else(|| "operation not available in a public link".to_string())
    }

    fn tx(&mut self) -> std::result::Result<&mut Tx, String> {
        self.tx.as_mut().ok_or_else(|| "transaction not available".to_string())
    }

    fn db(&mut self, rows: bool, req: &Value) -> std::result::Result<Value, String> {
        let sql = req.get("sql").and_then(Value::as_str).ok_or("missing sql")?;
        let checked = mosaikit_sql_guard::check_query(sql, &self.schema).map_err(|e| e.to_string())?;
        if self.public && checked.kind != mosaikit_sql_guard::Kind::Select {
            // a public command that writes may only insert: the policies of a `visitor` table do the rest
            if !(self.public_write && checked.kind == mosaikit_sql_guard::Kind::Insert) {
                return Err(if self.public_write {
                    "a public command can only read and insert".to_string()
                } else {
                    "a public command can only read".to_string()
                });
            }
        }
        let params = params(req);
        let rt = self.rt.clone();
        let tx = self.tx()?;
        if rows && !checked.produces_rows() {
            return Err("db.query requires SELECT or RETURNING: use db.exec".to_string());
        }
        let select = checked.kind == mosaikit_sql_guard::Kind::Select;
        // savepoint inside plugin_sql: an SQL error does not poison the transaction of the call
        rt.block_on(async move {
            tx.plugin_sql(&checked.sql, select, rows, &params).await.map_err(|e| Error::from(e).message)
        })
    }

    fn resource(&mut self, op: &str, req: &Value) -> std::result::Result<Value, String> {
        let rt = self.rt.clone();
        let (k, tenant) = (self.kernel.clone(), self.tenant);
        let tx = self.tx()?;
        match op {
            "resource.create" => {
                let kind = req.get("kind").and_then(Value::as_str).unwrap_or_default().to_string();
                let title = req.get("title").and_then(Value::as_str).unwrap_or_default().to_string();
                let parent = req.get("parent").and_then(Value::as_str).map(str::to_string);
                let parent = match parent.map(|p| p.parse::<uuid::Uuid>()) {
                    Some(Ok(p)) => Some(p),
                    Some(Err(_)) => return Err("invalid parent".into()),
                    None => None,
                };
                rt.block_on(async move {
                    if let Some(k) = &k {
                        crate::quotas::check(k, tenant, crate::quotas::Add::items(1))
                            .await
                            .map_err(|e| e.message)?;
                    }
                    tx.create_resource(&kind, &title, parent, &json!({}))
                        .await
                        .map(|id| Value::String(id.to_string()))
                        .map_err(|e| Error::from(e).message)
                })
            }
            _ => {
                let id = req.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
                let Ok(id) = id.parse::<uuid::Uuid>() else { return Err("invalid id".into()) };
                rt.block_on(async move {
                    tx.delete_resource(id).await.map(|_| Value::Null).map_err(|e| Error::from(e).message)
                })
            }
        }
    }

    /// The plugin `target` contributes to a point this plugin declared in `permissions.contributions`.
    fn contributes_to_declared_point(&self, target: &str) -> bool {
        let Some(k) = &self.kernel else { return false };
        k.plugins
            .active(target)
            .is_ok_and(|p| p.manifest.contributes.iter().any(|c| self.contributions.contains(&c.point)))
    }

    /// Command of another plugin declared in `permissions.calls`, with the same
    /// user: the called plugin runs in its own transaction and with its own rules.
    fn plugin_call(&mut self, req: &Value) -> std::result::Result<Value, String> {
        let target = req.get("plugin").and_then(Value::as_str).ok_or("missing plugin")?.to_string();
        let name = req.get("name").and_then(Value::as_str).ok_or("missing name")?.to_string();
        let args = req.get("args").cloned().unwrap_or(Value::Null);
        // a run ticket names one plugin: with the rights of the person it never reaches another
        if self.caller.as_ref().is_some_and(|c| c.run.is_some()) {
            return Err("plugin.call is not available in a call on behalf of a run".into());
        }
        if !self.calls.contains(&target) && !self.contributes_to_declared_point(&target) {
            return Err(format!("plugin not declared in permissions.calls: {target}"));
        }
        if self.depth >= MAX_CALL_DEPTH {
            return Err("too many nested calls between plugins".into());
        }
        let k = self.kernel.clone().ok_or("kernel not available")?;
        if k.db.is_sqlite() {
            // SQLite has one write transaction at a time: the one of the caller is open
            return Err("plugin.call requires PostgreSQL".into());
        }
        let (caller, depth) = (self.user()?, self.depth + 1);
        self.rt.block_on(async move {
            crate::crud::call_depth(&k, &caller, &target, &name, args, depth).await.map_err(|e| e.message)
        })
    }

    /// `http.fetch`: an origin declared in `permissions.network` (or the address an Administrator set for
    /// an address service of `[[service_keys]]`). The request goes through the same checks as the page
    /// probe (public addresses only, see `webfetch::request`). With `key` (a service of the plugin) the
    /// host adds the key in use for the caller as `Authorization: Bearer ...`: the plugin never reads it.
    fn http(&mut self, req: &Value) -> std::result::Result<Value, String> {
        let url = req.get("url").and_then(Value::as_str).ok_or("missing url")?.to_string();
        let origin = crate::config::origin_of(&url);
        let k = self.kernel.clone().ok_or("kernel not available")?;
        let caller = self.caller.clone();
        let tenant = self.tenant;
        let allowed = self.network.contains(&origin);
        // the deployer's private destinations, only for the origins this plugin declares
        let exempt = crate::webfetch::private_exemptions(&k, &self.network);
        let address_services = self.address_services.clone();
        let key_service = req.get("key").and_then(Value::as_str).map(str::to_string);
        if let Some(s) = &key_service {
            if !self.service_keys.iter().any(|x| x == s) {
                return Err(format!("the plugin does not declare the service {s} in [[service_keys]]"));
            }
        }
        let method = match req.get("method").and_then(Value::as_str).unwrap_or("GET") {
            "GET" => reqwest::Method::GET,
            "POST" => reqwest::Method::POST,
            "PUT" => reqwest::Method::PUT,
            "DELETE" => reqwest::Method::DELETE,
            m => return Err(format!("method not allowed: {m}")),
        };
        let body = req.get("body").and_then(Value::as_str).map(str::to_string);
        self.rt.block_on(async move {
            if !allowed {
                let mut by_address = false;
                for s in &address_services {
                    if let Ok(Some(a)) = key_for(&k, caller.as_ref(), tenant, s).await {
                        by_address |= crate::config::origin_of(&a) == origin;
                    }
                }
                if !by_address {
                    return Err(format!("origin not declared in permissions.network: {origin}"));
                }
            }
            let mut headers = Vec::new();
            if let Some(s) = key_service {
                match key_for(&k, caller.as_ref(), tenant, &s).await.map_err(|e| e.message)? {
                    Some(key) => headers.push(("authorization".to_string(), format!("Bearer {key}"))),
                    None => return Err(format!("no key of the service {s} is set")),
                }
            }
            let r = crate::webfetch::request(&k, method, &url, &headers, body, MAX_HTTP_BODY + 1, &exempt)
                .await
                .map_err(|e| e.message)?;
            if r.body.len() > MAX_HTTP_BODY {
                return Err("HTTP response over 4 MB".to_string());
            }
            Ok(json!({ "status": r.status, "body": String::from_utf8_lossy(&r.body) }))
        })
    }
}

impl KernelHost {
    /// `key.get`: the key of an outside service in use for the caller (own, else the tenant's, else
    /// the platform's), only for a service the plugin declares in `[[service_keys]]`; `null` if none.
    fn key(&mut self, req: &Value) -> std::result::Result<Value, String> {
        let service = req.get("service").and_then(Value::as_str).ok_or("missing service")?;
        if !self.service_keys.iter().any(|s| s == service) {
            return Err(format!("the plugin does not declare the service {service} in [[service_keys]]"));
        }
        let k = self.kernel.clone().ok_or("kernel not available")?;
        let caller = self.caller.clone();
        let tenant = self.tenant;
        let service = service.to_string();
        self.rt.block_on(async move {
            key_for(&k, caller.as_ref(), tenant, &service).await.map(|v| json!(v)).map_err(|e| e.message)
        })
    }
}

impl KernelHost {
    /// `notify`: queues a notification to the caller or, with `resource`, to the people who can see the
    /// item. Shape and rate are checked now; the people are resolved and the notification is sent once
    /// the operation has committed (an item created by the same operation is visible only then, and a
    /// rolled back operation notifies nobody).
    fn notify(&mut self, req: &Value) -> std::result::Result<Value, String> {
        if !self.notify {
            return Err("the plugin does not declare `notify` in [permissions]".into());
        }
        let n: crate::notify::PluginNote =
            serde_json::from_value(req.clone()).map_err(|e| format!("invalid notification: {e}"))?;
        let k = self.kernel.clone().ok_or("kernel not available")?;
        crate::notify::check_note(&k, &self.user()?, &self.plugin_id, &n).map_err(|e| e.message)?;
        self.deferred.notes.push(n);
        Ok(Value::Null)
    }

    /// `resource.set_attrs {resource, id, attrs: {field: value}}`: the values the Home filters on, for fields declared
    /// with `filter = true`, written when the operation commits (a `null` removes one). For an item of this plugin that the
    /// caller may change. A save of the item writes them again from the values of the item.
    fn set_attrs(&mut self, req: &Value) -> std::result::Result<Value, Coded> {
        self.user().map_err(|m| Coded("permission_denied", m))?;
        let bad = |m: &str| Coded("invalid_argument", m.to_string());
        let id = req
            .get("id")
            .and_then(Value::as_str)
            .and_then(|s| s.parse::<uuid::Uuid>().ok())
            .ok_or_else(|| bad("id is required"))?;
        let name = req.get("resource").and_then(Value::as_str).ok_or_else(|| bad("resource is required"))?;
        let d = self.resources.iter().find(|r| r.name == name).ok_or_else(|| bad("unknown resource"))?;
        let attrs = req.get("attrs").and_then(Value::as_object).ok_or_else(|| bad("attrs is required"))?;
        let mut out = Vec::new();
        for (key, v) in attrs {
            let f = d
                .fields
                .iter()
                .find(|f| &f.key == key && f.filter)
                .ok_or_else(|| bad(&format!("'{key}' is not a field with `filter = true`")))?;
            // the same checks and forms as the save of an item
            let one: serde_json::Map<String, Value> = [(key.clone(), v.clone())].into_iter().collect();
            let done =
                crate::crud::coerce(d, &one, None).map_err(|e| Coded("invalid_argument", e.message))?;
            out.push((f.key.clone(), crate::crud::attr_text(done.get(key).unwrap_or(&Value::Null))));
        }
        self.deferred.attrs.push((id, out));
        Ok(Value::Null)
    }

    /// `resource.set_metadata {id, data: {field: value}}`: fields of the metadata sheet of an item of this plugin (the base
    /// profile and the `[[metadata]]` fields of its kind), merged into the sheet when the operation commits; a `null`
    /// removes a field. For an item the caller may change; the values are checked as when a person saves the sheet.
    fn set_metadata(&mut self, req: &Value) -> std::result::Result<Value, Coded> {
        self.user().map_err(|m| Coded("permission_denied", m))?;
        let bad = |m: &str| Coded("invalid_argument", m.to_string());
        let id = req
            .get("id")
            .and_then(Value::as_str)
            .and_then(|s| s.parse::<uuid::Uuid>().ok())
            .ok_or_else(|| bad("id is required"))?;
        let data = req.get("data").and_then(Value::as_object).ok_or_else(|| bad("data is required"))?;
        self.deferred.sheets.push((id, data.clone()));
        Ok(Value::Null)
    }

    /// `resource.set_thumbnail {id, data}`: the picture of the card of the Home (a small `data:` png, jpeg, webp or gif; `null`
    /// removes it), written when the operation commits.
    fn set_thumbnail(&mut self, req: &Value) -> std::result::Result<Value, Coded> {
        self.user().map_err(|m| Coded("permission_denied", m))?;
        let bad = |m: &str| Coded("invalid_argument", m.to_string());
        let id = req
            .get("id")
            .and_then(Value::as_str)
            .and_then(|s| s.parse::<uuid::Uuid>().ok())
            .ok_or_else(|| bad("id is required"))?;
        let data = match req.get("data") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) if crate::crud::valid_thumb(s) => Some(s.clone()),
            Some(_) => {
                return Err(bad(
                    "data is a `data:` png, jpeg, webp or gif image of at most 400000 characters",
                ))
            }
        };
        self.deferred.thumbs.push((id, data));
        Ok(Value::Null)
    }

    /// The notifications of the caller about an item or a place are done with: marked as read when the
    /// operation commits. Own plugin always; another one when `[permissions] notify_done` names it.
    fn notify_done(&mut self, req: &Value) -> std::result::Result<Value, String> {
        let r: crate::notify::NoteRef =
            serde_json::from_value(req.clone()).map_err(|e| format!("invalid reference: {e}"))?;
        let source = r.plugin.clone().unwrap_or_else(|| self.plugin_id.clone());
        if source != self.plugin_id && !self.notify_done.contains(&source) {
            return Err(format!("plugin not declared in permissions.notify_done: {source}"));
        }
        if r.resource.is_none() && r.at.as_deref().map(str::trim).unwrap_or("").is_empty() {
            return Err("name the item (resource) or the place (at) of the notifications".into());
        }
        self.deferred.done.push(r);
        self.deferred.done_allowed = self.notify_done.clone();
        Ok(Value::Null)
    }
}

/// The key of a service in use for the call: for a person, own, else the tenant's, else the
/// platform's; for a public command (no person) only the tenant's shared key or the platform's.
async fn key_for(
    k: &Kernel,
    caller: Option<&crate::Caller>,
    tenant: uuid::Uuid,
    service: &str,
) -> Result<Option<String>> {
    match caller {
        Some(c) => crate::tenancy::keys::key_in_use(k, c, service).await,
        None => crate::tenancy::keys::key_for_public(k, tenant, service).await,
    }
}

/// An error of a host operation with the stable code the logic receives.
struct Coded(&'static str, String);

fn coded_of(e: Error) -> Coded {
    use crate::Kind;
    let code = match e.kind {
        Kind::Forbidden | Kind::Unauthorized => "permission_denied",
        Kind::NotFound => "not_found",
        Kind::BadRequest => "invalid_argument",
        Kind::TooMany => "rate_limited",
        _ => "internal",
    };
    // a file the caller does not see and a file that does not exist look the same
    Coded(code, e.message)
}

impl KernelHost {
    /// `files.list`, `files.describe`, `files.read`: the Files area with the permissions of the caller
    /// (the rules of the Files UI, run on a read transaction of the plugin that owns the files). Needs
    /// `[permissions] files_read`. The answer has no storage path and no key. Errors carry a code:
    /// `permission_denied`, `not_found`, `invalid_argument`.
    fn files(&mut self, op: &str, req: &Value) -> std::result::Result<Value, Coded> {
        if !self.files_read {
            return Err(Coded(
                "permission_denied",
                "the plugin does not declare `files_read` in [permissions]".into(),
            ));
        }
        let k = self.kernel.clone().ok_or_else(|| Coded("internal", "kernel not available".into()))?;
        let c = self.user().map_err(|m| Coded("permission_denied", m))?;
        let uuid = |key: &str| -> std::result::Result<Option<uuid::Uuid>, Coded> {
            match req.get(key) {
                None | Some(Value::Null) => Ok(None),
                Some(Value::String(s)) => {
                    s.parse().map(Some).map_err(|_| Coded("invalid_argument", format!("invalid {key}")))
                }
                Some(_) => Err(Coded("invalid_argument", format!("invalid {key}"))),
            }
        };
        let source = match req.get("plugin") {
            None | Some(Value::Null) => crate::files::DEFAULT_SOURCE.to_string(),
            Some(Value::String(s)) => s.clone(),
            Some(_) => return Err(Coded("invalid_argument", "invalid plugin".into())),
        };
        let json_of = |e: &crate::files::Entry| serde_json::to_value(e).unwrap_or(Value::Null);
        match op {
            "files.list" => {
                let parent = uuid("parent")?;
                let (rows, truncated) =
                    self.rt.block_on(crate::files::host_list(&k, &c, &source, parent)).map_err(coded_of)?;
                Ok(json!({ "entries": rows.iter().map(json_of).collect::<Vec<_>>(), "truncated": truncated }))
            }
            "files.describe" => {
                let id = uuid("id")?.ok_or(Coded("invalid_argument", "missing id".into()))?;
                let e =
                    self.rt.block_on(crate::files::host_describe(&k, &c, &source, id)).map_err(coded_of)?;
                Ok(json_of(&e))
            }
            _ => {
                let id = uuid("id")?.ok_or(Coded("invalid_argument", "missing id".into()))?;
                let max = match req.get("max_bytes") {
                    Some(v) => v
                        .as_u64()
                        .ok_or(Coded("invalid_argument", "max_bytes must be a positive integer".into()))?
                        as usize,
                    None => crate::files::HOST_READ_CEILING,
                };
                let (e, data, truncated) =
                    self.rt.block_on(crate::files::host_read(&k, &c, &source, id, max)).map_err(coded_of)?;
                use base64::Engine as _;
                Ok(json!({
                    "entry": json_of(&e),
                    "base64": base64::engine::general_purpose::STANDARD.encode(&data),
                    "size": data.len(),
                    "truncated": truncated,
                }))
            }
        }
    }
}

impl KernelHost {
    /// `contributions.list {point}`: the contributions to a point the manifest declares, of the plugins that
    /// are on in the tenant and that the caller may use: `[{ plugin, id, label, data }]`.
    fn contributions_list(&mut self, req: &Value) -> std::result::Result<Value, Coded> {
        let point = req.get("point").and_then(Value::as_str).unwrap_or("");
        if !self.contributions.iter().any(|p| p == point) {
            return Err(Coded(
                "permission_denied",
                "the point is not declared in `contributions` in [permissions]".into(),
            ));
        }
        let k = self.kernel.clone().ok_or_else(|| Coded("internal", "kernel not available".into()))?;
        let c = self.user().map_err(|m| Coded("permission_denied", m))?;
        let point = point.to_string();
        self.rt.block_on(crate::resource_list::contributions(&k, &c, &point)).map_err(coded_of)
    }
}

impl KernelHost {
    /// `resources.list`: see [`crate::resource_list`]. The manifest names the plugins that may be listed.
    fn resources_list(&mut self, req: &Value) -> std::result::Result<Value, Coded> {
        let k = self.kernel.clone().ok_or_else(|| Coded("internal", "kernel not available".into()))?;
        let c = self.user().map_err(|m| Coded("permission_denied", m))?;
        let allowed = self.resources_read.clone();
        self.rt.block_on(crate::resource_list::list_from_logic(&k, &c, &allowed, req)).map_err(coded_of)
    }
}

impl KernelHost {
    /// `resource.shares`: see [`crate::visibility::shares_from_logic`].
    fn resource_shares(&mut self, req: &Value) -> std::result::Result<Value, Coded> {
        let k = self.kernel.clone().ok_or_else(|| Coded("internal", "kernel not available".into()))?;
        let c = self.user().map_err(|m| Coded("permission_denied", m))?;
        let (plugin, allowed) = (self.plugin_id.clone(), self.resources_read.clone());
        self.rt
            .block_on(crate::visibility::shares_from_logic(&k, &c, &plugin, &allowed, req))
            .map_err(coded_of)
    }
}

impl KernelHost {
    /// `resource.visibility`: see [`crate::visibility::of_from_logic`].
    fn resource_visibility(&mut self, req: &Value) -> std::result::Result<Value, Coded> {
        let k = self.kernel.clone().ok_or_else(|| Coded("internal", "kernel not available".into()))?;
        let c = self.user().map_err(|m| Coded("permission_denied", m))?;
        let (plugin, allowed) = (self.plugin_id.clone(), self.resources_read.clone());
        self.rt.block_on(crate::visibility::of_from_logic(&k, &c, &plugin, &allowed, req)).map_err(coded_of)
    }
}

impl KernelHost {
    /// `resource.can`: `{ id, action }` -> `{ allowed }`, see [`crate::actions::allowed`]. The item is of this plugin
    /// or of one in `resources_read`; the caller is the person the call runs for.
    fn resource_can(&mut self, req: &Value) -> std::result::Result<Value, Coded> {
        let k = self.kernel.clone().ok_or_else(|| Coded("internal", "kernel not available".into()))?;
        let c = self.user().map_err(|m| Coded("permission_denied", m))?;
        let (plugin, allowed) = (self.plugin_id.clone(), self.resources_read.clone());
        let id: uuid::Uuid = req
            .get("id")
            .and_then(Value::as_str)
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| Coded("invalid_argument", "id is required".into()))?;
        let action = req
            .get("action")
            .and_then(Value::as_str)
            .ok_or_else(|| Coded("invalid_argument", "action is required".into()))?
            .to_string();
        self.rt
            .block_on(async {
                let m = crate::acl::meta(&k, &c, id).await?;
                if m.plugin_id != plugin && !allowed.contains(&m.plugin_id) {
                    return Err(crate::Error::forbidden(
                        "the item is not of this plugin or of one declared in `resources_read` in [permissions]",
                    )
                    .with_code("permission_denied"));
                }
                let ok = crate::actions::allowed(&k, &c, id, &action).await?;
                Ok(json!({ "allowed": ok }))
            })
            .map_err(coded_of)
    }
}

impl KernelHost {
    /// `resource.share_set` / `resource.share_remove`: `{ id, principal_type, principal_id?, level, actions? }` /
    /// `{ id, principal_type, principal_id? }`. The rules of the share dialog (the caller manages the item, the
    /// `share` permission of the plugin, the actions the plugin declares), the people are notified. The item is of
    /// this plugin or of one in `resources_read`.
    fn resource_share(&mut self, req: &Value, remove: bool) -> std::result::Result<Value, Coded> {
        let k = self.kernel.clone().ok_or_else(|| Coded("internal", "kernel not available".into()))?;
        let c = self.user().map_err(|m| Coded("permission_denied", m))?;
        let (plugin, allowed) = (self.plugin_id.clone(), self.resources_read.clone());
        let bad = |m: &str| Coded("invalid_argument", m.to_string());
        let id: uuid::Uuid = req
            .get("id")
            .and_then(Value::as_str)
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| bad("id is required"))?;
        let ptype = req
            .get("principal_type")
            .and_then(Value::as_str)
            .ok_or_else(|| bad("principal_type is required"))?
            .to_string();
        let pid: uuid::Uuid = match (ptype.as_str(), req.get("principal_id").and_then(Value::as_str)) {
            ("all", _) => uuid::Uuid::nil(),
            (_, Some(s)) => s.parse().map_err(|_| bad("principal_id is not an id"))?,
            _ => return Err(bad("principal_id is required")),
        };
        let level = if remove {
            None
        } else {
            let l = req.get("level").and_then(Value::as_str).ok_or_else(|| bad("level is required"))?;
            Some(crate::acl::Level::parse(l).map_err(|e| Coded("invalid_argument", e.message))?)
        };
        let actions: Option<Vec<String>> = match req.get("actions") {
            None | Some(Value::Null) => None,
            Some(Value::Array(a)) => Some(
                a.iter()
                    .map(|x| x.as_str().map(str::to_string).ok_or_else(|| bad("actions: names")))
                    .collect::<std::result::Result<_, _>>()?,
            ),
            Some(_) => return Err(bad("actions must be a list of names")),
        };
        self.rt
            .block_on(async {
                let m = crate::acl::meta(&k, &c, id).await?;
                if m.plugin_id != plugin && !allowed.contains(&m.plugin_id) {
                    return Err(crate::Error::forbidden(
                        "the item is not of this plugin or of one declared in `resources_read` in [permissions]",
                    )
                    .with_code("permission_denied"));
                }
                crate::acl::set_grant_with(&k, &c, id, &ptype, pid, level, actions.as_deref()).await?;
                Ok(json!({ "ok": true }))
            })
            .map_err(coded_of)
    }
}

impl KernelHost {
    /// `runs.mint`: see [`crate::run_tickets::prepare_from_logic`]. Not in a nested call (a ticket names the plugin
    /// that runs, and the caller of a nested call is another plugin's), not in a call on behalf of a run (a ticket
    /// cannot mint a ticket); the ticket is written once the command has committed.
    fn runs_mint(&mut self, req: &Value) -> std::result::Result<Value, Coded> {
        let k = self.kernel.clone().ok_or_else(|| Coded("internal", "kernel not available".into()))?;
        let c = self.user().map_err(|m| Coded("permission_denied", m))?;
        if c.run.is_some() || self.depth > 0 {
            return Err(Coded(
                "permission_denied",
                "runs.mint is not available in a nested call or in a call on behalf of a run".into(),
            ));
        }
        if self.deferred.tickets.len() >= crate::run_tickets::MAX_MINTS_PER_COMMAND {
            return Err(Coded("run_too_many", "too many run tickets in one command".into()));
        }
        let plugin = self.plugin_id.clone();
        let t = self
            .rt
            .block_on(crate::run_tickets::prepare_from_logic(&k, &c, &plugin, req))
            .map_err(coded_of)?;
        let answer = t.answer();
        self.deferred.tickets.push(t);
        Ok(answer)
    }
}

impl KernelHost {
    /// `directory.search`: see [`crate::plugin_directory`]. Refused in a public link and in a call on
    /// behalf of a run ticket; the manifest, the right of the caller and the limits are checked there.
    fn directory(&mut self, req: &Value) -> std::result::Result<Value, Coded> {
        let k = self.kernel.clone().ok_or_else(|| Coded("internal", "kernel not available".into()))?;
        let c = self.user().map_err(|m| Coded("permission_denied", m))?;
        let plugin = self.plugin_id.clone();
        self.rt.block_on(crate::plugin_directory::search_from_logic(&k, &c, &plugin, req)).map_err(coded_of)
    }
}

impl Host for KernelHost {
    fn error_code(&mut self) -> Option<String> {
        self.last_code.take()
    }

    fn call(&mut self, op: &str, req: &Value) -> std::result::Result<Value, String> {
        self.last_code = None;
        // a refusal in a public link carries the code of a missing permission, like the other callers
        if self.public && op == "directory.search" {
            self.last_code = Some("permission_denied".into());
            return Err("operation not available in a public link: directory.search".into());
        }
        // a public command is default deny: reading, outside requests and keys, nothing else; one declared with `write`
        // also has `db.exec` (inserts into the tables made for visitors: `db()` and the policies decide)
        if self.public
            && !(matches!(op, "db.query" | "http.fetch" | "key.get")
                || (self.public_write && op == "db.exec"))
        {
            return Err(format!("operation not available in a public link: {op}"));
        }
        match op {
            "files.list" | "files.describe" | "files.read" => {
                self.files(op, req).map_err(|Coded(code, m)| {
                    self.last_code = Some(code.to_string());
                    m
                })
            }
            "contributions.list" => self.contributions_list(req).map_err(|Coded(code, m)| {
                self.last_code = Some(code.to_string());
                m
            }),
            "resources.list" => self.resources_list(req).map_err(|Coded(code, m)| {
                self.last_code = Some(code.to_string());
                m
            }),
            "resource.shares" => self.resource_shares(req).map_err(|Coded(code, m)| {
                self.last_code = Some(code.to_string());
                m
            }),
            "resource.visibility" => self.resource_visibility(req).map_err(|Coded(code, m)| {
                self.last_code = Some(code.to_string());
                m
            }),
            "resource.can" => self.resource_can(req).map_err(|Coded(code, m)| {
                self.last_code = Some(code.to_string());
                m
            }),
            "resource.share_set" | "resource.share_remove" => {
                self.resource_share(req, op == "resource.share_remove").map_err(|Coded(code, m)| {
                    self.last_code = Some(code.to_string());
                    m
                })
            }
            "directory.search" => self.directory(req).map_err(|Coded(code, m)| {
                self.last_code = Some(code.to_string());
                m
            }),
            "runs.mint" => self.runs_mint(req).map_err(|Coded(code, m)| {
                self.last_code = Some(code.to_string());
                m
            }),
            "db.query" => self.db(true, req),
            "db.exec" => self.db(false, req),
            "resource.create" | "resource.delete" => self.resource(op, req),
            "http.fetch" => self.http(req),
            "plugin.call" => self.plugin_call(req),
            "key.get" => self.key(req),
            "resource.set_attrs" => self.set_attrs(req).map_err(|Coded(code, m)| {
                self.last_code = Some(code.to_string());
                m
            }),
            "resource.set_metadata" => self.set_metadata(req).map_err(|Coded(code, m)| {
                self.last_code = Some(code.to_string());
                m
            }),
            "resource.set_thumbnail" => self.set_thumbnail(req).map_err(|Coded(code, m)| {
                self.last_code = Some(code.to_string());
                m
            }),
            "notify" => self.notify(req),
            "notify.done" => self.notify_done(req),
            other => Err(format!("unknown host operation: {other}")),
        }
    }

    fn log(&mut self, msg: &str) {
        tracing::info!(target: "plugin", plugin = %self.plugin_id, "{msg}");
    }
}

/// Runs the logic of the plugin in the transaction `tx`. On error the
/// transaction is discarded (rollback).
#[allow(clippy::too_many_arguments)]
pub(crate) async fn run(
    k: &Kernel,
    c: &crate::Caller,
    p: &Arc<LoadedPlugin>,
    tx: Tx,
    mut msg: Value,
    fuel: u64,
    depth: u8,
    notes: &mut Deferred,
) -> Result<(Value, Tx)> {
    // what the caller may do in the plugin: the logic enforces the permissions it declares
    let perms = crate::access::effective(k, c, &p.id).await?;
    let mut config = crate::plugins::config::for_logic(k, &p.id).await?;
    // the settings of the tenant that runs the command (`[[config]] scope = "tenant"`), by key
    let own = crate::plugins::config::tenant_for_logic(k, &p.id, c.tenant.tenant_id).await?;
    if !own.is_empty() {
        if let Some(m) = config.as_object_mut() {
            m.extend(own);
        }
    }
    if let Some(ctx) = msg.get_mut("ctx").filter(|v| v.is_object()) {
        ctx["perms"] = json!(perms);
        // the groups of the caller in the tenant
        ctx["groups"] = groups_of(k, c).await?;
        // the settings of the plugin chosen by the Administrator (`[[config]]`)
        ctx["config"] = config;
    }
    let host = new_host(p, tx, Some(c.clone()), c.tenant.tenant_id, false, depth, k);
    exec(k, p, host, msg, fuel, notes).await
}

fn new_host(
    p: &Arc<LoadedPlugin>,
    tx: Tx,
    caller: Option<crate::Caller>,
    tenant: uuid::Uuid,
    public: bool,
    depth: u8,
    k: &Kernel,
) -> KernelHost {
    KernelHost {
        rt: tokio::runtime::Handle::current(),
        kernel: k.arc(),
        caller,
        tenant,
        public,
        public_write: false,
        calls: p.manifest.permissions.calls.clone(),
        depth,
        tx: Some(tx),
        schema: p.schema(),
        plugin_id: p.id.clone(),
        network: p.manifest.permissions.network.clone(),
        service_keys: p.manifest.service_keys.iter().map(|s| s.id.clone()).collect(),
        address_services: p
            .manifest
            .service_keys
            .iter()
            .filter(|s| s.address)
            .map(|s| s.id.clone())
            .collect(),
        notify: p.manifest.permissions.notify,
        notify_done: p.manifest.permissions.notify_done.clone(),
        files_read: p.manifest.permissions.files_read,
        resources_read: p.manifest.permissions.resources_read.clone(),
        contributions: p.manifest.permissions.contributions.clone(),
        resources: p.manifest.resources.clone(),
        last_code: None,
        deferred: Deferred::default(),
    }
}

async fn exec(
    k: &Kernel,
    p: &Arc<LoadedPlugin>,
    host: KernelHost,
    msg: Value,
    fuel: u64,
    notes: &mut Deferred,
) -> Result<(Value, Tx)> {
    let module = p.module.clone().ok_or_else(|| Error::bad(format!("{} has no WASM logic", p.id)))?;
    let engine = k.engine.clone();
    let (res, host) =
        tokio::task::spawn_blocking(move || engine.call_with_fuel(&module, &msg, host, fuel)).await?;
    let tx = host.tx.ok_or_else(|| Error::internal("transaction lost"))?;
    let asked = host.deferred;
    let reply = res?;
    if let Some(e) = reply.get("err") {
        // the message of the plugin itself: its own code, so the interface shows it instead of the
        // generic text of `bad_request`
        let err = Error::bad(e.as_str().map(str::to_string).unwrap_or_else(|| e.to_string()))
            .with_code("plugin_error");
        return Err(match reply.get("code").and_then(Value::as_str) {
            Some(c) => err.with_plugin_code(c),
            None => err,
        });
    }
    notes.extend(asked);
    Ok((reply.get("ok").cloned().unwrap_or(Value::Null), tx))
}

/// Runs a public command of the plugin for a visitor of a public link, in the (read only) transaction
/// `tx` that carries the link context. No user: the logic gets `ctx.public = true` and
/// `ctx.link_resource`, the settings without secrets and no groups or permissions.
pub(crate) async fn run_public(
    k: &Kernel,
    r: &crate::links::Resolved,
    p: &Arc<LoadedPlugin>,
    tx: Tx,
    name: &str,
    args: Value,
    write: bool,
) -> Result<(Value, Tx)> {
    let msg = json!({
        "abi": 1, "kind": "command", "name": name, "args": args,
        "ctx": {
            "public": true,
            "link_resource": r.resource.to_string(),
            "tenant": r.tenant.to_string(),
            "plugin": p.id,
            "perms": [],
            "groups": [],
            "config": crate::plugins::config::for_public_logic(k, &p.id).await?,
        },
    });
    let mut host = new_host(p, tx, None, r.tenant, true, 0, k);
    host.public_write = write;
    let mut notes = Deferred::default();
    exec(k, p, host, msg, FUEL_PUBLIC, &mut notes).await
}

/// `ctx.groups`: `[{"id", "name"}]`, the groups of the tenant the caller belongs to (by name).
async fn groups_of(k: &Kernel, c: &crate::Caller) -> Result<Value> {
    let rows = mosaikit_db::query(
        "select g.id, g.name from core.groups g join core.group_members gm on gm.group_id = g.id
         where gm.user_id = $1 and g.tenant_id = $2 and g.builtin is null order by g.name, g.id",
    )
    .bind(c.user.user_id)
    .bind(c.tenant.tenant_id)
    .fetch_all(&k.db)
    .await?;
    Ok(Value::Array(
        rows.iter()
            .map(|r| json!({ "id": r.get::<uuid::Uuid, _>(0).to_string(), "name": r.get::<String, _>(1) }))
            .collect(),
    ))
}

pub(crate) fn ctx_json(c: &crate::Caller, plugin: &str) -> Value {
    let mut v = json!({
        "user": c.user.user_id.to_string(),
        "username": c.user.username,
        "tenant": c.tenant.tenant_id.to_string(),
        "plugin": plugin,
    });
    // a call on behalf of a run ticket: the command can tell (and must not trust its arguments for this)
    if let Some(r) = &c.run {
        v["on_behalf"] = json!({ "run_ref": r.run_ref });
        if let (Some(id), Some(name)) = (r.scheduled_by, &r.schedule_name) {
            v["on_behalf"]["schedule"] = json!(name);
            v["on_behalf"]["schedule_id"] = json!(id.to_string());
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{pack_dir, start};
    use serde_json::json;

    fn package() -> Vec<u8> {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("plugin.toml"),
            r#"
id = "com.example.sheets"
name = "Sheets"
version = "1.0.0"
kind = "app"
description = "Sheets"
[requires]
mosaikit = ">=1.6, <2"
api = 1
[contribution]
icon = "S"
label = "Sheets"
[[resources]]
name = "sheets"
label = "Sheets"
title_field = "title"
fields = [
  { key = "title", label = "Title", kind = "text", required = true },
  { key = "themes", label = "Themes", kind = "tags", filter = true },
  { key = "year", label = "Year", kind = "number", filter = true },
]
[ui]
entry = "index.html"
"#,
        )
        .unwrap();
        std::fs::create_dir_all(dir.path().join("ui")).unwrap();
        std::fs::write(dir.path().join("ui").join("index.html"), "<!doctype html><title>s</title>").unwrap();
        pack_dir(dir.path(), None)
    }

    /// What the logic asks with `ctx.set_attrs` and `ctx.set_thumbnail` is written once the operation commits, for an item of
    /// the plugin the caller may change.
    #[tokio::test]
    async fn the_logic_refreshes_the_attributes_and_the_picture_of_an_item() {
        use crate::catalog::{catalog, CatalogQuery};
        const ID: &str = "com.example.sheets";
        let t = start().await;
        t.install_package(&package()).await.unwrap();
        let g = t.tenant("alfa").await;
        let (anna, bruno) = (t.member(&g, "anna").await, t.member(&g, "bruno").await);
        let (anna, bruno) = (t.home(&anna).await, t.home(&bruno).await);
        let row = crate::crud::create(
            &t,
            &anna,
            ID,
            "sheets",
            json!({ "title": "one" }).as_object().unwrap(),
            None,
        )
        .await
        .unwrap();
        let id: uuid::Uuid = row["id"].as_str().unwrap().parse().unwrap();
        let q = |attr: &str| CatalogQuery {
            plugin: vec![ID.into()],
            attr: vec![attr.into()],
            ..Default::default()
        };

        let mut host = new_host_for_test(&t, &anna).await;
        // the checks of the values are the ones of a save
        assert!(host
            .set_attrs(&json!({ "resource": "sheets", "id": id, "attrs": { "year": "x" } }))
            .is_err());
        assert!(host
            .set_attrs(&json!({ "resource": "sheets", "id": id, "attrs": { "title": "x" } }))
            .is_err());
        assert!(host.set_thumbnail(&json!({ "id": id, "data": "http://x" })).is_err());
        host.set_attrs(
            &json!({ "resource": "sheets", "id": id, "attrs": { "themes": "Roads, water", "year": 2020 } }),
        )
        .map_err(|Coded(_, m)| m)
        .unwrap();
        host.set_thumbnail(&json!({ "id": id, "data": "data:image/png;base64,AAAA" }))
            .map_err(|Coded(_, m)| m)
            .unwrap();
        // nothing yet: it happens when the operation commits
        assert_eq!(catalog(&t, &anna, &q("themes=water")).await.unwrap().total, 0);
        host.deferred.flush(&t, &anna, ID).await;
        let c = catalog(&t, &anna, &q("themes=water")).await.unwrap();
        assert_eq!((c.total, c.items[0].thumb), (1, true));

        // a save of the item leaves alone what the plugin wrote
        crate::crud::update(
            &t,
            &anna,
            ID,
            "sheets",
            id,
            json!({ "title": "one, saved" }).as_object().unwrap(),
        )
        .await
        .unwrap();
        assert_eq!(catalog(&t, &anna, &q("themes=water")).await.unwrap().total, 1);

        // a person who may not change the item writes nothing; a null removes a value
        let mut other = new_host_for_test(&t, &bruno).await;
        other
            .set_attrs(&json!({ "resource": "sheets", "id": id, "attrs": { "themes": ["x"] } }))
            .map_err(|Coded(_, m)| m)
            .unwrap();
        other.deferred.flush(&t, &bruno, ID).await;
        assert_eq!(catalog(&t, &anna, &q("themes=x")).await.unwrap().total, 0);
        let mut host = new_host_for_test(&t, &anna).await;
        host.set_attrs(&json!({ "resource": "sheets", "id": id, "attrs": { "themes": null } }))
            .map_err(|Coded(_, m)| m)
            .unwrap();
        host.set_thumbnail(&json!({ "id": id, "data": null })).map_err(|Coded(_, m)| m).unwrap();
        host.deferred.flush(&t, &anna, ID).await;
        let c = catalog(&t, &anna, &q("themes=water")).await.unwrap();
        assert_eq!(c.total, 0);
        let c = catalog(&t, &anna, &CatalogQuery { plugin: vec![ID.into()], ..Default::default() })
            .await
            .unwrap();
        assert!(!c.items[0].thumb);
    }

    async fn new_host_for_test(t: &crate::testing::TestKernel, c: &crate::Caller) -> KernelHost {
        let p = t.plugins.get(ID_FOR_TEST).unwrap();
        let tx = t.db.begin_plugin_read(&p.id, &c.ctx()).await.unwrap();
        new_host(&p, tx, Some(c.clone()), c.tenant.tenant_id, false, 0, t)
    }

    const ID_FOR_TEST: &str = "com.example.sheets";
}
