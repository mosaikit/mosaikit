//! REST API of the service keys, the public feed and the events (docs/architecture.md, "Feed and events"): the Tenant
//! Manager makes and revokes keys; a machine with a key reads `/api/feed/<tenant>/items` and `/changes`.

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap};
use axum::routing::{delete, get};
use axum::{Json, Router};
use mosaikit_kernel::feed;
use mosaikit_kernel::Error;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::api::uuid;
use crate::auth::Tenant;
use crate::{ApiResult, AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/t/{t}/manage/service-keys", get(list).post(create))
        .route("/api/t/{t}/manage/service-keys/{id}", delete(revoke))
        .route("/api/feed/{t}/items", get(items))
        .route("/api/feed/{t}/changes", get(changes))
}

async fn list(State(s): State<AppState>, Tenant(c): Tenant) -> ApiResult<Json<Value>> {
    Ok(Json(json!(feed::list_keys(&s.k, &c).await?)))
}

#[derive(Deserialize)]
struct NewKey {
    name: String,
    #[serde(default)]
    webhook_url: Option<String>,
}

/// The secret of the key is in the answer once (`secret`), never again.
async fn create(
    State(s): State<AppState>,
    Tenant(c): Tenant,
    Json(r): Json<NewKey>,
) -> ApiResult<Json<Value>> {
    let (info, secret) = feed::create_key(&s.k, &c, &r.name, r.webhook_url.as_deref()).await?;
    Ok(Json(json!({ "key": info, "secret": secret })))
}

async fn revoke(
    State(s): State<AppState>,
    Tenant(c): Tenant,
    Path((_t, id)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    feed::revoke_key(&s.k, &c, uuid(&id)?).await?;
    Ok(crate::api::ok())
}

/// The tenant of the key in `Authorization: Bearer`, which must be the one of the address.
async fn tenant_of(s: &AppState, h: &HeaderMap, slug: &str) -> ApiResult<uuid::Uuid> {
    let token = h
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .ok_or_else(|| Error::unauthorized("a service key is needed"))?;
    let (_key, tenant) = feed::authenticate(&s.k, token).await?;
    let slug_of: Option<String> = mosaikit_db::query_scalar("select slug from core.tenants where id = $1")
        .bind(tenant)
        .fetch_optional(&s.k.db)
        .await
        .map_err(Error::from)?;
    if slug_of.as_deref() != Some(slug) {
        // the same answer as a wrong key: the key does not say which tenants exist
        return Err(Error::unauthorized("the service key is not valid").into());
    }
    Ok(tenant)
}

#[derive(Deserialize)]
struct ItemsQuery {
    #[serde(default)]
    offset: Option<i64>,
    #[serde(default)]
    limit: Option<i64>,
}

async fn items(
    State(s): State<AppState>,
    Path(t): Path<String>,
    h: HeaderMap,
    Query(q): Query<ItemsQuery>,
) -> ApiResult<Json<Value>> {
    let tenant = tenant_of(&s, &h, &t).await?;
    Ok(Json(feed::snapshot(&s.k, tenant, q.offset.unwrap_or(0), q.limit.unwrap_or(100)).await?))
}

#[derive(Deserialize)]
struct ChangesQuery {
    #[serde(default)]
    cursor: Option<i64>,
    #[serde(default)]
    limit: Option<i64>,
}

async fn changes(
    State(s): State<AppState>,
    Path(t): Path<String>,
    h: HeaderMap,
    Query(q): Query<ChangesQuery>,
) -> ApiResult<Json<Value>> {
    let tenant = tenant_of(&s, &h, &t).await?;
    Ok(Json(feed::changes(&s.k, tenant, q.cursor.unwrap_or(0), q.limit.unwrap_or(100)).await?))
}
