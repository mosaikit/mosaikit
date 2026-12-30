//! The Home as a catalog: every item the caller may see (their own, the ones shared with them and the ones
//! published on the Home), with filters on what every item has (app, kind, owner, dates, size, where it comes from,
//! who it is visible to) and the count of each value, as in a catalog of datasets or of products.
//!
//! The same call serves a signed-in person and a visitor (`Caller::anon`): the database decides what is visible
//! (`core.levels_for`, `core.level_for`), so a visitor's facets count only what is published.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{Caller, Kernel, Result};

/// Rows read at most before the filters (a tenant with more is narrowed by the filters of the database later).
const READ_AT_MOST: i64 = 5000;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CatalogQuery {
    /// words found in the title or in the name of the owner
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub plugin: Vec<String>,
    #[serde(default)]
    pub kind: Vec<String>,
    /// ids of the owners
    #[serde(default)]
    pub owner: Vec<Uuid>,
    /// where it comes from: `mine`, `shared` (with me), `public`
    #[serde(default)]
    pub source: Vec<String>,
    /// of my items: `public`, `shared` (by me), `private`
    #[serde(default)]
    pub visibility: Vec<String>,
    /// values of the fields an app offers as filters, `field=value` (the app is chosen in `plugin`)
    #[serde(default)]
    pub attr: Vec<String>,
    /// ranges of a number or date field an app offers as filter, `field=from..to` (either side may be left out)
    #[serde(default)]
    pub range: Vec<String>,
    /// boxes: items whose `bbox` field intersects, `field=west,south,east,north`
    #[serde(default)]
    pub bbox: Vec<String>,
    /// changed in the last N days
    #[serde(default)]
    pub updated_days: Option<i64>,
    /// `s` under 1 MB, `m` 1-10 MB, `l` over 10 MB
    #[serde(default)]
    pub size: String,
    /// `updated` (default), `title`, `owner`, `created`
    #[serde(default)]
    pub sort: String,
    /// include the items inside folders (default: only the first level)
    #[serde(default)]
    pub deep: bool,
    #[serde(default)]
    pub offset: i64,
    #[serde(default)]
    pub limit: i64,
    /// language of the labels of the filters of the apps (`it`, `en`); empty: English
    #[serde(default)]
    pub lang: String,
}

/// Fields of the metadata sheet the kernel offers as filters of the Home, in the group «Metadata» (the sheet keeps
/// them as `meta.<key>` among the values of the filters).
const SHEET_GROUP: &str = "Metadata";

#[derive(Debug, Clone, Serialize)]
pub struct CatalogItem {
    pub id: Uuid,
    pub plugin_id: String,
    pub plugin: String,
    pub icon: String,
    /// Name of the icon of the shell (Lucide) declared by the manifest; `icon` is the old emoji.
    pub icon_name: Option<String>,
    pub kind: String,
    pub title: String,
    pub owner_id: Uuid,
    pub owner: String,
    pub size_bytes: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub level: &'static str,
    pub mine: bool,
    /// somebody shared it with me (my own items are `mine`)
    pub shared_with_me: bool,
    /// I shared it with somebody
    pub shared_by_me: bool,
    /// visible to everybody because it, or a folder above it, is published
    pub public: bool,
    /// it is published itself (the menu offers «Remove from the home»)
    pub published: bool,
    /// it has a picture of its own for the card (`GET resources/<id>/thumb`)
    pub thumb: bool,
    /// the values of the fields declared with `filter = true` (field -> value)
    #[serde(skip)]
    pub attrs: std::collections::BTreeMap<String, String>,
    /// the description of the item: its own `description` property, kept with the values of the filters
    pub description: String,
    /// keywords of the metadata sheet, for the search (a visitor: the public version only)
    #[serde(skip)]
    pub sheet: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FacetValue {
    pub value: String,
    pub label: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Facet {
    /// `source`, `plugin`, `kind`, `owner`, `visibility`, or `attr:<field>` for the filter of an app
    pub key: String,
    /// the title of the filter of an app (the others have a title of the host)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// how the filter of an app is shown: `choice`, `bool`, `tags` (values), `number`, `date` (`min`, `max`), `bbox` (`extent`)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub kind: String,
    /// the panel the filter of an app belongs to
    #[serde(skip_serializing_if = "String::is_empty")]
    pub group: String,
    pub values: Vec<FacetValue>,
    /// smallest and largest value there are (number, date) among the items that pass the other filters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<String>,
    /// the box that holds all the boxes there are (`bbox`): west, south, east, north
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extent: Option<[f64; 4]>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Catalog {
    /// items that pass the filters, before paging
    pub total: i64,
    /// items the caller sees, with no filter
    pub all: i64,
    pub items: Vec<CatalogItem>,
    pub facets: Vec<Facet>,
}

impl CatalogItem {
    fn sources(&self) -> Vec<&'static str> {
        let mut s = vec![];
        if self.mine {
            s.push("mine");
        }
        if self.shared_with_me {
            s.push("shared");
        }
        if self.public {
            s.push("public");
        }
        s
    }
    fn visibility(&self) -> Vec<&'static str> {
        if !self.mine {
            return vec![];
        }
        let mut v = vec![];
        if self.public {
            v.push("public");
        }
        if self.shared_by_me {
            v.push("shared");
        }
        if !self.public && !self.shared_by_me {
            v.push("private");
        }
        v
    }
}

fn size_class(b: i64) -> &'static str {
    if b < 1_000_000 {
        "s"
    } else if b < 10_000_000 {
        "m"
    } else {
        "l"
    }
}

/// Does the item pass the filters (all except the one called `skip`, to count the values of that filter)?
fn passes(i: &CatalogItem, q: &CatalogQuery, skip: &str, now: DateTime<Utc>) -> bool {
    let has = |list: &[String], v: &str| list.is_empty() || list.iter().any(|x| x == v);
    if !q.q.trim().is_empty() {
        let hay =
            format!("{} {} {} {} {}", i.title, i.owner, i.plugin, i.description, i.sheet).to_lowercase();
        if !q.q.to_lowercase().split_whitespace().all(|w| hay.contains(w)) {
            return false;
        }
    }
    (skip == "plugin" || has(&q.plugin, &i.plugin_id))
        && (skip == "kind" || has(&q.kind, &i.kind))
        && (skip == "owner" || q.owner.is_empty() || q.owner.contains(&i.owner_id))
        && (skip == "source"
            || q.source.is_empty()
            || i.sources().iter().any(|s| q.source.iter().any(|x| x == s)))
        && (skip == "visibility"
            || q.visibility.is_empty()
            || i.visibility().iter().any(|s| q.visibility.iter().any(|x| x == s)))
        && q.attr.iter().all(|a| {
            // several values of one field are alternatives, different fields all have to match
            let Some((k, _)) = a.split_once('=') else { return true };
            if skip == format!("attr:{k}") {
                return true;
            }
            q.attr
                .iter()
                .filter(|x| x.split_once('=').is_some_and(|(kk, _)| kk == k))
                .any(|x| {
                    x.split_once('=').is_some_and(|(_, v)| {
                        i.attrs.get(k).is_some_and(|have| {
                            holds(have, v)
                        })
                    })
                })
        })
        && q.range.iter().all(|a| {
            let Some((k, r)) = a.split_once('=') else { return true };
            skip == format!("attr:{k}") || i.attrs.get(k).is_some_and(|have| in_range(have, r))
        })
        && q.bbox.iter().all(|a| {
            let Some((k, b)) = a.split_once('=') else { return true };
            if skip == format!("attr:{k}") {
                return true;
            }
            let want = parse_box(b);
            let have = i.attrs.get(k).and_then(|h| parse_box(h));
            matches!((want, have), (Some(w), Some(h)) if w[0] <= h[2] && h[0] <= w[2] && w[1] <= h[3] && h[1] <= w[3])
        })
        && q.updated_days.is_none_or(|d| i.updated_at >= now - chrono::Duration::days(d))
        && (q.size.is_empty() || size_class(i.size_bytes) == q.size)
}

/// Fields of the sheet that are no filters (free text, contacts, the box: the box is a field of the apps).
const SHEET_SKIP: &[&str] = &["contact_url"];

/// The value of a field of the sheet as kept among the filters: text, a list of words as JSON, a number, yes/no.
/// The languages (`it, en`) are a list.
fn sheet_value(key: &str, v: &serde_json::Value) -> Option<String> {
    use serde_json::Value as V;
    let s = match v {
        V::String(s) if key == "language" => {
            let l: Vec<&str> = s.split([',', ' ']).filter(|x| !x.is_empty()).collect();
            return (!l.is_empty()).then(|| serde_json::json!(l).to_string());
        }
        V::String(s) => s.trim().to_string(),
        V::Array(a) if !a.is_empty() && a.iter().all(|x| x.is_number()) => return Some(v.to_string()),
        V::Array(a) => {
            let l: Vec<&str> = a.iter().filter_map(|x| x.as_str()).filter(|x| !x.is_empty()).collect();
            return (!l.is_empty()).then(|| serde_json::json!(l).to_string());
        }
        V::Number(n) => n.to_string(),
        V::Bool(b) => b.to_string(),
        _ => return None,
    };
    (!s.is_empty()).then_some(s)
}

/// A filter to offer: the key among the values of the items, the declaration, and the app it belongs to (none: all).
struct Spec {
    attr: String,
    fd: mosaikit_mskp::FieldDecl,
    plugin: Option<String>,
}

/// Does the value kept for a filter hold the wanted one (the same text, or one of the tags of a list)?
fn holds(have: &str, want: &str) -> bool {
    have == want
        || (have.starts_with('[')
            && serde_json::from_str::<Vec<serde_json::Value>>(have)
                .is_ok_and(|l| l.iter().any(|x| x.as_str().is_some_and(|s| s.eq_ignore_ascii_case(want)))))
}

/// `from..to` over numbers or dates (`YYYY-MM-DD`): a side that is left out is open. A range that does not read is no filter.
fn in_range(have: &str, range: &str) -> bool {
    let Some((from, to)) = range.split_once("..") else { return true };
    let (from, to) = (from.trim(), to.trim());
    if let Ok(h) = have.parse::<f64>() {
        return from.parse::<f64>().map_or(from.is_empty(), |f| h >= f)
            && to.parse::<f64>().map_or(to.is_empty(), |t| h <= t);
    }
    (from.is_empty() || have >= from) && (to.is_empty() || have <= to)
}

/// Four numbers, as a list in JSON (`[w,s,e,n]`) or separated by commas.
fn parse_box(s: &str) -> Option<[f64; 4]> {
    let n: Vec<f64> = if s.trim_start().starts_with('[') {
        serde_json::from_str::<Vec<f64>>(s).ok()?
    } else {
        s.split(',').map(|x| x.trim().parse::<f64>()).collect::<std::result::Result<Vec<f64>, _>>().ok()?
    };
    (n.len() == 4 && n.iter().all(|x| x.is_finite())).then(|| [n[0], n[1], n[2], n[3]])
}

fn facet(key: &str, items: &[&CatalogItem], value: impl Fn(&CatalogItem) -> Vec<(String, String)>) -> Facet {
    let mut map: std::collections::BTreeMap<String, (String, i64)> = Default::default();
    for i in items {
        for (v, l) in value(i) {
            map.entry(v).or_insert((l, 0)).1 += 1;
        }
    }
    let mut values: Vec<FacetValue> =
        map.into_iter().map(|(value, (label, count))| FacetValue { value, label, count }).collect();
    values.sort_by(|a, b| {
        b.count.cmp(&a.count).then_with(|| a.label.to_lowercase().cmp(&b.label.to_lowercase()))
    });
    Facet {
        key: key.to_string(),
        label: String::new(),
        kind: String::new(),
        group: String::new(),
        values,
        min: None,
        max: None,
        extent: None,
    }
}

pub async fn catalog(k: &Kernel, c: &Caller, q: &CatalogQuery) -> Result<Catalog> {
    let me = if c.anon { None } else { Some(c.user.user_id) };
    let public_on = c.tenant.settings.public_access_enabled;
    let rows = mosaikit_db::query(
        "with lv as (select id, level from core.levels_for($1, $2))
         select r.id, r.plugin_id, r.kind, r.title, r.owner_id, coalesce(nullif(u.display_name, ''), u.username),
                r.size_bytes, r.created_at, r.updated_at, lv.level::int,
                r.owner_id is not distinct from $1,
                $1::uuid is not null and r.owner_id is distinct from $1 and exists (
                    select 1 from core.grants g
                    where g.resource_id = any(r.ancestors || r.id)
                      and ((g.principal_type = 'user' and g.principal_id = $1)
                        or (g.principal_type = 'group' and g.principal_id in (
                              select gm.group_id from core.group_members gm where gm.user_id = $1)))),
                exists (select 1 from core.grants g where g.resource_id = r.id),
                $3 and exists (select 1 from core.public_items p
                              where p.resource_id = r.id
                                 or (p.scope = 'tree' and p.resource_id = any(r.ancestors))
                                 or (p.scope = 'level' and p.resource_id = r.parent_id)),
                exists (select 1 from core.public_items p where p.resource_id = r.id),
                exists (select 1 from core.resource_thumbs th where th.resource_id = r.id)
         from lv join core.resources r on r.id = lv.id join core.users u on u.id = r.owner_id
         where r.tenant_id = $2 and ($4 or r.parent_id is null)
         order by r.updated_at desc limit $5",
    )
    .sqlite(format!(
        "select * from (
           select r.id, r.plugin_id, r.kind, r.title, r.owner_id, coalesce(nullif(u.display_name, ''), u.username),
                  r.size_bytes, r.created_at, r.updated_at, {lvl} as lvl,
                  r.owner_id is ?1 as mine,
                  (?1 is not null and r.owner_id is not ?1 and exists (
                      select 1 from core_grants g
                      where (g.resource_id = r.id or g.resource_id in (select value from json_each(r.ancestors)))
                        and ((g.principal_type = 'user' and g.principal_id = ?1)
                          or (g.principal_type = 'group' and g.principal_id in (
                                select gm.group_id from core_group_members gm where gm.user_id = ?1))))) as shared_with_me,
                  exists (select 1 from core_grants g where g.resource_id = r.id) as shared_by_me,
                  (?3 and exists (select 1 from core_public_items p
                                  where p.resource_id = r.id
                                     or (p.scope = 'tree' and p.resource_id in (select value from json_each(r.ancestors)))
                                     or (p.scope = 'level' and p.resource_id = r.parent_id))) as public,
                  exists (select 1 from core_public_items p where p.resource_id = r.id) as published,
                  exists (select 1 from core_resource_thumbs th where th.resource_id = r.id) as thumb,
                  r.updated_at as ord
           from core_resources r join core_users u on u.id = r.owner_id
           where r.tenant_id = ?2 and r.deleted_at is null and (?4 or r.parent_id is null))
         where lvl >= 1 order by ord desc limit ?5",
        lvl = mosaikit_sql_guard::sqlite::level_for("?1", "r.tenant_id", "r.id", "r.ancestors")
    ))
    .bind(me)
    .bind(c.tenant.tenant_id)
    .bind(public_on)
    .bind(q.deep)
    .bind(READ_AT_MOST)
    .fetch_all(&k.db)
    .await?;
    let mut items: Vec<CatalogItem> = rows
        .iter()
        .map(|r| {
            let pid: String = r.get(1);
            let (label, icon, icon_name) = k
                .plugins
                .get(&pid)
                .map(|p| {
                    (
                        p.manifest.contribution.label.clone(),
                        p.manifest.contribution.icon.clone(),
                        p.manifest.icon.clone(),
                    )
                })
                .unwrap_or_else(|| (pid.clone(), String::new(), None));
            CatalogItem {
                id: r.get(0),
                plugin: label,
                icon,
                icon_name,
                plugin_id: pid,
                kind: r.get(2),
                title: r.get(3),
                owner_id: r.get(4),
                owner: r.get(5),
                size_bytes: r.get(6),
                created_at: r.get(7),
                updated_at: r.get(8),
                level: crate::acl::Level::from_i32(r.get(9)).name(),
                mine: r.get(10),
                shared_with_me: r.get(11),
                shared_by_me: r.get(12),
                public: r.get(13),
                published: r.get(14),
                thumb: r.get(15),
                attrs: Default::default(),
                sheet: String::new(),
                description: String::new(),
            }
        })
        .collect();
    // a type the manifest keeps off the Home (`listable = false`) is never a card, and a type without
    // `public_read` is never one for a visitor
    items.retain(|i| {
        k.plugins.get(&i.plugin_id).is_none_or(|p| {
            p.manifest
                .resources
                .iter()
                .find(|r| r.name == i.kind)
                .is_none_or(|r| r.listable && (r.public_read || !c.anon))
        })
    });
    // the values of the fields the apps offer as filters, for the items that are here
    if k.plugins.list().iter().any(|p| {
        p.manifest.resources.iter().any(|r| r.fields.iter().any(|f| f.filter || f.key == "description"))
    }) {
        let rows = mosaikit_db::query(
            "select a.resource_id, a.key, a.value from core.resource_attrs a
             join core.resources r on r.id = a.resource_id where r.tenant_id = $1",
        )
        .sqlite(
            "select a.resource_id, a.key, a.value from core_resource_attrs a
             join core_resources r on r.id = a.resource_id where r.tenant_id = ?1",
        )
        .bind(c.tenant.tenant_id)
        .fetch_all(&k.db)
        .await?;
        let mut by: std::collections::HashMap<Uuid, Vec<(String, String)>> = Default::default();
        for r in &rows {
            let value: String = r.get(2);
            // a value a plugin removed is kept empty, to stay the plugin's own
            if !value.is_empty() {
                by.entry(r.get(0)).or_default().push((r.get(1), value));
            }
        }
        for i in &mut items {
            if let Some(list) = by.remove(&i.id) {
                i.attrs = list.into_iter().collect();
                i.description = i.attrs.get("description").cloned().unwrap_or_default();
            }
        }
    }
    // the metadata sheet: its words are searched, and its fields are filters (a visitor reads the public version
    // only, never a draft)
    {
        let table = if c.anon { "resource_metadata_published" } else { "resource_metadata" };
        let rows = mosaikit_db::query(format!(
            "select m.resource_id, m.data from core.{table} m join core.resources r on r.id = m.resource_id
             where r.tenant_id = $1"
        ))
        .bind(c.tenant.tenant_id)
        .fetch_all(&k.db)
        .await?;
        let mut by: std::collections::HashMap<Uuid, serde_json::Value> = Default::default();
        for r in &rows {
            by.insert(r.get(0), r.get(1));
        }
        for i in &mut items {
            let Some(data) = by.remove(&i.id) else { continue };
            let mut text = String::new();
            if let Some(w) = data.get("keywords").and_then(|v| v.as_array()) {
                for x in w.iter().filter_map(|x| x.as_str()) {
                    text.push(' ');
                    text.push_str(x);
                }
            }
            i.sheet = text;
            if let Some(o) = data.as_object() {
                for (key, v) in o {
                    if SHEET_SKIP.contains(&key.as_str()) {
                        continue;
                    }
                    if let Some(s) = sheet_value(key, v) {
                        i.attrs.insert(format!("meta.{key}"), s);
                    }
                }
            }
        }
    }
    // a visitor does not learn who owns what
    if c.anon {
        for i in &mut items {
            i.owner = String::new();
            i.owner_id = Uuid::nil();
        }
    }
    let now = Utc::now();
    let all = items.len() as i64;
    let facets = {
        let of = |skip: &str| items.iter().filter(|i| passes(i, q, skip, now)).collect::<Vec<_>>();
        let mut f = vec![
            facet("plugin", &of("plugin"), |i| vec![(i.plugin_id.clone(), i.plugin.clone())]),
            facet("kind", &of("kind"), |i| vec![(i.kind.clone(), i.kind.clone())]),
        ];
        if !c.anon {
            // mine, shared with me, public: a visitor has only the last one
            f.insert(
                0,
                facet("source", &of("source"), |i| {
                    i.sources().into_iter().map(|s| (s.to_string(), s.to_string())).collect()
                }),
            );
            f.push(facet("owner", &of("owner"), |i| vec![(i.owner_id.to_string(), i.owner.clone())]));
        }
        if !c.anon {
            f.push(facet("visibility", &of("visibility"), |i| {
                i.visibility().into_iter().map(|s| (s.to_string(), s.to_string())).collect()
            }));
        }
        // the filters of the metadata sheet every item has, then the ones of an app, offered once one app is chosen
        {
            use mosaikit_mskp::FieldKind as K;
            let mut specs: Vec<Spec> = crate::metadata::base_fields()
                .into_iter()
                .filter(|fd| fd.key != "contact_url")
                .map(|mut fd| {
                    if ["licence", "contact_name", "contact_email"].contains(&fd.key.as_str()) {
                        fd.kind = K::Choice;
                    } else if fd.key == "language" {
                        fd.kind = K::Tags;
                    }
                    // every field in the panel of what it is about
                    let group = match fd.key.as_str() {
                        "licence" => "Licence",
                        "contact_name" | "contact_email" => "Contact",
                        "created" | "updated" => "Time",
                        "bbox" => "Area",
                        _ => "Description",
                    };
                    fd.group = Some(group.to_string());
                    Spec { attr: format!("meta.{}", fd.key), fd, plugin: None }
                })
                .collect();
            if let [only] = q.plugin.as_slice() {
                if let Some(p) = k.plugins.get(only) {
                    let m = p.manifest.localized(if q.lang.is_empty() { "en" } else { &q.lang });
                    for r in &m.resources {
                        for fd in r.fields.iter().filter(|fd| fd.filter) {
                            specs.push(Spec {
                                attr: fd.key.clone(),
                                fd: fd.clone(),
                                plugin: Some(only.clone()),
                            });
                        }
                    }
                    for fd in m.metadata.iter().flat_map(|md| &md.fields).filter(|fd| fd.filter) {
                        let mut fd = fd.clone();
                        fd.group.get_or_insert_with(|| SHEET_GROUP.to_string());
                        specs.push(Spec { attr: format!("meta.{}", fd.key), fd, plugin: Some(only.clone()) });
                    }
                }
            }
            {
                {
                    for sp in &specs {
                        let (fd, only) = (&sp.fd, &sp.plugin);
                        let key = format!("attr:{}", sp.attr);
                        let title = if fd.label.is_empty() { fd.key.clone() } else { fd.label.clone() };
                        let group = fd.group.clone().unwrap_or_default();
                        if matches!(fd.kind, K::Number | K::Date | K::Bbox) {
                            // a range or a box: the extent of what there is, among the items that pass the other filters
                            let here = of(&key);
                            let have = here
                                .iter()
                                .filter(|i| only.as_ref().is_none_or(|o| i.plugin_id == *o))
                                .filter_map(|i| i.attrs.get(&sp.attr));
                            let mut x = facet(&key, &[], |_| vec![]);
                            x.label = title;
                            x.group = group;
                            if fd.kind == K::Bbox {
                                x.kind = "bbox".into();
                                x.extent = have.filter_map(|h| parse_box(h)).reduce(|a, b| {
                                    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
                                });
                                if x.extent.is_some() {
                                    f.push(x);
                                }
                            } else {
                                let num = fd.kind == K::Number;
                                x.kind = if num { "number" } else { "date" }.into();
                                let vals: Vec<&String> = have.collect();
                                let by =
                                    |a: &&&String, b: &&&String| match (a.parse::<f64>(), b.parse::<f64>()) {
                                        (Ok(p), Ok(q)) => p.total_cmp(&q),
                                        _ => a.cmp(b),
                                    };
                                x.min = vals.iter().min_by(by).map(|s| s.to_string());
                                x.max = vals.iter().max_by(by).map(|s| s.to_string());
                                if x.min.is_some() {
                                    f.push(x);
                                }
                            }
                            continue;
                        }
                        if fd.kind == K::Text {
                            // a word to find in the text (the description of the sheet)
                            let mut x = facet(&key, &[], |_| vec![]);
                            x.label = title;
                            x.group = group;
                            x.kind = "text".into();
                            if of(&key).iter().any(|i| i.attrs.contains_key(&sp.attr)) {
                                f.push(x);
                            }
                            continue;
                        }
                        let mut x = facet(&key, &of(&key), |i| {
                            if only.as_ref().is_some_and(|o| i.plugin_id != *o) {
                                return vec![];
                            }
                            if fd.kind == K::Tags {
                                let l: Vec<String> = i
                                    .attrs
                                    .get(&sp.attr)
                                    .and_then(|v| serde_json::from_str(v).ok())
                                    .unwrap_or_default();
                                return l.into_iter().map(|t| (t.clone(), t)).collect();
                            }
                            i.attrs
                                .get(&sp.attr)
                                .map(|v| {
                                    let label = match fd.kind {
                                        mosaikit_mskp::FieldKind::Bool => {
                                            (if v == "true" { "Yes" } else { "No" }).to_string()
                                        }
                                        _ => fd.option_labels.get(v).cloned().unwrap_or_else(|| v.clone()),
                                    };
                                    vec![(v.clone(), label)]
                                })
                                .unwrap_or_default()
                        });
                        x.label = title;
                        x.group = group;
                        x.kind = match fd.kind {
                            K::Bool => "bool",
                            K::Tags => "tags",
                            _ => "choice",
                        }
                        .into();
                        if !x.values.is_empty() {
                            f.push(x);
                        }
                    }
                }
            }
        }
        f
    };
    let mut shown: Vec<CatalogItem> = items.iter().filter(|i| passes(i, q, "", now)).cloned().collect();
    match q.sort.as_str() {
        "title" => shown.sort_by_key(|i| i.title.to_lowercase()),
        "owner" => shown.sort_by_key(|i| (i.owner.to_lowercase(), i.title.to_lowercase())),
        "created" => shown.sort_by_key(|i| std::cmp::Reverse(i.created_at)),
        _ => shown.sort_by_key(|i| std::cmp::Reverse(i.updated_at)),
    }
    let total = shown.len() as i64;
    let limit = if q.limit <= 0 { 48 } else { q.limit.min(200) } as usize;
    let page = shown.into_iter().skip(q.offset.max(0) as usize).take(limit).collect();
    Ok(Catalog { total, all, items: page, facets })
}
