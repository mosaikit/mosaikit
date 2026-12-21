//! Public access over HTTP (real routers): a visitor reads what is published and nothing else. Run with
//! `MOSAIKIT_TEST_BACKEND=sqlite` for SQLite.

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use mosaikit_kernel::testing::{start, PASSWORD};
use serde_json::{json, Value};
use tower::ServiceExt;

struct Session {
    cookie: String,
    csrf: String,
}

async fn call(
    app: &Router,
    s: Option<&Session>,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut b = Request::builder().method(method).uri(path);
    if let Some(s) = s {
        b = b.header(header::COOKIE, &s.cookie).header("x-csrf-token", &s.csrf);
    }
    let req = match body {
        Some(v) => {
            b.header(header::CONTENT_TYPE, "application/json").body(Body::from(v.to_string())).unwrap()
        }
        None => b.body(Body::empty()).unwrap(),
    };
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn sign_in(app: &Router, user: &str) -> Session {
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "tenant": "alfa", "username": user, "password": PASSWORD }).to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let set = res.headers().get(header::SET_COOKIE).unwrap().to_str().unwrap().to_string();
    let cookie = set.split(';').next().unwrap().to_string();
    let b = res.into_body().collect().await.unwrap().to_bytes();
    let v: Value = serde_json::from_slice(&b).unwrap();
    Session { cookie, csrf: v["csrf"].as_str().unwrap().to_string() }
}

#[tokio::test]
async fn a_visitor_reads_what_is_published_and_nothing_else() {
    let t = start().await;
    t.install("notes").await;
    let g = t.tenant("alfa").await;
    let _anna = t.member(&g, "anna").await;
    let app = mosaikit_server::app_router(t.k.clone());
    let mgr = sign_in(&app, "alfa-manager").await;
    let anna = sign_in(&app, "anna").await;
    let get = |p: &'static str| call(&app, None, Method::GET, p, None);

    // off by default: the tenant does not let anybody in, and the sign-in page does not offer it
    assert_eq!(get("/api/t/alfa/context").await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(get("/api/t/alfa/catalog").await.0, StatusCode::UNAUTHORIZED);
    let (_, tenants) = call(&app, None, Method::GET, "/api/auth/tenants", None).await;
    assert_eq!(tenants[0]["public"], false);

    // the Tenant Manager turns it on
    let (st, mut settings) = call(&app, Some(&mgr), Method::GET, "/api/t/alfa/manage/settings", None).await;
    assert_eq!(st, StatusCode::OK);
    settings["public_access_enabled"] = json!(true);
    let (st, _) = call(&app, Some(&mgr), Method::PUT, "/api/t/alfa/manage/settings", Some(settings)).await;
    assert_eq!(st, StatusCode::OK);
    let (_, tenants) = call(&app, None, Method::GET, "/api/auth/tenants", None).await;
    assert_eq!(tenants[0]["public"], true);

    // anna writes two notes and publishes one
    let mut ids = vec![];
    for title in ["open", "closed"] {
        let (st, r) = call(
            &app,
            Some(&anna),
            Method::POST,
            "/api/t/alfa/p/com.mosaikit.notes/r/notes",
            Some(json!({ "values": { "title": title } })),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED, "{r}");
        ids.push(r["id"].as_str().unwrap().to_string());
    }
    let url = |id: &str| format!("/api/t/alfa/resources/{id}/public");
    let (st, r) = call(&app, Some(&anna), Method::GET, &url(&ids[0]), None).await;
    assert_eq!((st, &r["published"], &r["can_publish"]), (StatusCode::OK, &json!(false), &json!(true)));
    let (st, _) = call(&app, Some(&anna), Method::PUT, &url(&ids[0]), None).await;
    assert_eq!(st, StatusCode::OK);

    // the visitor: same shell data, with the apps that declare `public_read`, and only the published item
    let (st, ctx) = get("/api/t/alfa/context").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(ctx["anonymous"], true);
    let apps: Vec<&str> =
        ctx["plugins"].as_array().unwrap().iter().map(|p| p["id"].as_str().unwrap()).collect();
    assert_eq!(apps, ["com.mosaikit.notes"]);
    let (_, cat) = get("/api/t/alfa/catalog").await;
    assert_eq!((cat["total"].as_i64(), cat["items"][0]["title"].as_str()), (Some(1), Some("open")));
    let (st, row) =
        call(&app, None, Method::GET, &format!("/api/t/alfa/p/com.mosaikit.notes/r/notes/{}", ids[0]), None)
            .await;
    assert_eq!((st, row["values"]["title"].as_str()), (StatusCode::OK, Some("open")));
    let (st, _) =
        call(&app, None, Method::GET, &format!("/api/t/alfa/p/com.mosaikit.notes/r/notes/{}", ids[1]), None)
            .await;
    assert_ne!(st, StatusCode::OK, "the private note stays private");
    let (_, list) = get("/api/t/alfa/p/com.mosaikit.notes/r/notes").await;
    assert_eq!(list["rows"].as_array().unwrap().len(), 1);

    // ... and everything else stays closed to him
    for (m, p) in [
        (Method::GET, "/api/t/alfa/overview"),
        (Method::GET, "/api/t/alfa/manage/members"),
        (Method::GET, "/api/t/alfa/manage/public"),
        (Method::GET, "/api/session"),
        (Method::GET, "/api/me/notifications"),
        (Method::GET, "/api/t/alfa/directory"),
        (Method::PUT, "/api/t/alfa/prefs"),
        (Method::POST, "/api/t/alfa/p/com.mosaikit.notes/r/notes"),
    ] {
        let (st, _) = call(&app, None, m.clone(), p, Some(json!({}))).await;
        assert_eq!(st, StatusCode::UNAUTHORIZED, "{m} {p}");
    }
    let (st, _) = call(&app, None, Method::PUT, &url(&ids[1]), None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    // the Tenant Manager sees the published item and withdraws it as an exception
    let (st, page) = call(&app, Some(&mgr), Method::GET, "/api/t/alfa/manage/public", None).await;
    assert_eq!((st, page["total"].as_i64()), (StatusCode::OK, Some(1)));
    let (st, _) =
        call(&app, Some(&mgr), Method::DELETE, &url(&ids[0]), Some(json!({ "reason": "data" }))).await;
    assert_eq!(st, StatusCode::OK);
    let (_, cat) = get("/api/t/alfa/catalog").await;
    assert_eq!(cat["total"], 0);
}
