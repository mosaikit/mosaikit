//! Pages a tenant composes with blocks (docs/architecture.md, "Pages of the tenant"): the sign-in page (`login`) and the Home
//! (`home`). A page is `{ options, blocks }` with a closed set of blocks and style tokens: never free HTML or CSS. A Tenant Manager
//! edits a **draft** per language, previews it and **publishes** it; people and visitors see the published version of their language
//! (else the one for every language, stored with the language `""`).

use serde_json::{json, Map, Value};

use crate::{events, Caller, Error, Kernel, Result};

const MAX_BLOCKS: usize = 40;
const MAX_TEXT: usize = 2000;
const MAX_CARDS: usize = 6;
const MAX_COLUMNS: usize = 3;
const MAX_LINKS: usize = 10;
const MAX_FEATURES: usize = 4;
const MAX_TITLE: usize = 60;

/// A page a tenant added: `x-` and a name of letters, digits and dashes.
pub fn is_custom(page: &str) -> bool {
    page.strip_prefix("x-").is_some_and(|n| {
        (1..=40).contains(&n.len())
            && n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    })
}

/// The pages that exist: the sign-in page, the Home (the one of the product, read only) and the ones a tenant added.
fn check_page(page: &str) -> Result<()> {
    if page == "login" || page == "home" || is_custom(page) {
        Ok(())
    } else {
        Err(Error::not_found("unknown page"))
    }
}

/// What a Tenant Manager may write: not the Home, which stays the one of the product.
fn check_writable(page: &str) -> Result<()> {
    check_page(page)?;
    if page == "home" {
        Err(Error::bad("the Home of the product is not edited: add a page of your own"))
    } else {
        Ok(())
    }
}

fn check_lang(lang: &str) -> Result<String> {
    let lang = lang.trim().to_lowercase();
    if lang.is_empty() || (lang.len() <= 8 && lang.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')) {
        Ok(lang)
    } else {
        Err(Error::bad("invalid language"))
    }
}

fn text(v: &Value, key: &str, max: usize) -> Result<String> {
    let s = v.get(key).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    if s.chars().count() > max || s.chars().any(|c| c.is_control() && c != '\n') {
        return Err(Error::bad(format!("{key}: at most {max} characters, no control characters")));
    }
    Ok(s)
}

fn token<'a>(v: &Value, key: &str, allowed: &[&'a str], default: &'a str) -> Result<&'a str> {
    match v.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::String(s)) => allowed
            .iter()
            .find(|a| **a == s)
            .copied()
            .ok_or_else(|| Error::bad(format!("{key}: not one of {}", allowed.join(", ")))),
        Some(_) => Err(Error::bad(format!("{key} must be a text"))),
    }
}

/// An address a button may lead to: `https://`, `mailto:` or a place of the app (`#/...`).
fn href(v: &Value, key: &str) -> Result<String> {
    let h = text(v, key, 500)?;
    let ok = h.starts_with("#/")
        || h.starts_with("mailto:")
        || url::Url::parse(&h).is_ok_and(|u| u.scheme() == "https");
    if h.is_empty() || ok {
        Ok(h)
    } else {
        Err(Error::bad("an address must be https://, mailto: or a place of the app (#/…)"))
    }
}

fn block(page: &str, b: &Value) -> Result<Value> {
    let kind = b.get("type").and_then(Value::as_str).unwrap_or_default();
    let align = |b: &Value| token(b, "align", &["left", "center"], "left");
    Ok(match kind {
        "heading" => {
            let level = b.get("level").and_then(Value::as_i64).unwrap_or(2);
            if !(1..=3).contains(&level) {
                return Err(Error::bad("heading: level 1 to 3"));
            }
            json!({ "type": "heading", "text": text(b, "text", 200)?, "level": level, "align": align(b)? })
        }
        "text" => {
            json!({ "type": "text", "text": text(b, "text", MAX_TEXT)?, "tone": token(b, "tone", &["default", "muted", "accent"], "default")?, "align": align(b)? })
        }
        "button" => {
            let label = text(b, "label", 80)?;
            let to = href(b, "href")?;
            if label.is_empty() || to.is_empty() {
                return Err(Error::bad("button: a label and an address are needed"));
            }
            json!({ "type": "button", "label": label, "href": to, "style": token(b, "style", &["primary", "outline"], "primary")?, "align": align(b)? })
        }
        "cards" => {
            let items = b.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            if items.len() > MAX_CARDS {
                return Err(Error::bad(format!("cards: at most {MAX_CARDS}")));
            }
            let mut out = Vec::new();
            for i in &items {
                out.push(json!({ "title": text(i, "title", 120)?, "text": text(i, "text", 500)?, "href": href(i, "href")? }));
            }
            json!({ "type": "cards", "items": out })
        }
        "hero" => {
            let (label, to) = (text(b, "label", 80)?, href(b, "href")?);
            if label.is_empty() != to.is_empty() {
                return Err(Error::bad("hero: the button needs a label and an address, or neither"));
            }
            json!({
                "type": "hero", "title": text(b, "title", 200)?, "text": text(b, "text", 500)?, "label": label, "href": to,
                "tone": token(b, "tone", &["plain", "soft", "accent"], "soft")?, "align": align(b)?
            })
        }
        "columns" => {
            let items = b.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            if items.len() > MAX_COLUMNS {
                return Err(Error::bad(format!("columns: at most {MAX_COLUMNS}")));
            }
            let mut out = Vec::new();
            for i in &items {
                let (label, to) = (text(i, "label", 80)?, href(i, "href")?);
                if label.is_empty() != to.is_empty() {
                    return Err(Error::bad("columns: the link needs a label and an address, or neither"));
                }
                out.push(json!({ "title": text(i, "title", 120)?, "text": text(i, "text", 500)?, "label": label, "href": to }));
            }
            json!({ "type": "columns", "items": out })
        }
        "links" => {
            let items = b.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            if items.len() > MAX_LINKS {
                return Err(Error::bad(format!("links: at most {MAX_LINKS}")));
            }
            let mut out = Vec::new();
            for i in &items {
                let (label, to) = (text(i, "label", 80)?, href(i, "href")?);
                if label.is_empty() || to.is_empty() {
                    return Err(Error::bad("links: every link needs a label and an address"));
                }
                out.push(json!({ "label": label, "href": to }));
            }
            json!({ "type": "links", "title": text(b, "title", 120)?, "items": out })
        }
        "note" => json!({
            "type": "note", "text": text(b, "text", 500)?, "tone": token(b, "tone", &["info", "success", "warning"], "info")?
        }),
        "slot" => {
            // the part of the page the product draws itself, placed where the Tenant Manager wants it
            let slot = b.get("slot").and_then(Value::as_str).unwrap_or_default();
            if page != "login" || slot != "form" {
                return Err(Error::bad("slot: not a part of this page"));
            }
            json!({ "type": "slot", "slot": slot })
        }
        "divider" => json!({ "type": "divider" }),
        "spacer" => json!({ "type": "spacer", "size": token(b, "size", &["s", "m", "l"], "m")? }),
        _ => return Err(Error::bad("unknown block type")),
    })
}

/// The side panel of the sign-in page: its texts, its colours and whether the image of the band shows under them.
fn panel_options(p: &Value) -> Result<Value> {
    let features = p.get("features").and_then(Value::as_array).cloned().unwrap_or_default();
    if features.len() > MAX_FEATURES {
        return Err(Error::bad(format!("panel: at most {MAX_FEATURES} lines")));
    }
    let mut lines = Vec::new();
    for f in &features {
        let line = text(&json!({ "f": f }), "f", 120)?;
        if !line.is_empty() {
            lines.push(line);
        }
    }
    Ok(json!({
        "title": text(p, "title", 120)?, "text": text(p, "text", 300)?, "features": lines,
        "tone": token(p, "tone", &["band", "accent", "soft", "plain"], "band")?,
        "image": token(p, "image", &["show", "hide"], "show")?
    }))
}

/// The page as it is stored: only the known blocks and tokens.
pub fn clean(page: &str, v: &Value) -> Result<Value> {
    check_page(page)?;
    let blocks = v.get("blocks").and_then(Value::as_array).cloned().unwrap_or_default();
    if blocks.len() > MAX_BLOCKS {
        return Err(Error::bad(format!("at most {MAX_BLOCKS} blocks")));
    }
    let blocks: Vec<Value> = blocks.iter().map(|b| block(page, b)).collect::<Result<_>>()?;
    if blocks.iter().filter(|b| b["type"] == "slot").count() > 1 {
        return Err(Error::bad("a page has one place for the part of the product"));
    }
    let opts = v.get("options").cloned().unwrap_or_else(|| json!({}));
    let mut options = Map::new();
    if is_custom(page) {
        let title = text(&opts, "title", MAX_TITLE)?;
        if title.is_empty() {
            return Err(Error::bad("title: a page needs a name"));
        }
        options.insert("title".into(), json!(title));
    }
    options
        .insert("background".into(), json!(token(&opts, "background", &["none", "soft", "accent"], "none")?));
    options.insert("intro".into(), json!(token(&opts, "intro", &["show", "hide"], "show")?));
    if let Some(panel) = opts.get("panel").filter(|p| p.is_object()) {
        options.insert("panel".into(), panel_options(panel)?);
    }
    Ok(json!({ "options": options, "blocks": blocks }))
}

async fn row(
    k: &Kernel,
    tenant: uuid::Uuid,
    page: &str,
    lang: &str,
) -> Result<(Option<Value>, Option<Value>)> {
    let r = mosaikit_db::query(
        "select draft, published from core.tenant_pages where tenant_id = $1 and page = $2 and lang = $3",
    )
    .bind(tenant)
    .bind(page)
    .bind(lang)
    .fetch_optional(&k.db)
    .await?;
    Ok(r.map(|r| (r.get::<Option<Value>, _>(0), r.get::<Option<Value>, _>(1))).unwrap_or((None, None)))
}

/// The published page of `lang`, else the one for every language; else the default of the product (`[pages]` of
/// `brand.toml`, for `lang`, else for every language); `None` when there is none.
pub async fn published(k: &Kernel, tenant: uuid::Uuid, page: &str, lang: &str) -> Result<Option<Value>> {
    check_page(page)?;
    let lang = check_lang(lang).unwrap_or_default();
    for l in [lang.as_str(), ""] {
        if let (_, Some(p)) = row(k, tenant, page, l).await? {
            return Ok(Some(p));
        }
    }
    Ok(product_default(k, page, &lang))
}

/// The default page of the product for `lang`, else the one for every language.
fn product_default(k: &Kernel, page: &str, lang: &str) -> Option<Value> {
    pick_default(&k.brand.page_defaults, page, lang)
}

fn pick_default(
    all: &std::collections::BTreeMap<String, std::collections::BTreeMap<String, Value>>,
    page: &str,
    lang: &str,
) -> Option<Value> {
    let defaults = all.get(page)?;
    defaults.get(lang).or_else(|| defaults.get("")).cloned()
}

/// What the editor shows: the draft and the published version of one language, the default of the product when the
/// tenant has neither, and the languages that have something.
pub async fn editor(k: &Kernel, c: &Caller, page: &str, lang: &str) -> Result<Value> {
    c.require_manager()?;
    check_page(page)?;
    let lang = check_lang(lang)?;
    let (draft, published) = row(k, c.tenant.tenant_id, page, &lang).await?;
    let langs: Vec<String> = mosaikit_db::query(
        "select lang from core.tenant_pages where tenant_id = $1 and page = $2 and (draft is not null or published is not null) order by lang",
    )
    .bind(c.tenant.tenant_id)
    .bind(page)
    .fetch_all(&k.db)
    .await?
    .iter()
    .map(|r| r.get::<String, _>(0))
    .collect();
    // a page the tenant has not composed: the editor starts from the default of the product (nothing is stored until it is saved)
    let default = if draft.is_none() && published.is_none() { product_default(k, page, &lang) } else { None };
    Ok(
        json!({ "page": page, "lang": lang, "draft": draft, "published": published, "default": default, "langs": langs }),
    )
}

/// Saves the draft (validated). Nothing is public until it is published.
pub async fn save_draft(k: &Kernel, c: &Caller, page: &str, lang: &str, v: &Value) -> Result<Value> {
    c.require_manager()?;
    check_writable(page)?;
    let lang = check_lang(lang)?;
    let page_json = clean(page, v)?;
    mosaikit_db::query(
        "insert into core.tenant_pages (tenant_id, page, lang, draft, updated_by) values ($1, $2, $3, $4, $5)
         on conflict (tenant_id, page, lang) do update set draft = excluded.draft, updated_by = excluded.updated_by, updated_at = now()",
    )
    .bind(c.tenant.tenant_id)
    .bind(page)
    .bind(&lang)
    .bind(&page_json)
    .bind(c.user.user_id)
    .execute(&k.db)
    .await?;
    Ok(page_json)
}

/// Publishes the draft: it becomes the page of the language and the draft is cleared.
pub async fn publish(k: &Kernel, c: &Caller, page: &str, lang: &str) -> Result<()> {
    c.require_manager()?;
    check_writable(page)?;
    let lang = check_lang(lang)?;
    let (draft, _) = row(k, c.tenant.tenant_id, page, &lang).await?;
    let draft = draft.ok_or_else(|| Error::bad("there is no draft to publish"))?;
    mosaikit_db::query(
        "update core.tenant_pages set published = $4, draft = null, published_at = now(), updated_by = $5, updated_at = now()
         where tenant_id = $1 and page = $2 and lang = $3",
    )
    .bind(c.tenant.tenant_id)
    .bind(page)
    .bind(&lang)
    .bind(&draft)
    .bind(c.user.user_id)
    .execute(&k.db)
    .await?;
    events::record(
        k,
        Some(c.tenant.tenant_id),
        Some(c.user.user_id),
        None,
        None,
        "tenant_page.publish",
        json!({ "page": page, "lang": lang }),
    )
    .await;
    Ok(())
}

/// The pages a visitor can reach from the Home: the published ones of the language (else the one for every language), in the
/// order they were published. `[{ id, title }]`.
pub async fn published_list(k: &Kernel, tenant: uuid::Uuid, lang: &str) -> Result<Vec<Value>> {
    let lang = check_lang(lang).unwrap_or_default();
    let rows = mosaikit_db::query(
        "select page, lang, published->'options'->>'title', published_at from core.tenant_pages
         where tenant_id = $1 and page like 'x-%' and published is not null and lang in ($2, '')
         order by published_at nulls last, page",
    )
    .bind(tenant)
    .bind(&lang)
    .fetch_all(&k.db)
    .await?;
    let mut out: Vec<(String, String, bool)> = Vec::new();
    for r in &rows {
        let (id, l, title) =
            (r.get::<String, _>(0), r.get::<String, _>(1), r.get::<Option<String>, _>(2).unwrap_or_default());
        match out.iter_mut().find(|x| x.0 == id) {
            Some(x) if !l.is_empty() => *x = (id, title, true),
            Some(_) => {}
            None => out.push((id, title, !l.is_empty())),
        }
    }
    Ok(out
        .into_iter()
        .map(|(id, title, _)| json!({ "id": id, "title": if title.is_empty() { id.clone() } else { title } }))
        .collect())
}

/// The pages a Tenant Manager added: `[{ id, title, published }]`, with a draft or published in any language.
pub async fn manage_list(k: &Kernel, c: &Caller) -> Result<Vec<Value>> {
    c.require_manager()?;
    let rows = mosaikit_db::query(
        "select page, coalesce(max(coalesce(published, draft)->'options'->>'title') filter (where lang = ''), max(coalesce(published, draft)->'options'->>'title')),
                max(case when published is not null then 1 else 0 end) = 1, min(coalesce(published_at, updated_at))
         from core.tenant_pages where tenant_id = $1 and page like 'x-%' group by page order by 4, 1",
    )
    .bind(c.tenant.tenant_id)
    .fetch_all(&k.db)
    .await?;
    Ok(rows
        .iter()
        .map(|r| {
            let id = r.get::<String, _>(0);
            let title = r.get::<Option<String>, _>(1).unwrap_or_default();
            json!({ "id": id, "title": if title.is_empty() { id.clone() } else { title }, "published": r.get::<bool, _>(2) })
        })
        .collect())
}

/// Removes a page the tenant added, in every language (draft and published).
pub async fn remove(k: &Kernel, c: &Caller, page: &str) -> Result<()> {
    c.require_manager()?;
    if !is_custom(page) {
        return Err(Error::bad("only a page you added can be removed"));
    }
    mosaikit_db::query("delete from core.tenant_pages where tenant_id = $1 and page = $2")
        .bind(c.tenant.tenant_id)
        .bind(page)
        .execute(&k.db)
        .await?;
    events::record(
        k,
        Some(c.tenant.tenant_id),
        Some(c.user.user_id),
        None,
        None,
        "tenant_page.remove",
        json!({ "page": page }),
    )
    .await;
    Ok(())
}

/// Drops the draft (`published = false`) or takes the published page down (`true`).
pub async fn discard(k: &Kernel, c: &Caller, page: &str, lang: &str, published: bool) -> Result<()> {
    c.require_manager()?;
    check_writable(page)?;
    let lang = check_lang(lang)?;
    let col = if published { "published" } else { "draft" };
    mosaikit_db::query(format!(
        "update core.tenant_pages set {col} = null, updated_at = now() where tenant_id = $1 and page = $2 and lang = $3"
    ))
    .bind(c.tenant.tenant_id)
    .bind(page)
    .bind(&lang)
    .execute(&k.db)
    .await?;
    mosaikit_db::query(
        "delete from core.tenant_pages where tenant_id = $1 and draft is null and published is null",
    )
    .bind(c.tenant.tenant_id)
    .execute(&k.db)
    .await?;
    if published {
        events::record(
            k,
            Some(c.tenant.tenant_id),
            Some(c.user.user_id),
            None,
            None,
            "tenant_page.unpublish",
            json!({ "page": page, "lang": lang }),
        )
        .await;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{clean, is_custom, pick_default};
    use serde_json::json;
    use std::collections::BTreeMap;

    #[test]
    fn the_default_of_the_language_wins_over_the_one_for_every_language() {
        let all = BTreeMap::from([(
            "home".to_string(),
            BTreeMap::from([("".to_string(), json!("all")), ("it".to_string(), json!("it"))]),
        )]);
        assert_eq!(pick_default(&all, "home", "it"), Some(json!("it")));
        assert_eq!(pick_default(&all, "home", "fr"), Some(json!("all")));
        assert_eq!(pick_default(&all, "home", ""), Some(json!("all")));
        assert_eq!(pick_default(&all, "login", "it"), None);
    }

    #[test]
    fn new_blocks_and_the_place_of_the_fixed_part_are_checked() {
        let page = json!({
            "options": { "intro": "hide", "title": "Hello" },
            "blocks": [
                { "type": "hero", "title": "Hi", "text": "x", "label": "Go", "href": "https://example.org", "tone": "accent" },
                { "type": "columns", "items": [{ "title": "a", "text": "b" }, { "title": "c", "text": "d", "label": "l", "href": "#/x" }] },
                { "type": "links", "title": "t", "items": [{ "label": "l", "href": "mailto:a@b.c" }] },
                { "type": "note", "text": "n", "tone": "warning" }
            ]
        });
        let c = clean("x-hello", &page).unwrap();
        assert_eq!(c["options"]["intro"], "hide");
        assert_eq!(c["options"]["title"], "Hello");
        assert_eq!(c["blocks"].as_array().unwrap().len(), 4);
        let with_catalog =
            json!({ "options": { "title": "Hello" }, "blocks": [{ "type": "slot", "slot": "catalog" }] });
        assert!(clean("x-hello", &with_catalog).is_err(), "the catalog belongs to the Home of the product");
        assert!(is_custom("x-a-1") && !is_custom("x-") && !is_custom("x-A") && !is_custom("home"));
        let panel = json!({ "options": { "panel": { "title": "T", "features": ["a", "", "b"], "tone": "soft" } }, "blocks": [] });
        let c = clean("login", &panel).unwrap();
        assert_eq!(c["options"]["panel"]["features"], json!(["a", "b"]));
        assert_eq!(c["options"]["panel"]["image"], "show");
        assert!(clean("login", &json!({ "options": { "panel": { "tone": "neon" } } })).is_err());
        assert!(clean(
            "login",
            &json!({ "options": { "panel": { "features": ["1", "2", "3", "4", "5"] } } })
        )
        .is_err());
        let two =
            json!({ "blocks": [{ "type": "slot", "slot": "form" }, { "type": "slot", "slot": "form" }] });
        assert!(clean("login", &two).is_err());
        let half = json!({ "blocks": [{ "type": "hero", "title": "x", "label": "Go" }] });
        assert!(clean("x-a", &half).is_err(), "a button needs its address");
        let plain =
            json!({ "blocks": [{ "type": "links", "items": [{ "label": "l", "href": "http://x.y" }] }] });
        assert!(clean("x-a", &plain).is_err(), "http is not allowed");
    }
}
