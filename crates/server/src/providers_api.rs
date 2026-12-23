//! REST API of the resource providers and of the references (docs/architecture.md, "Resource providers").

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use mosaikit_kernel::providers::{self, Ref};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::api::{ok, uuid};
use crate::auth::Tenant;
use crate::{ApiResult, AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/t/{t}/providers", get(list_providers))
        .route("/api/t/{t}/providers/{provider}/{kind}/items", get(items))
        .route("/api/t/{t}/providers/{provider}/{kind}/describe", get(describe))
        .route("/api/t/{t}/providers/{provider}/{kind}/open", get(open))
        .route("/api/t/{t}/providers/{provider}/{kind}/used-by", get(used_by))
        .route("/api/t/{t}/resources/{rid}/refs", get(refs).put(set_refs))
}

#[derive(Deserialize)]
struct Target {
    #[allow(dead_code)]
    t: String,
    provider: String,
    kind: String,
}

async fn list_providers(State(s): State<AppState>, Tenant(c): Tenant) -> ApiResult<Json<Value>> {
    Ok(Json(providers::providers(&s.k, &c).await?))
}

async fn items(
    State(s): State<AppState>,
    Tenant(c): Tenant,
    Path(p): Path<Target>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    let limit = q.get("limit").and_then(|l| l.parse().ok()).unwrap_or(50);
    let text = q.get("q").map(String::as_str).unwrap_or_default();
    Ok(Json(
        providers::list(&s.k, &c, &p.provider, &p.kind, text, limit, q.get("cursor").map(String::as_str))
            .await?,
    ))
}

fn id_of(q: &HashMap<String, String>) -> ApiResult<&str> {
    q.get("id")
        .map(String::as_str)
        .filter(|i| !i.is_empty())
        .ok_or_else(|| mosaikit_kernel::Error::bad("id is needed").into())
}

async fn describe(
    State(s): State<AppState>,
    Tenant(c): Tenant,
    Path(p): Path<Target>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    Ok(Json(providers::describe(&s.k, &c, &p.provider, &p.kind, id_of(&q)?).await?))
}

async fn open(
    State(s): State<AppState>,
    Tenant(c): Tenant,
    Path(p): Path<Target>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    Ok(Json(providers::open(&s.k, &c, &p.provider, &p.kind, id_of(&q)?).await?))
}

async fn used_by(
    State(s): State<AppState>,
    Tenant(c): Tenant,
    Path(p): Path<Target>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    Ok(Json(providers::used_by(&s.k, &c, &p.provider, &p.kind, id_of(&q)?).await?))
}

async fn refs(
    State(s): State<AppState>,
    Tenant(c): Tenant,
    Path((_t, rid)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!(providers::refs_of(&s.k, &c, uuid(&rid)?).await?)))
}

#[derive(Deserialize)]
struct RefsBody {
    refs: Vec<Ref>,
}

async fn set_refs(
    State(s): State<AppState>,
    Tenant(c): Tenant,
    Path((_t, rid)): Path<(String, String)>,
    Json(b): Json<RefsBody>,
) -> ApiResult<Json<Value>> {
    providers::set_refs(&s.k, &c, uuid(&rid)?, &b.refs).await?;
    Ok(ok())
}
