//! REST API of the pages a tenant composes with blocks (sign-in page and Home): the public read, and the editor of the Tenant Manager.

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use mosaikit_kernel::tenant_pages;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::api::ok;
use crate::auth::{ClientIp, MaybeTenant, Tenant};
use crate::{ApiResult, AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/auth/tenants/{slug}/page/login", get(login_page))
        .route("/api/t/{t}/page/home", get(home_page))
        .route("/api/t/{t}/manage/pages/{page}", get(editor).put(save).delete(discard))
        .route("/api/t/{t}/manage/pages/{page}/publish", axum::routing::post(publish))
}

fn lang(q: &HashMap<String, String>) -> &str {
    q.get("lang").map(String::as_str).unwrap_or_default()
}

/// The published sign-in page of a tenant (public: it is shown before signing in).
async fn login_page(
    State(s): State<AppState>,
    Path(slug): Path<String>,
    Query(q): Query<HashMap<String, String>>,
    ClientIp(ip): ClientIp,
) -> ApiResult<Json<Value>> {
    if let Err(wait) = crate::visitors::admit(&ip, s.k.cfg.visitor_rate_per_minute) {
        return Err(mosaikit_kernel::Error::new(
            mosaikit_kernel::Kind::TooMany,
            format!("too many requests: try again in {wait} seconds"),
        )
        .into());
    }
    let id: Option<Uuid> = mosaikit_db::query_scalar(
        "select id from core.tenants where slug = $1 and status = 'active' and not is_system",
    )
    .bind(slug.to_lowercase())
    .fetch_optional(&s.k.db)
    .await
    .map_err(mosaikit_kernel::Error::from)?;
    let page = match id {
        Some(id) => tenant_pages::published(&s.k, id, "login", lang(&q)).await?,
        None => None,
    };
    Ok(Json(json!({ "page": page })))
}

async fn home_page(
    State(s): State<AppState>,
    MaybeTenant(c): MaybeTenant,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "page": tenant_pages::published(&s.k, c.tenant.tenant_id, "home", lang(&q)).await? })))
}

async fn editor(
    State(s): State<AppState>,
    Tenant(c): Tenant,
    Path((_t, page)): Path<(String, String)>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    Ok(Json(tenant_pages::editor(&s.k, &c, &page, lang(&q)).await?))
}

async fn save(
    State(s): State<AppState>,
    Tenant(c): Tenant,
    Path((_t, page)): Path<(String, String)>,
    Query(q): Query<HashMap<String, String>>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    Ok(Json(tenant_pages::save_draft(&s.k, &c, &page, lang(&q), &body).await?))
}

async fn publish(
    State(s): State<AppState>,
    Tenant(c): Tenant,
    Path((_t, page)): Path<(String, String)>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    tenant_pages::publish(&s.k, &c, &page, lang(&q)).await?;
    Ok(ok())
}

async fn discard(
    State(s): State<AppState>,
    Tenant(c): Tenant,
    Path((_t, page)): Path<(String, String)>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    tenant_pages::discard(&s.k, &c, &page, lang(&q), q.contains_key("published")).await?;
    Ok(ok())
}
