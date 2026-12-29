//! Generic CRUD on the `[[resources]]` of the manifests.
//!
//! Every row is a kernel resource (owner, permissions, links). Every
//! operation runs with the role of the plugin: RLS decides what is visible.

use std::sync::Arc;

use mosaikit_db::{qi, Ctx, Tx};
use mosaikit_mskp::{FieldKind, ResourceDecl};
use serde::Serialize;
use serde_json::{json, Map, Value};
use uuid::Uuid;

use crate::host::{self, ctx_json, FUEL_COMMAND, FUEL_HOOK};
use crate::plugins::LoadedPlugin;
use crate::{events, Caller, Error, Kernel, Result};

const MAX_TEXT: usize = 10 << 20;
const MAX_ROWS: i64 = 5000;
/// Largest page of a paged list.
pub const MAX_PAGE: i64 = 500;

pub type Values = Map<String, Value>;

#[derive(Debug, Clone, Serialize)]
pub struct ListResult {
    pub resource: String,
    pub fields: Vec<mosaikit_mskp::FieldDecl>,
    pub rows: Vec<Value>,
    /// paged lists: the cursor of the next page (none on the last one)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    /// paged lists: how many rows the filter matches in all
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
}

/// A page of a list: the latest changed first; `cursor` is the `next` of the previous page.
#[derive(Debug, Clone, Default)]
pub struct Paging {
    pub limit: i64,
    pub cursor: Option<String>,
    /// a declared field (not hidden) or `created_at`, `updated_at`, `owner_name`: sorts the WHOLE list by it
    pub sort: Option<String>,
    /// `asc` (default) or `desc`
    pub dir: Option<String>,
}

/// A sort of the list by a column: its SQL expression (built from the manifest, never from the request) and
/// the direction.
struct Order {
    expr: String,
    dir: &'static str,
}

/// The sort asked for, checked against the fields the manifest declares: a hidden (computed) field cannot be sorted.
fn order_of(d: &ResourceDecl, pg: &Paging) -> Result<Option<Order>> {
    let Some(field) = pg.sort.as_deref().filter(|f| !f.is_empty()) else { return Ok(None) };
    let unknown = || Error::bad(format!("cannot sort by {field}")).with_code("sort_unknown");
    let expr = match d.fields.iter().find(|f| f.key == field) {
        Some(f) if f.hidden || matches!(f.kind, FieldKind::Tags | FieldKind::Bbox) => return Err(unknown()),
        Some(f) if matches!(f.kind, FieldKind::Text | FieldKind::Choice) => {
            format!("lower(t.{})", qi(&f.key))
        }
        Some(f) => format!("t.{}", qi(&f.key)),
        None => match field {
            "created_at" => "v.created_at".to_string(),
            "updated_at" => "v.updated_at".to_string(),
            "owner_name" => "lower(v.owner_name)".to_string(),
            _ => return Err(unknown()),
        },
    };
    let dir = match pg.dir.as_deref().unwrap_or("asc") {
        "asc" | "" => "asc",
        "desc" => "desc",
        _ => return Err(unknown()),
    };
    Ok(Some(Order { expr, dir }))
}

/// The cursor of the row after which the next page starts: `<updated_at>|<id>` (keyset on the order of
/// the list, not an offset: a page costs the same however deep it is).
fn cursor_of(row: &Value) -> Option<String> {
    let at = row.get("updated_at")?.as_str()?;
    let id = row.get("id")?.as_str()?;
    Some(format!("{at}|{id}"))
}

fn parse_cursor(c: &str) -> Result<(String, Uuid)> {
    let (at, id) = c.rsplit_once('|').ok_or_else(|| Error::bad("invalid cursor"))?;
    let id = Uuid::parse_str(id).map_err(|_| Error::bad("invalid cursor"))?;
    if at.is_empty() || at.len() > 64 {
        return Err(Error::bad("invalid cursor"));
    }
    Ok((at.to_string(), id))
}

fn decl<'a>(p: &'a LoadedPlugin, resource: &str) -> Result<&'a ResourceDecl> {
    p.manifest.resource(resource).ok_or_else(|| Error::not_found(format!("unknown resource: {resource}")))
}

/// SELECT of the visible rows with metadata, as JSON.
fn select_sql(k: &Kernel, p: &LoadedPlugin, d: &ResourceDecl, cond: &str) -> String {
    select_sql_limit(k, p, d, cond, MAX_ROWS, false, None, 0)
}

/// `with_total` (SQLite only): the second column is how many rows match, counted in the same pass.
#[allow(clippy::too_many_arguments)]
fn select_sql_limit(
    k: &Kernel,
    p: &LoadedPlugin,
    d: &ResourceDecl,
    cond: &str,
    limit: i64,
    with_total: bool,
    order: Option<&Order>,
    offset: i64,
) -> String {
    if k.db.is_sqlite() {
        return select_sql_lite(p, d, cond, limit, with_total, order, offset);
    }
    // sorted: the key of the sort travels in the subquery and is removed from the rows
    let (agg, inner, extra) = match order {
        Some(o) => (
            format!(
                "(jsonb_agg(to_jsonb(x) - 'sort_key' order by x.sort_key {dir} nulls last, x.id))::json",
                dir = o.dir
            ),
            format!("{} {} nulls last, t.resource_id", o.expr, o.dir),
            format!(", {} as sort_key", o.expr),
        ),
        None => (
            "json_agg(x order by x.updated_at desc, x.id desc)".to_string(),
            "v.updated_at desc, t.resource_id desc".to_string(),
            String::new(),
        ),
    };
    let obj: Vec<String> = d
        .fields
        .iter()
        .map(|f| match f.kind {
            // a list kept as JSON text goes out as a list
            FieldKind::Tags | FieldKind::Bbox => format!("'{0}', t.{1}::json", f.key, qi(&f.key)),
            _ => format!("'{0}', t.{1}", f.key, qi(&f.key)),
        })
        .collect();
    format!(
        "select coalesce({agg}, '[]'::json) from (
           select t.resource_id as id, v.parent_id, v.owner_id, v.owner_name, v.shared, v.created_at, v.updated_at,
                  case v.my_level when 3 then 'manage' when 2 then 'write' else 'read' end as my_level,
                  json_build_object({obj}) as values{extra}
           from {schema}.{table} t join core.visible_resources v on v.id = t.resource_id
           where true {cond}
           order by {inner}
           limit {limit} offset {offset}) x",
        obj = obj.join(", "),
        schema = qi(&p.schema()),
        table = qi(&d.name),
    )
}

/// Like `select_sql` for SQLite: JSON objects built row by row (`json_agg(x)`
/// does not exist) and booleans converted (SQLite stores them as 0/1).
fn select_sql_lite(
    p: &LoadedPlugin,
    d: &ResourceDecl,
    cond: &str,
    limit: i64,
    with_total: bool,
    order: Option<&Order>,
    offset: i64,
) -> String {
    let (outer, inner, extra) = match order {
        Some(o) => (
            format!("x.sort_key {dir} nulls last, x.id", dir = o.dir),
            format!("{} {} nulls last, t.resource_id", o.expr, o.dir),
            format!(", {} as sort_key", o.expr),
        ),
        None => (
            "x.updated_at desc, x.id desc".to_string(),
            "v.updated_at desc, t.resource_id desc".to_string(),
            String::new(),
        ),
    };
    let obj: Vec<String> = d
        .fields
        .iter()
        .map(|f| match f.kind {
            FieldKind::Bool => format!(
                "'{0}', case when t.{1} is null then null when t.{1} then json('true') else json('false') end",
                f.key,
                qi(&f.key)
            ),
            FieldKind::Tags | FieldKind::Bbox => format!("'{0}', json(t.{1})", f.key, qi(&f.key)),
            _ => format!("'{0}', t.{1}", f.key, qi(&f.key)),
        })
        .collect();
    format!(
        "select coalesce(json_group_array(json(x.obj) order by {outer}), '[]'){total_col} from (
           select json_object('id', t.resource_id, 'parent_id', v.parent_id, 'owner_id', v.owner_id,
                  'owner_name', v.owner_name, 'shared', json(case when v.shared then 'true' else 'false' end),
                  'created_at', v.created_at, 'updated_at', v.updated_at,
                  'my_level', case v.my_level when 3 then 'manage' when 2 then 'write' else 'read' end,
                  'values', json_object({obj})) as obj, v.updated_at, t.resource_id as id{total_win}{extra}
           from {schema}.{table} t join core.visible_resources v on v.id = t.resource_id
           where true {cond}
           order by {inner}
           limit {limit} offset {offset}) x",
        obj = obj.join(", "),
        schema = qi(&p.schema()),
        table = qi(&d.name),
        total_col = if with_total { ", max(x.total)" } else { "" },
        total_win = if with_total { ", count(*) over () as total" } else { "" },
    )
}

/// Puts `visibility` (`private`, `shared`, `organization`, `public`: the platform's own state, see `visibility`) on
/// the rows, next to `shared` and `my_level`. A public link shows nothing about how the item is shared.
async fn add_visibility(k: &Kernel, ctx: &Ctx, rows: &mut [Value]) -> Result<()> {
    let Some(tenant) = ctx.tenant.filter(|_| ctx.link.is_none()) else { return Ok(()) };
    let ids: Vec<Uuid> = rows
        .iter()
        .filter_map(|r| r.get("id").and_then(Value::as_str))
        .filter_map(|s| s.parse().ok())
        .collect();
    if ids.is_empty() {
        return Ok(());
    }
    let vis = crate::visibility::of(k, tenant, &ids).await?;
    for r in rows.iter_mut() {
        let id = r.get("id").and_then(Value::as_str).and_then(|s| s.parse::<Uuid>().ok());
        if let (Some(id), Some(o)) = (id, r.as_object_mut()) {
            o.insert("visibility".into(), json!(vis.get(&id).copied().unwrap_or("private")));
        }
    }
    Ok(())
}

async fn fetch_rows(tx: &mut Tx, sql: &str, binds: &[Value]) -> Result<Vec<Value>> {
    let v: Value = host::bind_json(mosaikit_db::query(sql), binds).fetch_one(&mut **tx).await?.try_get(0)?;
    Ok(v.as_array().cloned().unwrap_or_default())
}

pub async fn list_ctx(
    k: &Kernel,
    ctx: &Ctx,
    p: &LoadedPlugin,
    resource: &str,
    filter: Option<&str>,
    parent: Option<Uuid>,
) -> Result<ListResult> {
    list_ctx_paged(k, ctx, p, resource, filter, parent, None).await
}

/// A list, whole (up to 5,000 rows) or one page at a time (`paging`): the latest changed first.
pub async fn list_ctx_paged(
    k: &Kernel,
    ctx: &Ctx,
    p: &LoadedPlugin,
    resource: &str,
    filter: Option<&str>,
    parent: Option<Uuid>,
    paging: Option<&Paging>,
) -> Result<ListResult> {
    let d = decl(p, resource)?;
    let mut cond = String::new();
    let mut binds = Vec::new();
    if let Some(f) = filter.map(str::trim).filter(|f| !f.is_empty()) {
        let cols: Vec<String> = d.fields.iter().map(|f| format!("t.{}::text", qi(&f.key))).collect();
        binds.push(json!(format!("%{}%", crate::util::like_escape(f))));
        cond.push_str(&format!(" and concat_ws(' ', {}) ilike $1 escape '\\'", cols.join(", ")));
    }
    if let Some(par) = parent {
        binds.push(json!(par.to_string()));
        cond.push_str(&format!(" and v.parent_id = ${}::uuid", binds.len()));
    }
    // reading only: on SQLite it does not wait for the writers
    let mut tx = k.db.begin_plugin_read(&p.id, ctx).await?;
    let Some(pg) = paging else {
        let mut rows = fetch_rows(&mut tx, &select_sql(k, p, d, &cond), &binds).await?;
        tx.commit().await?;
        add_visibility(k, ctx, &mut rows).await?;
        return Ok(ListResult {
            resource: d.name.clone(),
            fields: d.fields.clone(),
            rows,
            next: None,
            total: None,
        });
    };
    let limit = pg.limit.clamp(1, MAX_PAGE);
    let order = order_of(d, pg)?;
    let cursor = pg.cursor.as_deref().filter(|c| !c.is_empty());
    // a sorted list pages by offset (`~<n>`): the sort key is neither unique nor always set
    let offset = match (&order, cursor) {
        (Some(_), Some(c)) => c
            .strip_prefix('~')
            .and_then(|n| n.parse::<i64>().ok())
            .filter(|n| *n >= 0)
            .ok_or_else(|| Error::bad("invalid cursor"))?,
        _ => 0,
    };
    // the total of the filter comes with the first page only (the following ones would count the same
    // set again: the shell keeps the first total). SQLite counts in the same pass as the page: the
    // visibility is most of the cost and a second pass doubled it.
    let single = k.db.is_sqlite() && cursor.is_none();
    let mut total: Option<i64> = None;
    if cursor.is_none() && !single {
        let sql = format!(
            "select count(*) from {schema}.{table} t join core.visible_resources v on v.id = t.resource_id where true {cond}",
            schema = qi(&p.schema()),
            table = qi(&d.name),
        );
        total = Some(host::bind_json(mosaikit_db::query(sql), &binds).fetch_one(&mut *tx).await?.try_get(0)?);
    }
    if let Some(c) = cursor.filter(|_| order.is_none()) {
        let (at, id) = parse_cursor(c)?;
        binds.push(json!(at));
        binds.push(json!(id.to_string()));
        cond.push_str(&format!(
            " and (v.updated_at, t.resource_id) < (${}::timestamptz, ${}::uuid)",
            binds.len() - 1,
            binds.len()
        ));
    }
    let sql = select_sql_limit(k, p, d, &cond, limit + 1, single, order.as_ref(), offset);
    let mut rows = if single {
        let r = host::bind_json(mosaikit_db::query(sql), &binds).fetch_one(&mut *tx).await?;
        let v: Value = r.try_get(0)?;
        total = Some(r.try_get::<Option<i64>, _>(1)?.unwrap_or(0));
        v.as_array().cloned().unwrap_or_default()
    } else {
        fetch_rows(&mut tx, &sql, &binds).await?
    };
    tx.commit().await?;
    add_visibility(k, ctx, &mut rows).await?;
    let next = if rows.len() as i64 > limit {
        rows.truncate(limit as usize);
        if order.is_some() {
            Some(format!("~{}", offset + limit))
        } else {
            rows.last().and_then(cursor_of)
        }
    } else {
        None
    };
    Ok(ListResult { resource: d.name.clone(), fields: d.fields.clone(), rows, next, total })
}

async fn get_in(
    k: &Kernel,
    tx: &mut Tx,
    p: &LoadedPlugin,
    d: &ResourceDecl,
    id: Uuid,
) -> Result<Option<Value>> {
    let rows =
        fetch_rows(tx, &select_sql(k, p, d, " and t.resource_id = $1::uuid"), &[json!(id.to_string())])
            .await?;
    Ok(rows.into_iter().next())
}

pub async fn get_ctx(k: &Kernel, ctx: &Ctx, p: &LoadedPlugin, resource: &str, id: Uuid) -> Result<Value> {
    let d = decl(p, resource)?;
    let mut tx = k.db.begin_plugin_read(&p.id, ctx).await?;
    let row = get_in(k, &mut tx, p, d, id).await?;
    tx.commit().await?;
    let mut row = row;
    if let Some(r) = row.as_mut() {
        add_visibility(k, ctx, std::slice::from_mut(r)).await?;
    }
    row.ok_or_else(|| Error::not_found("record not found"))
}

pub async fn list(
    k: &Kernel,
    c: &Caller,
    plugin: &str,
    resource: &str,
    filter: Option<&str>,
    parent: Option<Uuid>,
) -> Result<ListResult> {
    list_paged(k, c, plugin, resource, filter, parent, None).await
}

/// `list`, one page at a time when `paging` is given.
pub async fn list_paged(
    k: &Kernel,
    c: &Caller,
    plugin: &str,
    resource: &str,
    filter: Option<&str>,
    parent: Option<Uuid>,
    paging: Option<&Paging>,
) -> Result<ListResult> {
    let (p, _) = crate::access::require(k, c, plugin, crate::access::USE).await?;
    list_ctx_paged(k, &c.ctx(), &p, resource, filter, parent, paging).await
}

pub async fn get(k: &Kernel, c: &Caller, plugin: &str, resource: &str, id: Uuid) -> Result<Value> {
    let (p, _) = crate::access::require(k, c, plugin, crate::access::USE).await?;
    get_ctx(k, &c.ctx(), &p, resource, id).await
}

/// Converts and validates the values according to the manifest. `base` gives the values
/// of the fields not present in `input` (partial updates, output of the hooks).
pub fn coerce(d: &ResourceDecl, input: &Values, base: Option<&Values>) -> Result<Values> {
    coerce_fields(&d.fields, input, base)
}

/// `coerce` over a list of fields (the metadata sheet has its own).
pub(crate) fn coerce_fields(
    fields: &[mosaikit_mskp::FieldDecl],
    input: &Values,
    base: Option<&Values>,
) -> Result<Values> {
    for k in input.keys() {
        if !fields.iter().any(|f| &f.key == k) {
            return Err(Error::bad(format!("unknown field: {k}")));
        }
    }
    let mut out = Map::new();
    for f in fields {
        let raw =
            input.get(&f.key).or_else(|| base.and_then(|b| b.get(&f.key))).cloned().unwrap_or(Value::Null);
        let label = if f.label.is_empty() { &f.key } else { &f.label };
        let bad = |what: &str| Error::bad(format!("field '{label}': {what}"));
        let v = match (f.kind, raw) {
            (_, Value::Null) => Value::Null,
            (FieldKind::Text, Value::String(s)) => {
                if s.len() > MAX_TEXT {
                    return Err(bad("text too long"));
                }
                if s.is_empty() {
                    Value::Null
                } else {
                    Value::String(s)
                }
            }
            (FieldKind::Text, other @ (Value::Number(_) | Value::Bool(_))) => {
                Value::String(other.to_string())
            }
            (FieldKind::Number, Value::Number(n)) => Value::Number(n),
            (FieldKind::Number, Value::String(s)) if s.trim().is_empty() => Value::Null,
            (FieldKind::Number, Value::String(s)) => match s.trim().replace(',', ".").parse::<f64>() {
                Ok(x) if x.is_finite() => json!(x),
                _ => return Err(bad("invalid number")),
            },
            (FieldKind::Bool, Value::Bool(b)) => Value::Bool(b),
            (FieldKind::Bool, Value::String(s)) => match s.trim().to_lowercase().as_str() {
                "true" | "1" | "yes" | "si" | "sì" | "on" | "✓" => Value::Bool(true),
                "false" | "0" | "no" | "off" | "" => Value::Bool(false),
                _ => return Err(bad("invalid boolean value")),
            },
            (FieldKind::Bool, Value::Number(n)) => Value::Bool(n.as_f64() != Some(0.0)),
            (FieldKind::Date, Value::String(s)) if s.trim().is_empty() => Value::Null,
            (FieldKind::Date, Value::String(s)) => {
                let s = s.trim();
                let d = s.get(..10).unwrap_or(s);
                chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d")
                    .map_err(|_| bad("invalid date (YYYY-MM-DD)"))?;
                Value::String(d.to_string())
            }
            (FieldKind::Choice, Value::String(s)) if s.is_empty() => Value::Null,
            (FieldKind::Choice, Value::String(s)) => {
                if !f.options.contains(&s) {
                    return Err(bad(&format!("value '{s}' is not among the options")));
                }
                Value::String(s)
            }
            (FieldKind::Tags, Value::String(s)) if s.trim().is_empty() => Value::Null,
            (FieldKind::Tags, Value::String(s)) => {
                // a text is a list written with commas
                tags_of(&s.split(',').map(|x| Value::String(x.to_string())).collect::<Vec<_>>())
                    .map_err(bad)?
            }
            (FieldKind::Tags, Value::Array(a)) => tags_of(&a).map_err(bad)?,
            (FieldKind::Bbox, Value::Array(a)) => bbox_of(&a).map_err(bad)?,
            _ => return Err(bad("invalid type")),
        };
        out.insert(f.key.clone(), v);
    }
    Ok(out)
}

/// Most words a `tags` field holds, and the longest one.
const MAX_TAGS: usize = 64;
const MAX_TAG: usize = 100;

/// The words of a `tags` field: trimmed, without empty ones and repeats (the first spelling stays). An empty list is no value.
fn tags_of(a: &[Value]) -> std::result::Result<Value, &'static str> {
    let mut out: Vec<String> = Vec::new();
    for v in a {
        let Value::String(s) = v else { return Err("tags are words") };
        let s = s.trim();
        if s.is_empty() {
            continue;
        }
        if s.chars().count() > MAX_TAG {
            return Err("a tag is too long");
        }
        if !out.iter().any(|x| x.to_lowercase() == s.to_lowercase()) {
            out.push(s.to_string());
        }
    }
    if out.len() > MAX_TAGS {
        return Err("too many tags");
    }
    Ok(if out.is_empty() { Value::Null } else { json!(out) })
}

/// The box of a `bbox` field: `[west, south, east, north]` in degrees (south and north between -90 and 90, west not after east,
/// south not after north). Not meant to cross the antimeridian: such a box is given as two.
fn bbox_of(a: &[Value]) -> std::result::Result<Value, &'static str> {
    let n: Vec<f64> = a.iter().filter_map(Value::as_f64).filter(|x| x.is_finite()).collect();
    if a.is_empty() {
        return Ok(Value::Null);
    }
    if n.len() != 4 || a.len() != 4 {
        return Err("a box is four numbers: west, south, east, north");
    }
    if n[0] > n[2] || n[1] > n[3] || n[1] < -90.0 || n[3] > 90.0 {
        return Err("invalid box (west <= east, -90 <= south <= north <= 90)");
    }
    Ok(json!(n))
}

fn check_required(d: &ResourceDecl, v: &Values) -> Result<()> {
    for f in d.fields.iter().filter(|f| f.required) {
        let empty = match v.get(&f.key) {
            None | Some(Value::Null) => true,
            Some(Value::String(s)) => s.trim().is_empty(),
            _ => false,
        };
        if empty {
            let label = if f.label.is_empty() { &f.key } else { &f.label };
            return Err(Error::bad(format!("required field: {label}")));
        }
    }
    Ok(())
}

/// A relation (`references`) holds the id of an item the person can read: a made-up or foreign id is refused. A value that
/// did not change is not checked again (the item it points at may be in the trash, and comes back with its relations).
async fn check_refs(
    k: &Kernel,
    tx: &mut Tx,
    p: &LoadedPlugin,
    d: &ResourceDecl,
    values: &Values,
    previous: Option<&Values>,
) -> Result<()> {
    for f in &d.fields {
        let Some(to) = &f.references else { continue };
        let Some(Value::String(id)) = values.get(&f.key) else { continue };
        if previous.and_then(|b| b.get(&f.key)) == values.get(&f.key) {
            continue;
        }
        let label = if f.label.is_empty() { &f.key } else { &f.label };
        let found = match (Uuid::parse_str(id), decl(p, to)) {
            (Ok(uid), Ok(target)) => get_in(k, tx, p, target, uid).await?.is_some(),
            _ => false,
        };
        if !found {
            return Err(Error::bad(format!("field '{label}': there is no such item in {to}")));
        }
    }
    Ok(())
}

/// Typed parameter of a field (native numbers and booleans: SQLite does not convert text).
fn bind_value(kind: FieldKind, v: &Value) -> mosaikit_db::Param {
    use mosaikit_db::{Param, Ty};
    match (kind, v) {
        (FieldKind::Number, Value::Null) => Param::Null(Ty::F64),
        (FieldKind::Bool, Value::Null) => Param::Null(Ty::Bool),
        (_, Value::Null) => Param::Null(Ty::Text),
        (FieldKind::Number, Value::Number(n)) => Param::F64(n.as_f64().unwrap_or_default()),
        (FieldKind::Bool, Value::Bool(b)) => Param::Bool(*b),
        (_, Value::String(s)) => Param::Text(s.clone()),
        (_, other) => Param::Text(other.to_string()),
    }
}

/// The due date of an item (`due_field` of the resource), none once it is done (`done_field`): kept in
/// core.resources for the Home of the people (what is due soon).
fn due_of(d: &ResourceDecl, v: &Values) -> Option<chrono::DateTime<chrono::Utc>> {
    let due = d.due_field.as_deref()?;
    if d.done_field.as_deref().and_then(|k| v.get(k)).and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let s = v.get(due)?.as_str()?;
    let day = chrono::NaiveDate::parse_from_str(s.get(..10)?, "%Y-%m-%d").ok()?;
    Some(day.and_hms_opt(0, 0, 0)?.and_utc())
}

/// The text a filter value is kept as in `core.resource_attrs` (`None`: no value).
pub(crate) fn attr_text(v: &Value) -> Option<String> {
    match v {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Bool(b) => Some(b.to_string()),
        Value::Number(n) => Some(n.to_string()),
        Value::Array(a) if !a.is_empty() => Some(v.to_string()),
        _ => None,
    }
}

/// Writes filter values of an item (a field with no value is removed), the other fields stay.
pub(crate) async fn store_attrs(k: &Kernel, id: Uuid, list: &[(String, Option<String>)]) {
    let r = async {
        for (key, text) in list {
            mosaikit_db::query("delete from core.resource_attrs where resource_id = $1 and key = $2")
                .bind(id)
                .bind(key.as_str())
                .execute(&k.db)
                .await?;
            // a value the plugin removed stays its own (an empty one): a save does not bring the old one back
            mosaikit_db::query(
                "insert into core.resource_attrs (resource_id, key, value, external) values ($1, $2, $3, true)",
            )
            .bind(id)
            .bind(key.as_str())
            .bind(text.as_deref().unwrap_or(""))
            .execute(&k.db)
            .await?;
        }
        Ok::<_, mosaikit_db::DbError>(())
    }
    .await;
    if let Err(e) = r {
        tracing::warn!("filter values of {id}: {e}");
    }
}

/// Is this a small `data:` image the Home can show on a card?
pub(crate) fn valid_thumb(data: &str) -> bool {
    data.len() <= THUMB_MAX
        && ["png", "jpeg", "webp", "gif"].iter().any(|t| data.starts_with(&format!("data:image/{t};base64,")))
}

/// Keeps or removes the picture of an item for the cards of the Home.
pub(crate) async fn store_thumb(k: &Kernel, id: Uuid, data: Option<&str>) {
    let r = match data {
        Some(data) => {
            mosaikit_db::query(
                "insert into core.resource_thumbs (resource_id, data) values ($1, $2)
                 on conflict (resource_id) do update set data = excluded.data",
            )
            .bind(id)
            .bind(data)
            .execute(&k.db)
            .await
        }
        None => {
            mosaikit_db::query("delete from core.resource_thumbs where resource_id = $1")
                .bind(id)
                .execute(&k.db)
                .await
        }
    };
    if let Err(e) = r {
        tracing::warn!("thumbnail of {id}: {e}");
    }
}

/// The fields of a resource declared with `filter = true` are kept for the filters of the Home (`core.resource_attrs`):
/// one row per field with a value, the text of the value (`true`/`false` for a yes/no).
async fn set_attrs(k: &Kernel, d: &ResourceDecl, id: Uuid, v: &Values) {
    // the description is kept too: the card of the Home shows it
    let fields: Vec<&mosaikit_mskp::FieldDecl> =
        d.fields.iter().filter(|f| f.filter || f.key == "description").collect();
    if fields.is_empty() {
        return;
    }
    let r = async {
        // the values a plugin wrote itself (`ctx.set_attrs`) are not rewritten from the item
        mosaikit_db::query("delete from core.resource_attrs where resource_id = $1 and not external")
            .sqlite("delete from core_resource_attrs where resource_id = ?1 and external = 0")
            .bind(id)
            .execute(&k.db)
            .await?;
        let external: std::collections::BTreeSet<String> =
            mosaikit_db::query("select key from core.resource_attrs where resource_id = $1 and external")
                .sqlite("select key from core_resource_attrs where resource_id = ?1 and external = 1")
                .bind(id)
                .fetch_all(&k.db)
                .await?
                .iter()
                .map(|r| r.get::<String, _>(0))
                .collect();
        for f in fields.into_iter().filter(|f| !external.contains(&f.key)) {
            let text = match v.get(&f.key) {
                Some(Value::String(s)) if !s.is_empty() => s.clone(),
                Some(Value::Bool(b)) => b.to_string(),
                Some(Value::Number(n)) => n.to_string(),
                Some(v @ Value::Array(a)) if !a.is_empty() => v.to_string(),
                _ => continue,
            };
            mosaikit_db::query(
                "insert into core.resource_attrs (resource_id, key, value) values ($1, $2, $3)",
            )
            .bind(id)
            .bind(f.key.as_str())
            .bind(text)
            .execute(&k.db)
            .await?;
        }
        Ok::<_, mosaikit_db::DbError>(())
    }
    .await;
    if let Err(e) = r {
        tracing::warn!("filter values of {id}: {e}");
    }
}

/// Longest thumbnail kept, in characters of its `data:` address.
const THUMB_MAX: usize = 400_000;

/// The `thumbnail` field of a resource (a small `data:` png, jpeg, webp or gif image) is kept for the cards of the Home;
/// without a valid one the item has none.
async fn set_thumb(k: &Kernel, d: &ResourceDecl, id: Uuid, v: &Values) {
    if !d.fields.iter().any(|f| f.key == "thumbnail") {
        return;
    }
    let data = v.get("thumbnail").and_then(Value::as_str).unwrap_or_default();
    let ok = data.len() <= THUMB_MAX
        && ["png", "jpeg", "webp", "gif"]
            .iter()
            .any(|t| data.starts_with(&format!("data:image/{t};base64,")));
    let r = if ok {
        mosaikit_db::query(
            "insert into core.resource_thumbs (resource_id, data) values ($1, $2)
             on conflict (resource_id) do update set data = excluded.data",
        )
        .bind(id)
        .bind(data)
        .execute(&k.db)
        .await
    } else {
        mosaikit_db::query("delete from core.resource_thumbs where resource_id = $1")
            .bind(id)
            .execute(&k.db)
            .await
    };
    if let Err(e) = r {
        tracing::warn!("thumbnail of {id}: {e}");
    }
}

/// The items made before the pictures of the Home were kept (or written around the kernel) have the picture in their
/// `thumbnail` field but not in `core.resource_thumbs`: copies them, a batch at a time. Returns how many were written.
pub async fn backfill_thumbs(k: &Kernel) -> Result<u64> {
    if k.db.is_sqlite() {
        return Ok(0);
    }
    let mut n = 0;
    for p in k.plugins.list().into_iter().filter(|p| p.is_active()) {
        for d in p.manifest.resources.iter().filter(|d| d.fields.iter().any(|f| f.key == "thumbnail")) {
            let sql = format!(
                "select t.resource_id, t.thumbnail from {}.{} t
                 where t.thumbnail like 'data:image/%' and not exists (select 1 from core.resource_thumbs th where th.resource_id = t.resource_id)
                 limit 50",
                qi(&p.schema()),
                qi(&d.name)
            );
            let rows = match mosaikit_db::query(&sql).fetch_all(&k.db).await {
                Ok(r) => r,
                Err(e) => {
                    tracing::warn!("pictures of {}: {e}", p.id);
                    continue;
                }
            };
            for r in &rows {
                let (id, data): (Uuid, Option<String>) = (r.get(0), r.get(1));
                let data = data.unwrap_or_default();
                if valid_thumb(&data) {
                    store_thumb(k, id, Some(&data)).await;
                    n += 1;
                } else {
                    // never valid: keep an empty marker out of the way by not retrying it every time is not needed, it is rare
                }
            }
        }
    }
    Ok(n)
}

/// The items made before the card of the Home showed the description have it in their `description` field but not
/// among the values kept for the Home (`core.resource_attrs`): copies it, a batch at a time. Returns how many were written.
pub async fn backfill_descriptions(k: &Kernel) -> Result<u64> {
    if k.db.is_sqlite() {
        return Ok(0);
    }
    let mut n = 0;
    for p in k.plugins.list().into_iter().filter(|p| p.is_active()) {
        for d in p.manifest.resources.iter().filter(|d| d.fields.iter().any(|f| f.key == "description")) {
            let sql = format!(
                "select t.resource_id, t.description from {}.{} t
                 where coalesce(t.description, '') <> ''
                   and not exists (select 1 from core.resource_attrs a where a.resource_id = t.resource_id and a.key = 'description')
                 limit 200",
                qi(&p.schema()),
                qi(&d.name)
            );
            let rows = match mosaikit_db::query(&sql).fetch_all(&k.db).await {
                Ok(r) => r,
                Err(e) => {
                    tracing::warn!("descriptions of {}: {e}", p.id);
                    continue;
                }
            };
            for r in &rows {
                let (id, text): (Uuid, Option<String>) = (r.get(0), r.get(1));
                let text = text.unwrap_or_default();
                if let Err(e) = mosaikit_db::query(
                    "insert into core.resource_attrs (resource_id, key, value) values ($1, 'description', $2)
                     on conflict do nothing",
                )
                .bind(id)
                .bind(text)
                .execute(&k.db)
                .await
                {
                    tracing::warn!("description of {}: {e}", id);
                } else {
                    n += 1;
                }
            }
        }
    }
    Ok(n)
}

async fn set_due(k: &Kernel, d: &ResourceDecl, id: Uuid, v: &Values) {
    if d.due_field.is_none() {
        return;
    }
    if let Err(e) = mosaikit_db::query("update core.resources set due_at = $2 where id = $1")
        .bind(id)
        .bind(due_of(d, v))
        .execute(&k.db)
        .await
    {
        tracing::warn!("due date of {id}: {e}");
    }
}

fn title_of(d: &ResourceDecl, v: &Values) -> String {
    let t = d.title_key().and_then(|k| v.get(k)).map(|v| match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        o => o.to_string(),
    });
    t.unwrap_or_default().chars().take(500).collect()
}

/// Runs a hook, if the plugin declares it; returns the values (possibly changed).
#[allow(clippy::too_many_arguments)]
async fn run_hook(
    k: &Kernel,
    c: &Caller,
    p: &Arc<LoadedPlugin>,
    d: &ResourceDecl,
    tx: Tx,
    hook: &str,
    id: Option<Uuid>,
    values: Values,
    previous: Option<&Values>,
    notes: &mut crate::host::Deferred,
) -> Result<(Values, Tx)> {
    if p.module.is_none() || !p.manifest.permissions.hooks.contains(&d.name) {
        return Ok((values, tx));
    }
    let msg = json!({
        "abi": 1, "kind": "hook", "hook": hook, "resource": d.name,
        "id": id.map(|i| i.to_string()), "values": values, "previous": previous,
        "ctx": ctx_json(c, &p.id),
    });
    let (out, tx) = host::run(k, c, p, tx, msg, FUEL_HOOK, 0, notes).await?;
    match out.get("values").and_then(Value::as_object) {
        Some(newv) => Ok((coerce(d, newv, Some(&values))?, tx)),
        None => Ok((values, tx)),
    }
}

async fn level(tx: &mut Tx, id: Uuid) -> Result<i32> {
    Ok(mosaikit_db::query_scalar("select core.level_of($1)").bind(id).fetch_one(&mut **tx).await?)
}

pub async fn create(
    k: &Kernel,
    c: &Caller,
    plugin: &str,
    resource: &str,
    input: &Values,
    parent: Option<Uuid>,
) -> Result<Value> {
    let (p, _) = crate::access::require(k, c, plugin, crate::access::CREATE).await?;
    let d = decl(&p, resource)?;
    let values = coerce(d, input, None)?;
    let tx = k.db.begin_plugin(&p.id, &c.ctx()).await?;
    let mut notes = crate::host::Deferred::default();
    let (values, mut tx) = run_hook(k, c, &p, d, tx, "before_create", None, values, None, &mut notes).await?;
    check_required(d, &values)?;
    check_refs(k, &mut tx, &p, d, &values, None).await?;
    crate::quotas::check(k, c.tenant.tenant_id, crate::quotas::Add::items(1)).await?;
    let id = tx.create_resource(&d.name, &title_of(d, &values), parent, &json!({})).await?;
    let cols: Vec<String> = d.fields.iter().map(|f| qi(&f.key)).collect();
    let ph: Vec<String> =
        d.fields.iter().enumerate().map(|(i, f)| format!("${}::{}", i + 2, f.kind.sql_type())).collect();
    let sql = format!(
        "insert into {}.{} (resource_id, {}) values ($1::uuid, {})",
        qi(&p.schema()),
        qi(&d.name),
        cols.join(", "),
        ph.join(", ")
    );
    let mut q = mosaikit_db::query(&sql).bind(id);
    for f in &d.fields {
        q = q.bind(bind_value(f.kind, &values[&f.key]));
    }
    q.execute(&mut *tx).await?;
    let row =
        get_in(k, &mut tx, &p, d, id).await?.ok_or_else(|| Error::internal("created record not visible"))?;
    tx.commit().await?;
    notes.flush(k, c, &p.id).await;
    crate::search::index(k, id, &crate::search::text_of(d, &values)).await;
    set_due(k, d, id, &values).await;
    set_thumb(k, d, id, &values).await;
    set_attrs(k, d, id, &values).await;
    crate::quotas::touched(k, c.tenant.tenant_id);
    events::record(
        k,
        Some(c.tenant.tenant_id),
        Some(c.user.user_id),
        Some(&p.id),
        Some(id),
        "resource.create",
        json!({ "kind": d.name }),
    )
    .await;
    Ok(row)
}

pub async fn update(
    k: &Kernel,
    c: &Caller,
    plugin: &str,
    resource: &str,
    id: Uuid,
    input: &Values,
) -> Result<Value> {
    let (p, _) = crate::access::require(k, c, plugin, crate::access::USE).await?;
    let d = decl(&p, resource)?;
    let mut tx = k.db.begin_plugin(&p.id, &c.ctx()).await?;
    let prev_row =
        get_in(k, &mut tx, &p, d, id).await?.ok_or_else(|| Error::not_found("record not found"))?;
    if level(&mut tx, id).await? < 2 {
        return Err(Error::forbidden("the write permission is required"));
    }
    let previous: Values = prev_row.get("values").and_then(Value::as_object).cloned().unwrap_or_default();
    let values = coerce(d, input, Some(&previous))?;
    let mut notes = crate::host::Deferred::default();
    let (values, mut tx) =
        run_hook(k, c, &p, d, tx, "before_update", Some(id), values, Some(&previous), &mut notes).await?;
    check_required(d, &values)?;
    check_refs(k, &mut tx, &p, d, &values, Some(&previous)).await?;
    let sets: Vec<String> = d
        .fields
        .iter()
        .enumerate()
        .map(|(i, f)| format!("{} = ${}::{}", qi(&f.key), i + 2, f.kind.sql_type()))
        .collect();
    let sql = format!(
        "update {}.{} set {} where resource_id = $1::uuid",
        qi(&p.schema()),
        qi(&d.name),
        sets.join(", ")
    );
    let mut q = mosaikit_db::query(&sql).bind(id);
    for f in &d.fields {
        q = q.bind(bind_value(f.kind, &values[&f.key]));
    }
    let n = q.execute(&mut *tx).await?.rows_affected();
    if n != 1 {
        return Err(Error::forbidden("update not allowed"));
    }
    tx.update_resource(id, Some(&title_of(d, &values)), None, None).await?;
    let row = get_in(k, &mut tx, &p, d, id).await?.ok_or_else(|| Error::internal("record not visible"))?;
    tx.commit().await?;
    notes.flush(k, c, &p.id).await;
    crate::search::index(k, id, &crate::search::text_of(d, &values)).await;
    set_due(k, d, id, &values).await;
    set_thumb(k, d, id, &values).await;
    set_attrs(k, d, id, &values).await;
    // a published item that changes asks the reviewers to confirm (the review is on for its type)
    crate::publication_review::changed(k, c, id, &p.id, &d.name).await;
    events::record(
        k,
        Some(c.tenant.tenant_id),
        Some(c.user.user_id),
        Some(&p.id),
        Some(id),
        "resource.update",
        json!({ "kind": d.name }),
    )
    .await;
    Ok(row)
}

pub async fn delete(k: &Kernel, c: &Caller, plugin: &str, resource: &str, id: Uuid) -> Result<()> {
    let (p, _) = crate::access::require(k, c, plugin, crate::access::DELETE).await?;
    let d = decl(&p, resource)?;
    let mut tx = k.db.begin_plugin(&p.id, &c.ctx()).await?;
    let prev_row =
        get_in(k, &mut tx, &p, d, id).await?.ok_or_else(|| Error::not_found("record not found"))?;
    if level(&mut tx, id).await? < 3 {
        return Err(Error::forbidden("the manage permission is required to delete"));
    }
    let previous: Values = prev_row.get("values").and_then(Value::as_object).cloned().unwrap_or_default();
    // the log keeps the title: after the purge the resource is gone
    let title: Option<String> = mosaikit_db::query_scalar("select title from core.resources where id = $1")
        .bind(id)
        .fetch_optional(&k.db)
        .await?;
    // to the trash: the contents on disk stay until the purge
    tx.delete_resource(id).await?;
    let mut notes = crate::host::Deferred::default();
    let (_, tx) =
        run_hook(k, c, &p, d, tx, "after_delete", Some(id), previous.clone(), Some(&previous), &mut notes)
            .await?;
    tx.commit().await?;
    notes.flush(k, c, &p.id).await;
    events::record(
        k,
        Some(c.tenant.tenant_id),
        Some(c.user.user_id),
        Some(&p.id),
        Some(id),
        "resource.delete",
        json!({ "kind": d.name, "title": title }),
    )
    .await;
    Ok(())
}

/// Command of the logic of the plugin (`msk.call` from the UI).
pub async fn call(k: &Kernel, c: &Caller, plugin: &str, name: &str, args: Value) -> Result<Value> {
    call_depth(k, c, plugin, name, args, 0).await
}

/// Like `call`, from another plugin (`plugin.call`) at depth `depth`.
pub(crate) async fn call_depth(
    k: &Kernel,
    c: &Caller,
    plugin: &str,
    name: &str,
    args: Value,
    depth: u8,
) -> Result<Value> {
    let (p, _) = crate::access::require(k, c, plugin, crate::access::USE).await?;
    let tx = k.db.begin_plugin(&p.id, &c.ctx()).await?;
    let msg = json!({ "abi": 1, "kind": "command", "name": name, "args": args, "ctx": ctx_json(c, &p.id) });
    let mut notes = crate::host::Deferred::default();
    let (out, tx) = host::run(k, c, &p, tx, msg, FUEL_COMMAND, depth, &mut notes).await?;
    tx.commit().await?;
    notes.flush(k, c, &p.id).await;
    Ok(out)
}

/// Calls per minute a public link allows on its public commands, and the tenant on all its links.
const PUBLIC_CALLS_PER_LINK: u32 = 30;
const PUBLIC_CALLS_PER_TENANT: u32 = 300;
/// A public command that writes: calls a minute for a link and for a tenant (on top of the limits above).
const PUBLIC_WRITES_PER_LINK: u32 = 10;
const PUBLIC_WRITES_PER_TENANT: u32 = 100;
const PUBLIC_WINDOW: std::time::Duration = std::time::Duration::from_secs(60);

/// A public command of the plugin of the link, for whoever holds it (`POST /p/{token}/call/{name}`).
/// `r` comes from `links::resolve` (the server resolves the link again on every call, so a revoked,
/// expired or password-locked link never reaches this point). Only a command the plugin declares in
/// `[[public_commands]]`, only if the tenant allows public commands, within the rate limits. It runs
/// in a read only transaction with the link context and no user: what it can read is the resource of
/// the link and its descendants, whatever the arguments say.
pub async fn call_public(k: &Kernel, r: &crate::links::Resolved, name: &str, args: Value) -> Result<Value> {
    let p = k.plugins.active(&r.plugin_id)?;
    let decl = p
        .manifest
        .public_commands
        .iter()
        .find(|d| d.name == name)
        .ok_or_else(|| Error::forbidden("this command is not public").with_code("command_not_public"))?;
    if !r.public_commands_enabled {
        return Err(Error::forbidden("public commands are turned off for this tenant")
            .with_code("public_commands_off"));
    }
    let max = decl.max_arg_bytes.unwrap_or(mosaikit_mskp::MAX_PUBLIC_ARG_BYTES);
    if serde_json::to_vec(&args)?.len() > max {
        return Err(Error::bad("the arguments are too large").with_code("args_too_large"));
    }
    if !k.limiter.hit(&format!("pubcall:link:{}", r.link_id), PUBLIC_CALLS_PER_LINK, PUBLIC_WINDOW)
        || !k.limiter.hit(&format!("pubcall:tenant:{}", r.tenant), PUBLIC_CALLS_PER_TENANT, PUBLIC_WINDOW)
    {
        return Err(Error::new(crate::Kind::TooMany, "too many requests: try again in a minute")
            .with_code("public_rate_limited"));
    }
    // a command that writes (an answer to a form, a vote) has its own, tighter limits and a transaction that may write
    if decl.write
        && (!k.limiter.hit(&format!("pubwrite:link:{}", r.link_id), PUBLIC_WRITES_PER_LINK, PUBLIC_WINDOW)
            || !k.limiter.hit(
                &format!("pubwrite:tenant:{}", r.tenant),
                PUBLIC_WRITES_PER_TENANT,
                PUBLIC_WINDOW,
            ))
    {
        return Err(Error::new(crate::Kind::TooMany, "too many requests: try again in a minute")
            .with_code("public_rate_limited"));
    }
    let tx = if decl.write {
        k.db.begin_plugin(&p.id, &r.ctx()).await?
    } else {
        let mut tx = k.db.begin_plugin_read(&p.id, &r.ctx()).await?;
        tx.make_read_only().await?;
        tx
    };
    let (out, tx) = host::run_public(k, r, &p, tx, name, args, decl.write).await?;
    tx.commit().await?;
    // one event per link and minute at most: an anonymous caller cannot flood the log (a write is always recorded:
    // it is rate limited and it changes data)
    if decl.write || k.limiter.hit(&format!("pubcall:audit:{}", r.link_id), 1, PUBLIC_WINDOW) {
        events::record(
            k,
            Some(r.tenant),
            None,
            Some(&r.plugin_id),
            Some(r.resource),
            "link.call",
            json!({ "link": r.link_id, "command": name }),
        )
        .await;
    }
    Ok(out)
}
