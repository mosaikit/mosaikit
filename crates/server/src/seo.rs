//! Pages for search engines and for people who follow a link (docs/architecture.md, "Public pages"): every public item has a
//! page drawn by the server at `/t/<tenant>/i/<id>` with a canonical address, Open Graph and JSON-LD, and every tenant has a
//! `sitemap.xml` and a `robots.txt`. `/t/<tenant>` leads to the Home of the tenant. When public access is off the answers
//! are 404 (never a hint that the tenant or the item exists).

use axum::extract::{Path, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use axum::Router;
use mosaikit_kernel::catalog::{self, CatalogQuery};
use mosaikit_kernel::{feed, tenancy};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::ClientIp;
use crate::pages::esc;
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/t/{t}", get(home))
        .route("/t/{t}/i/{id}", get(item_page))
        .route("/t/{t}/sitemap.xml", get(sitemap))
        .route("/t/{t}/robots.txt", get(robots))
}

fn not_found() -> Response {
    let mut r = (StatusCode::NOT_FOUND, "not found").into_response();
    r.headers_mut().insert("x-robots-tag", HeaderValue::from_static("noindex"));
    r
}

fn app(s: &AppState) -> String {
    s.k.cfg.app_url.trim_end_matches('/').to_string()
}

/// The address of the shell: the one of the app, and `/app` when a landing page of the brand holds `/`.
fn shell(s: &AppState) -> String {
    if s.k.brand.landing.is_some() {
        format!("{}/app", app(s))
    } else {
        app(s)
    }
}

/// A visitor is counted like on the API; `None` when the limit is reached.
async fn admitted(s: &AppState, ip: &str) -> Option<Response> {
    s.visitors.admit(ip, s.k.cfg.visitor_rate_per_minute).err().map(|wait| {
        let mut r = (StatusCode::TOO_MANY_REQUESTS, "too many requests").into_response();
        if let Ok(v) = HeaderValue::from_str(&wait.to_string()) {
            r.headers_mut().insert(header::RETRY_AFTER, v);
        }
        r
    })
}

async fn home(State(s): State<AppState>, Path(t): Path<String>) -> Response {
    Redirect::temporary(&format!("{}/#/t/{}", shell(&s), t)).into_response()
}

async fn item_page(
    State(s): State<AppState>,
    Path((t, id)): Path<(String, String)>,
    ClientIp(ip): ClientIp,
) -> Response {
    let Ok(rid) = id.parse::<Uuid>() else { return not_found() };
    let Ok(anon) = tenancy::anonymous(&s.k, &t).await else { return not_found() };
    if let Some(r) = admitted(&s, &ip).await {
        return r;
    }
    let Ok(Some(item)) = feed::item(&s.k, &anon, rid).await else { return not_found() };
    let base = app(&s);
    let canonical = format!("{base}/t/{}/i/{rid}", anon.tenant.slug);
    let inapp = format!("{}/#/t/{}/item/{rid}", shell(&s), anon.tenant.slug);
    let html = render(&s.k.brand.name, &anon.tenant.name, &item, &canonical, &inapp, &base);
    let mut r = html.into_response();
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=300"));
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; style-src 'unsafe-inline'; img-src 'self' data:; base-uri 'none'; form-action 'none'"),
    );
    r
}

fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(text).collect::<Vec<_>>().join(", "),
        Value::Null => String::new(),
        o => o.to_string(),
    }
}

fn render(brand: &str, tenant: &str, item: &Value, canonical: &str, inapp: &str, base: &str) -> String {
    let title = item["title"].as_str().unwrap_or("");
    let sheet = &item["sheet"];
    let description = text(&sheet["description"]);
    let keywords = text(&sheet["keywords"]);
    let licence = text(&sheet["licence"]);
    let mut ld = json!({
        "@context": "https://schema.org", "@type": "Dataset", "name": title, "url": canonical,
        "identifier": item["id"], "dateCreated": item["created_at"], "dateModified": item["updated_at"],
        "publisher": { "@type": "Organization", "name": tenant },
    });
    if !description.is_empty() {
        ld["description"] = json!(description);
    }
    if !keywords.is_empty() {
        ld["keywords"] = sheet["keywords"].clone();
    }
    if !licence.is_empty() {
        ld["license"] = json!(licence);
    }
    // inside a <script> block no `<` may appear (it could close it)
    let ld = ld.to_string().replace('<', "\\u003c");
    let mut rows = String::new();
    for (label, key) in [
        ("Description", "description"),
        ("Keywords", "keywords"),
        ("Licence", "licence"),
        ("Language", "language"),
        ("Contact", "contact_name"),
    ] {
        let v = text(&sheet[key]);
        if !v.is_empty() {
            rows.push_str(&format!("<tr><th>{label}</th><td>{}</td></tr>", esc(&v)));
        }
    }
    let og_desc = if description.is_empty() { format!("{title} · {tenant}") } else { description.clone() };
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>{t} · {tn}</title><meta name=\"robots\" content=\"index,follow\">\
         <link rel=\"canonical\" href=\"{c}\">\
         <meta name=\"description\" content=\"{d}\">\
         <meta property=\"og:type\" content=\"website\"><meta property=\"og:site_name\" content=\"{b}\">\
         <meta property=\"og:title\" content=\"{t}\"><meta property=\"og:description\" content=\"{d}\">\
         <meta property=\"og:url\" content=\"{c}\"><meta property=\"og:image\" content=\"{base}/social.png\">\
         <meta name=\"twitter:card\" content=\"summary\">\
         <script type=\"application/ld+json\">{ld}</script>\
         <style>body{{margin:0;font:16px/1.5 system-ui,sans-serif;background:#f6f4ef;color:#1d1b17}}\
         @media(prefers-color-scheme:dark){{body{{background:#0b0c0f;color:#ece7db}}}}\
         main{{max-width:760px;margin:0 auto;padding:32px 16px}}h1{{margin:0 0 4px}}\
         .sub{{opacity:.7;font-size:14px;margin-bottom:20px}}table{{width:100%;border-collapse:collapse}}\
         th,td{{text-align:left;padding:8px 10px;border-bottom:1px solid #8884;vertical-align:top}}th{{width:28%;opacity:.7}}\
         a.open{{display:inline-block;margin-top:20px;padding:9px 16px;border-radius:8px;background:#b9781a;color:#fff;text-decoration:none;font-weight:600}}</style>\
         </head><body><main><h1>{t}</h1><div class=\"sub\">{tn} · {b}</div>\
         <table>{rows}</table><a class=\"open\" href=\"{app}\">Open in {b}</a></main></body></html>",
        t = esc(title),
        tn = esc(tenant),
        b = esc(brand),
        c = esc(canonical),
        d = esc(&og_desc),
        app = esc(inapp),
    )
}

async fn sitemap(State(s): State<AppState>, Path(t): Path<String>, ClientIp(ip): ClientIp) -> Response {
    let Ok(anon) = tenancy::anonymous(&s.k, &t).await else { return not_found() };
    if let Some(r) = admitted(&s, &ip).await {
        return r;
    }
    let q = CatalogQuery { deep: true, sort: "title".into(), limit: 50_000, ..Default::default() };
    let Ok(all) = catalog::catalog(&s.k, &anon, &q).await else { return not_found() };
    let base = app(&s);
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    for i in all.items.iter().take(50_000) {
        xml.push_str(&format!(
            "<url><loc>{base}/t/{}/i/{}</loc><lastmod>{}</lastmod></url>\n",
            esc(&anon.tenant.slug),
            i.id,
            i.updated_at.format("%Y-%m-%d")
        ));
    }
    xml.push_str("</urlset>\n");
    let mut r = xml.into_response();
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/xml; charset=utf-8"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=300"));
    r
}

async fn robots(State(s): State<AppState>, Path(t): Path<String>) -> Response {
    let body = match tenancy::anonymous(&s.k, &t).await {
        Ok(a) => format!(
            "User-agent: *\nAllow: /t/{slug}/i/\nSitemap: {}/t/{slug}/sitemap.xml\n",
            app(&s),
            slug = a.tenant.slug
        ),
        Err(_) => "User-agent: *\nDisallow: /\n".to_string(),
    };
    let mut r = body.into_response();
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/plain; charset=utf-8"));
    r
}
