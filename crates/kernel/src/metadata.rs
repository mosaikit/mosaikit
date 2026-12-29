//! The metadata sheet of an item: a base profile every kind of item has (description, keywords, licence, contact,
//! dates, language, box on the map) that a plugin extends with fields of its own (`[[metadata]]`). The sheet is
//! kept apart from the item; the version that is public is a copy taken when the item is published or a change of
//! it is approved, so a visitor reads what was published and not a draft. The picture of the item is its card
//! picture (`thumbnail`), not part of the sheet.

use mosaikit_mskp::{FieldDecl, FieldKind};
use serde_json::{json, Map, Value};
use uuid::Uuid;

use crate::acl::{self, Level};
use crate::{Caller, Error, Kernel, Result};

/// Longest description, in characters.
const MAX_DESCRIPTION: usize = 4000;
/// Longest text of one of the other base fields.
const MAX_LINE: usize = 300;

/// The base profile, as fields (so that it is checked like the fields of an item).
pub fn base_fields() -> Vec<FieldDecl> {
    let f = |key: &str, label: &str, kind: &str| -> FieldDecl {
        serde_json::from_value(json!({ "key": key, "label": label, "kind": kind }))
            .expect("base metadata field")
    };
    let mut description = f("description", "Description", "text");
    description.multiline = true;
    vec![
        description,
        f("keywords", "Keywords", "tags"),
        f("licence", "Licence", "text"),
        f("contact_name", "Contact name", "text"),
        f("contact_email", "Contact email", "text"),
        f("contact_url", "Contact web page", "text"),
        f("created", "Created", "date"),
        f("updated", "Updated", "date"),
        f("language", "Language", "text"),
        f("bbox", "Area", "bbox"),
    ]
}

/// The fields a plugin adds for a kind of its items.
fn extra_fields(k: &Kernel, plugin_id: &str, kind: &str) -> Vec<FieldDecl> {
    k.plugins
        .get(plugin_id)
        .map(|p| {
            p.manifest
                .metadata
                .iter()
                .filter(|m| m.resource.as_deref().is_none_or(|r| r == kind))
                .flat_map(|m| m.fields.clone())
                .collect()
        })
        .unwrap_or_default()
}

/// The sheet of a kind of item: the base profile and the fields of the plugin, with where they come from.
pub fn profile(k: &Kernel, plugin_id: &str, kind: &str) -> Value {
    let describe = |f: &FieldDecl, from: &str| {
        let mut v = json!({
            "key": f.key,
            "label": if f.label.is_empty() { f.key.clone() } else { f.label.clone() },
            "kind": f.kind,
            "required": f.required,
            "from": from,
        });
        if f.multiline {
            v["multiline"] = json!(true);
        }
        if !f.options.is_empty() {
            v["options"] = json!(f.options);
        }
        if !f.option_labels.is_empty() {
            v["option_labels"] = json!(f.option_labels);
        }
        v
    };
    let mut fields: Vec<Value> = base_fields().iter().map(|f| describe(f, "base")).collect();
    fields.extend(extra_fields(k, plugin_id, kind).iter().map(|f| describe(f, "plugin")));
    json!({ "fields": fields })
}

fn is_language(s: &str) -> bool {
    // a language tag as in BCP 47 (`it`, `en-GB`, `zh-Hans`)
    let mut parts = s.split('-');
    let first = parts.next().unwrap_or("");
    (2..=3).contains(&first.len())
        && first.chars().all(|c| c.is_ascii_lowercase())
        && parts.all(|p| (1..=8).contains(&p.len()) && p.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// Checks the sheet: the kinds of its fields, and the rules of the base profile.
fn check(fields: &[FieldDecl], input: &Map<String, Value>) -> Result<Map<String, Value>> {
    let mut data = crate::crud::coerce_fields(fields, input, None)?;
    let bad = |m: &str| Error::bad(m.to_string());
    for (k, v) in &data {
        let Some(s) = v.as_str() else { continue };
        let limit = if k == "description" { MAX_DESCRIPTION } else { MAX_LINE };
        if fields.iter().any(|f| &f.key == k && f.kind == FieldKind::Text) && s.chars().count() > limit {
            return Err(Error::bad(format!("the text of '{k}' has at most {limit} characters")));
        }
    }
    if let Some(l) = data.get("language").and_then(Value::as_str) {
        // one or more language tags, separated by commas or spaces; kept as `it, en`
        let tags: Vec<&str> = l.split([',', ' ']).filter(|x| !x.is_empty()).collect();
        if tags.is_empty() || tags.len() > 10 || !tags.iter().all(|t| is_language(t)) {
            return Err(bad("language: use language tags such as it, en or pt-BR, separated by commas"));
        }
        data.insert("language".into(), json!(tags.join(", ")));
    }
    if let Some(e) = data.get("contact_email").and_then(Value::as_str) {
        let ok = e.split_once('@').is_some_and(|(a, b)| {
            !a.is_empty()
                && b.contains('.')
                && !b.starts_with('.')
                && !b.ends_with('.')
                && !e.contains(char::is_whitespace)
        });
        if !ok {
            return Err(bad("contact_email: not an email address"));
        }
    }
    if let Some(u) = data.get("contact_url").and_then(Value::as_str) {
        if !(u.starts_with("https://") || u.starts_with("http://")) || u.contains(char::is_whitespace) {
            return Err(bad("contact_url: an address that starts with http:// or https://"));
        }
    }
    data.retain(|_, v| !v.is_null());
    Ok(data)
}

fn all_fields(k: &Kernel, plugin_id: &str, kind: &str) -> Vec<FieldDecl> {
    let mut f = base_fields();
    f.extend(extra_fields(k, plugin_id, kind));
    f
}

async fn working(k: &Kernel, rid: Uuid) -> Result<Option<Value>> {
    Ok(mosaikit_db::query("select data from core.resource_metadata where resource_id = $1")
        .bind(rid)
        .fetch_optional(&k.db)
        .await?
        .map(|r| r.get::<Value, _>(0)))
}

pub(crate) async fn published(k: &Kernel, rid: Uuid) -> Result<Option<Value>> {
    Ok(mosaikit_db::query(
        "select version, data, published_at from core.resource_metadata_published where resource_id = $1",
    )
    .bind(rid)
    .fetch_optional(&k.db)
    .await?
    .map(|r| {
        let at: chrono::DateTime<chrono::Utc> = r.get(2);
        json!({ "version": r.get::<i32, _>(0), "data": r.get::<Value, _>(1), "published_at": at })
    }))
}

/// The sheet of an item. A person with access reads the working sheet (and the public version, when there is one); a
/// visitor reads the public version only. `can_edit`: the person may change the sheet.
pub async fn get(k: &Kernel, c: &Caller, rid: Uuid) -> Result<Value> {
    let m = acl::meta(k, c, rid).await?;
    let public = published(k, rid).await?;
    let data = if c.anon {
        public.as_ref().map(|p| p["data"].clone()).unwrap_or_else(|| json!({}))
    } else {
        working(k, rid).await?.unwrap_or_else(|| json!({}))
    };
    Ok(json!({
        "profile": profile(k, &m.plugin_id, &m.kind),
        "data": data,
        "published": public,
        "can_edit": !c.anon && m.level >= Level::Write,
    }))
}

/// Changes some fields of the sheet of an item and keeps the others (a plugin writes what it holds): a `null` removes a
/// field. The result is checked and published as when a person saves the sheet.
pub async fn merge(k: &Kernel, c: &Caller, rid: Uuid, patch: &Map<String, Value>) -> Result<Value> {
    let mut data = match working(k, rid).await? {
        Some(Value::Object(m)) => m,
        _ => Map::new(),
    };
    for (key, v) in patch {
        data.insert(key.clone(), v.clone());
    }
    put(k, c, rid, &data).await
}

/// Replaces the sheet of an item (the person changes it). While the item is public the change is public at once, or asks
/// for review when the tenant reviews the publications of that kind.
pub async fn put(k: &Kernel, c: &Caller, rid: Uuid, input: &Map<String, Value>) -> Result<Value> {
    if c.anon {
        return Err(Error::forbidden("sign in to change the metadata"));
    }
    let m = acl::require_level(k, c, rid, Level::Write).await?;
    let data =
        check(&all_fields(k, &m.plugin_id, &m.kind), input).map_err(|e| e.with_code("metadata_invalid"))?;
    mosaikit_db::query(
        "insert into core.resource_metadata (resource_id, data, updated_by) values ($1, $2, $3)
         on conflict (resource_id) do update set data = excluded.data, updated_at = now(), updated_by = excluded.updated_by",
    )
    .sqlite(
        "insert into core_resource_metadata (resource_id, data, updated_by) values (?1, ?2, ?3)
         on conflict (resource_id) do update set data = excluded.data,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), updated_by = excluded.updated_by",
    )
    .bind(rid)
    .bind(Value::Object(data))
    .bind(c.user.user_id)
    .execute(&k.db)
    .await?;
    let public: i64 =
        mosaikit_db::query_scalar("select count(*) from core.public_items where resource_id = $1")
            .bind(rid)
            .fetch_one(&k.db)
            .await?;
    if public > 0 {
        if crate::publication_review::required_for(&c.tenant.settings, &m.plugin_id, &m.kind) {
            crate::publication_review::changed(k, c, rid, &m.plugin_id, &m.kind).await;
        } else {
            snapshot(k, rid).await?;
            crate::feed::record_by(k, c, &m.plugin_id, &m.kind, &[rid], crate::feed::Op::Upsert, "sheet")
                .await;
        }
    }
    get(k, c, rid).await
}

/// The sheet becomes the public version (a new version number); an item without a sheet has no public one.
pub(crate) async fn snapshot(k: &Kernel, rid: Uuid) -> Result<()> {
    let Some(data) = working(k, rid).await? else { return drop_published(k, rid).await };
    mosaikit_db::query(
        "insert into core.resource_metadata_published (resource_id, version, data) values ($1, 1, $2)
         on conflict (resource_id) do update set version = core.resource_metadata_published.version + 1,
            data = excluded.data, published_at = now()",
    )
    .sqlite(
        "insert into core_resource_metadata_published (resource_id, version, data) values (?1, 1, ?2)
         on conflict (resource_id) do update set version = core_resource_metadata_published.version + 1,
            data = excluded.data, published_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
    )
    .bind(rid)
    .bind(data)
    .execute(&k.db)
    .await?;
    Ok(())
}

/// The item leaves the Home: its public version goes (the working sheet stays).
pub(crate) async fn drop_published(k: &Kernel, rid: Uuid) -> Result<()> {
    mosaikit_db::query("delete from core.resource_metadata_published where resource_id = $1")
        .bind(rid)
        .execute(&k.db)
        .await?;
    Ok(())
}

/// The fields the plugin marks `required` have to be filled before the item is published.
pub(crate) async fn check_complete(k: &Kernel, plugin_id: &str, kind: &str, rid: Uuid) -> Result<()> {
    let required: Vec<FieldDecl> =
        extra_fields(k, plugin_id, kind).into_iter().filter(|f| f.required).collect();
    if required.is_empty() {
        return Ok(());
    }
    let data = working(k, rid).await?.unwrap_or_else(|| json!({}));
    let missing: Vec<String> = required
        .iter()
        .filter(|f| data.get(&f.key).is_none_or(Value::is_null))
        .map(|f| if f.label.is_empty() { f.key.clone() } else { f.label.clone() })
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(Error::bad(format!("the metadata sheet is incomplete: {}", missing.join(", ")))
        .with_code("metadata_incomplete"))
}
