//! HTTP server of Mosaikit.
//!
//! Two listeners, two origins (see `docs/architecture.md` §9):
//! - **app** (`bind`): host UI and API, `HttpOnly` session cookie, CSRF;
//! - **untrusted** (`untrusted_bind`): UI of the plugins, contents uploaded by the
//!   users (always with CSP `sandbox`), public links.

pub mod admin;
pub(crate) mod api;
mod assistant_api;
mod auth;
mod comments_api;
mod dev_api;
pub mod fake_idp;
mod feed_api;
mod history_api;
mod oauth_mcp_api;
mod oidc_api;
mod ops_api;
mod pages;
mod pages_api;
mod people_api;
mod plugins_api;
mod providers_api;
mod qa_api;
mod quotas_api;
mod realtime_api;
mod run_api;
mod schedule_api;
mod seo;
mod shell_api;
mod ui;
mod untrusted;
pub mod visitors;

use std::sync::Arc;

use axum::http::{header, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Router;
use mosaikit_kernel::{Kernel, Kind};

pub use auth::SESSION_COOKIE;

#[derive(Clone)]
pub struct AppState {
    pub k: Arc<Kernel>,
    /// the count of the requests of the visitors (one per running app, not per process)
    pub visitors: Arc<visitors::Visitors>,
}

/// HTTP error with a JSON body `{"error": "...", "code": "..."}`: the code is stable, the message is not.
#[derive(Debug)]
pub struct ApiError(pub mosaikit_kernel::Error);

impl From<mosaikit_kernel::Error> for ApiError {
    fn from(e: mosaikit_kernel::Error) -> ApiError {
        ApiError(e)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self.0.kind {
            Kind::BadRequest => StatusCode::BAD_REQUEST,
            Kind::Unauthorized => StatusCode::UNAUTHORIZED,
            Kind::Forbidden => StatusCode::FORBIDDEN,
            Kind::NotFound => StatusCode::NOT_FOUND,
            Kind::Conflict => StatusCode::CONFLICT,
            Kind::TooMany => StatusCode::TOO_MANY_REQUESTS,
            Kind::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let mut body = serde_json::json!({ "error": self.0.message, "code": self.0.code() });
        if let Some(c) = &self.0.plugin_code {
            body["plugin_code"] = serde_json::json!(c);
        }
        if let Some(d) = &self.0.data {
            body["data"] = (**d).clone();
        }
        let mut res = (status, axum::Json(body)).into_response();
        if matches!(self.0.kind, Kind::TooMany) {
            res.headers_mut()
                .insert(axum::http::header::RETRY_AFTER, axum::http::HeaderValue::from_static("60"));
        }
        res
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

pub fn bad(m: impl Into<String>) -> ApiError {
    ApiError(mosaikit_kernel::Error::bad(m))
}

/// Headers common to every response.
async fn common_headers(req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    let mut res = next.run(req).await;
    let h = res.headers_mut();
    h.entry(header::X_CONTENT_TYPE_OPTIONS).or_insert(HeaderValue::from_static("nosniff"));
    h.entry(header::REFERRER_POLICY).or_insert(HeaderValue::from_static("same-origin"));
    h.entry(HeaderName::from_static("cross-origin-resource-policy"))
        .or_insert(HeaderValue::from_static("same-site"));
    res
}

/// The address and the browser of the request go with the events it records (the Log shows them).
async fn request_info(
    axum::extract::State(s): axum::extract::State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let h = req.headers();
    let forwarded =
        s.k.cfg
            .trust_proxy
            .then(|| h.get("x-forwarded-for").and_then(|v| v.to_str().ok()).and_then(auth::forwarded_client))
            .flatten();
    let ip = forwarded.or_else(|| {
        req.extensions()
            .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
            .map(|c| c.0.ip().to_string())
    });
    let agent = h.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).map(str::to_string);
    mosaikit_kernel::events::with_request(mosaikit_kernel::events::RequestInfo { ip, agent }, next.run(req))
        .await
}

/// Counts the requests for the Monitoring pages (time, outcome and tenant of `/api/t/<slug>/...`); the
/// live streams, which stay open, are left out.
async fn measure(
    axum::extract::State(s): axum::extract::State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let path = req.uri().path();
    if path.ends_with("/stream") {
        return next.run(req).await;
    }
    let tenant = path.split_once("/api/t/").and_then(|(_, r)| r.split('/').next()).map(str::to_owned);
    let start = std::time::Instant::now();
    let res = next.run(req).await;
    s.k.ops.metrics.record(start.elapsed().as_secs_f64() * 1000.0, res.status().as_u16(), tenant.as_deref());
    res
}

/// Public links and contents are closed during maintenance.
/// With a wildcard `plugin_url` every plugin UI has a host of its own: the UI of a plugin is served
/// only on its host, contents and public links only on the public host. A page of one plugin then
/// cannot frame and script the UI of another one, nor read its storage (same-origin policy).
async fn host_gate(
    axum::extract::State(s): axum::extract::State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let host = req.headers().get(header::HOST).and_then(|h| h.to_str().ok());
    let plugin = req.uri().path().strip_prefix("/ui/").and_then(|r| r.split('/').next());
    if !s.k.cfg.untrusted_host_ok(host, plugin) {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }
    next.run(req).await
}

async fn maintenance_gate(
    axum::extract::State(s): axum::extract::State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let path = req.uri().path();
    if path.starts_with("/p/") || path.starts_with("/c/") {
        if let Err(e) = mosaikit_kernel::ops::maintenance::check(&s.k, None).await {
            let page = format!(
                "<!doctype html><meta charset=\"utf-8\"><title>Maintenance</title><p>{}</p>",
                e.message.replace('<', "&lt;")
            );
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
                page,
            )
                .into_response();
        }
    }
    next.run(req).await
}

/// Router of the app origin (API + host UI), under the base path of `url`.
pub fn app_router(k: Arc<Kernel>) -> Router {
    let base = k.cfg.base_path.clone();
    let state = AppState { k, visitors: Arc::default() };
    let mut r = api::router()
        .merge(oidc_api::router())
        .merge(run_api::router())
        .merge(realtime_api::router())
        .merge(schedule_api::router())
        .merge(comments_api::router())
        .merge(seo::router())
        .merge(providers_api::router())
        .merge(pages_api::router());
    // the routes of the developer profile exist only while it is on: a normal server has none of them
    if state.k.cfg.developer_profile {
        r = r.merge(dev_api::router());
    }
    let r = r
        .merge(ui::router())
        .layer(axum::middleware::from_fn_with_state(state.clone(), request_info))
        .layer(axum::middleware::from_fn_with_state(state.clone(), measure))
        .with_state(state);
    under_base(&base, r).layer(axum::middleware::from_fn(common_headers))
}

/// Router of the untrusted origin (UI of the plugins, contents, public links),
/// under the base path of `plugin_url`.
pub fn untrusted_router(k: Arc<Kernel>) -> Router {
    let base = k.cfg.plugin_base_path.clone();
    let state = AppState { k, visitors: Arc::default() };
    let r = untrusted::router()
        .layer(axum::middleware::from_fn_with_state(state.clone(), request_info))
        .layer(axum::middleware::from_fn_with_state(state.clone(), maintenance_gate))
        .layer(axum::middleware::from_fn_with_state(state.clone(), host_gate))
        .layer(axum::middleware::from_fn_with_state(state.clone(), measure));
    under_base(&base, r.with_state(state)).layer(axum::middleware::from_fn(common_headers))
}

/// Mounts `r` under `base` ("" = root): removes the prefix from the path before
/// passing the request to `r`. `<base>` without trailing `/` redirects to `<base>/`
/// (the UI uses relative paths), the rest outside `base` is 404.
fn under_base(base: &str, r: Router) -> Router {
    if base.is_empty() {
        return r;
    }
    let base = base.to_string();
    Router::new().fallback(move |mut req: axum::extract::Request| {
        let (base, r) = (base.clone(), r.clone());
        async move {
            let path = req.uri().path();
            if path == base {
                return axum::response::Redirect::permanent(&format!("{base}/")).into_response();
            }
            let Some(rest) = path.strip_prefix(base.as_str()).filter(|r| r.starts_with('/')) else {
                return (StatusCode::NOT_FOUND, "not found").into_response();
            };
            let pq = match req.uri().query() {
                Some(q) => format!("{rest}?{q}"),
                None => rest.to_string(),
            };
            match pq.parse() {
                Ok(uri) => *req.uri_mut() = uri,
                Err(_) => return StatusCode::BAD_REQUEST.into_response(),
            }
            match tower::ServiceExt::oneshot(r, req).await {
                Ok(res) => res,
                Err(e) => match e {},
            }
        }
    })
}

/// The two listeners (app and untrusted), with a clear error if a port is taken.
pub struct Listeners {
    app: tokio::net::TcpListener,
    untrusted: tokio::net::TcpListener,
}

pub async fn bind(k: &Kernel) -> std::io::Result<Listeners> {
    let bind = |addr: String| async move {
        tokio::net::TcpListener::bind(&addr).await.map_err(|e| {
            std::io::Error::new(
                e.kind(),
                format!("cannot listen on {addr} ({e}): port taken? change the port of url (or listen/plugin_listen) in the configuration file"),
            )
        })
    };
    let app = bind(k.cfg.bind.clone()).await?;
    let untrusted = bind(k.cfg.untrusted_bind.clone()).await?;
    tracing::info!("app: {} (listening on {})", k.cfg.app_url, k.cfg.bind);
    tracing::info!("plugins and contents: {} (listening on {})", k.cfg.plugin_url, k.cfg.untrusted_bind);
    Ok(Listeners { app, untrusted })
}

/// Starts the two listeners and waits for Ctrl+C.
pub async fn serve(k: Arc<Kernel>) -> std::io::Result<()> {
    let l = bind(&k).await?;
    serve_until(k, l, async {
        let _ = tokio::signal::ctrl_c().await;
    })
    .await
}

/// Serves until `shutdown` completes, then closes the connections in an orderly way.
pub async fn serve_until(
    k: Arc<Kernel>,
    l: Listeners,
    shutdown: impl std::future::Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    let Listeners { app, untrusted } = l;
    let (tx, rx) = tokio::sync::watch::channel(false);
    let mut rx2 = rx.clone();
    let mut rx3 = rx.clone();
    let mut rx1 = rx;
    let a =
        axum::serve(app, app_router(k.clone()).into_make_service_with_connect_info::<std::net::SocketAddr>())
            .with_graceful_shutdown(async move {
                let _ = rx1.changed().await;
            });
    let u = axum::serve(
        untrusted,
        untrusted_router(k.clone()).into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        let _ = rx2.changed().await;
    });
    let stopper = async move {
        shutdown.await;
        tracing::info!("shutting down...");
        let _ = tx.send(true);
    };
    let run = async move {
        let (ra, ru, _) = tokio::join!(a, u, stopper);
        ra?;
        ru?;
        Ok(())
    };
    // The graceful stop waits for the open connections (a signed-in page keeps an event stream or a
    // websocket open for good): after the grace period the rest is closed and the caller goes on.
    let deadline = async move {
        let _ = rx3.changed().await;
        tokio::time::sleep(SHUTDOWN_GRACE).await;
    };
    tokio::select! {
        r = run => r,
        () = deadline => {
            tracing::warn!("connections still open {} s after the stop: closed", SHUTDOWN_GRACE.as_secs());
            Ok(())
        }
    }
}

/// How long the servers wait for the open connections to end once they are asked to stop.
pub const SHUTDOWN_GRACE: std::time::Duration = std::time::Duration::from_secs(8);

/// Names of the configuration file for an executable: `<name>.toml` (a product renames the executable of the
/// base: `acme.exe` reads `acme.toml`) and, for the installations made before, `mosaikit.toml`.
pub fn config_file_names(exe_stem: &str) -> Vec<String> {
    let mut v = Vec::new();
    if !matches!(exe_stem, "" | "mosaikit" | "mosaikit-server") {
        v.push(format!("{exe_stem}.toml"));
    }
    v.push("mosaikit.toml".to_string());
    v
}

/// Configuration file: `--config`, `MOSAIKIT_CONFIG`, then `<executable>.toml` or `mosaikit.toml` next to
/// the executable or in the current folder. It also returns the base folder for the
/// relative paths when the file is missing (the one of the executable).
pub fn config_path(cli: Option<std::path::PathBuf>) -> (Option<std::path::PathBuf>, std::path::PathBuf) {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| ".".into());
    if let Some(p) = cli.or_else(|| std::env::var_os("MOSAIKIT_CONFIG").map(std::path::PathBuf::from)) {
        return (Some(p), exe_dir);
    }
    let stem = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().to_string()))
        .unwrap_or_default();
    for dir in [exe_dir.clone(), std::env::current_dir().unwrap_or_else(|_| ".".into())] {
        for name in config_file_names(&stem) {
            let p = dir.join(name);
            if p.is_file() {
                return (Some(p), exe_dir);
            }
        }
    }
    (None, exe_dir)
}

/// Opens a URL (or a file) with the default program of the system.
pub fn open_browser(url: &str) {
    let r = if cfg!(windows) {
        // explorer opens no console: no cmd window flashing
        std::process::Command::new("explorer").arg(url).spawn()
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open").arg(url).spawn()
    } else {
        std::process::Command::new("xdg-open").arg(url).spawn()
    };
    if let Err(e) = r {
        tracing::warn!("{url} not opened: {e}");
    }
}

#[cfg(test)]
mod config_name_tests {
    use super::config_file_names;

    #[test]
    fn a_product_reads_its_own_file_first_and_the_old_name_after() {
        assert_eq!(config_file_names("acme"), ["acme.toml", "mosaikit.toml"]);
        assert_eq!(config_file_names("mosaikit"), ["mosaikit.toml"]);
        assert_eq!(config_file_names("mosaikit-server"), ["mosaikit.toml"]);
        assert_eq!(config_file_names(""), ["mosaikit.toml"]);
    }
}
