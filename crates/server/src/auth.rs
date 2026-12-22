//! Session from an `HttpOnly` cookie, CSRF, tenant of the request, IP of the client.

use std::net::SocketAddr;

use axum::extract::{ConnectInfo, FromRef, FromRequestParts, Path};
use axum::http::request::Parts;
use axum::http::{header, HeaderValue, Method};
use mosaikit_kernel::{identity, tenancy, Caller, Error, Kind, SessionUser};

use crate::{ApiError, AppState};

pub const SESSION_COOKIE: &str = "msk_session";
pub const CSRF_HEADER: &str = "x-csrf-token";

impl FromRef<AppState> for std::sync::Arc<mosaikit_kernel::Kernel> {
    fn from_ref(s: &AppState) -> Self {
        s.k.clone()
    }
}

pub fn cookie(parts: &Parts, name: &str) -> Option<String> {
    parts
        .headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.to_string())
}

/// `Set-Cookie` of the session, token and lifetime in seconds (empty + expired for the logout).
pub fn session_cookie(state: &AppState, token: Option<(&str, i64)>) -> HeaderValue {
    let secure = if state.k.cfg.cookie_secure() { "; Secure" } else { "" };
    let path = format!("{}/", state.k.cfg.base_path);
    let v = match token {
        Some((t, max_age)) => {
            format!("{SESSION_COOKIE}={t}; HttpOnly; SameSite=Strict; Path={path}; Max-Age={max_age}{secure}")
        }
        None => format!("{SESSION_COOKIE}=; HttpOnly; SameSite=Strict; Path={path}; Max-Age=0{secure}"),
    };
    HeaderValue::from_str(&v).expect("valid cookie")
}

fn mutating(m: &Method) -> bool {
    !matches!(*m, Method::GET | Method::HEAD | Method::OPTIONS)
}

/// Authenticated user. For the methods that change data it requires `X-CSRF-Token`.
pub struct Auth(pub SessionUser);

impl FromRequestParts<AppState> for Auth {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let token =
            cookie(parts, SESSION_COOKIE).ok_or_else(|| ApiError(Error::unauthorized("sign-in required")))?;
        let user = identity::session(&state.k, &token)
            .await?
            .ok_or_else(|| ApiError(Error::unauthorized("session expired: sign in again")))?;
        if mutating(&parts.method) {
            let sent = parts.headers.get(CSRF_HEADER).and_then(|v| v.to_str().ok()).unwrap_or_default();
            if sent.is_empty() || sent != user.csrf {
                return Err(ApiError(Error::forbidden("missing or invalid CSRF token")));
            }
        }
        // during maintenance only the Administrators work; signing out stays possible
        if !parts.uri.path().contains("/api/auth/") {
            mosaikit_kernel::ops::maintenance::check(&state.k, Some(&user)).await?;
        }
        Ok(Auth(user))
    }
}

/// Session waiting for the second factor (sign-in of the Administrators). It always
/// requires `X-CSRF-Token` (received with the response to the sign-in).
pub struct Pending(pub identity::PendingLogin);

impl FromRequestParts<AppState> for Pending {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let token =
            cookie(parts, SESSION_COOKIE).ok_or_else(|| ApiError(Error::unauthorized("sign-in required")))?;
        let p = identity::pending_session(&state.k, &token).await?.ok_or_else(|| {
            ApiError(Error::unauthorized("sign-in expired: enter username and password again"))
        })?;
        let sent = parts.headers.get(CSRF_HEADER).and_then(|v| v.to_str().ok()).unwrap_or_default();
        if sent.is_empty() || sent != p.csrf {
            return Err(ApiError(Error::forbidden("missing or invalid CSRF token")));
        }
        Ok(Pending(p))
    }
}

/// User + active tenant (`/api/t/{tenant}/...`), membership checked.
pub struct Tenant(pub Caller);

impl FromRequestParts<AppState> for Tenant {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let Auth(user) = Auth::from_request_parts(parts, state).await?;
        let Path(params): Path<std::collections::HashMap<String, String>> =
            Path::from_request_parts(parts, state).await.map_err(|e| crate::bad(e.to_string()))?;
        let slug = params.get("t").ok_or_else(|| crate::bad("missing tenant"))?;
        Ok(Tenant(tenancy::caller(&state.k, &user, slug).await?))
    }
}

/// The tenant for requests that may come from somebody who is not signed in: a member is a member; everybody else
/// (no session, an expired one, a person of another tenant) is the anonymous caller of the tenant when it allows
/// public access, and a request for sign-in otherwise. Only the routes that read what is published use it: every
/// other route keeps `Tenant` and so stays closed.
pub struct MaybeTenant(pub Caller);

impl FromRequestParts<AppState> for MaybeTenant {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let Path(params): Path<std::collections::HashMap<String, String>> =
            Path::from_request_parts(parts, state).await.map_err(|e| crate::bad(e.to_string()))?;
        let slug = params.get("t").ok_or_else(|| crate::bad("missing tenant"))?.clone();
        // a signed-in person who is not a member keeps the answer they always had (403) when the tenant is not public
        let mut denied: Option<Error> = None;
        if cookie(parts, SESSION_COOKIE).is_some() {
            match Auth::from_request_parts(parts, state).await {
                Ok(Auth(user)) => match tenancy::caller(&state.k, &user, &slug).await {
                    Ok(c) => return Ok(MaybeTenant(c)),
                    Err(e) if matches!(e.kind, Kind::Forbidden) => denied = Some(e),
                    Err(e) => return Err(e.into()),
                },
                // an expired session is not an error here: the visitor sees what is public
                Err(e) if matches!(e.0.kind, Kind::Unauthorized) => {}
                Err(e) => return Err(e),
            }
        }
        // a visitor never changes anything; the ticket of a content is a POST that only reads
        if mutating(&parts.method) && !parts.uri.path().contains("/ticket/") {
            return Err(ApiError(denied.unwrap_or_else(|| Error::unauthorized("sign-in required"))));
        }
        match tenancy::anonymous(&state.k, &slug).await {
            Ok(c) => {
                // a visitor is counted: per address and per minute (`visitor_rate_per_minute`)
                let Ok(ClientIp(ip)) = ClientIp::from_request_parts(parts, state).await;
                if let Err(wait) = crate::visitors::admit(&ip, state.k.cfg.visitor_rate_per_minute) {
                    return Err(Error::new(
                        Kind::TooMany,
                        format!("too many requests: try again in {wait} seconds"),
                    )
                    .with_code("visitor_rate_limit")
                    .into());
                }
                Ok(MaybeTenant(c))
            }
            Err(e) => Err(denied.unwrap_or(e).into()),
        }
    }
}

/// IP of the client (for the limit on sign-in attempts).
pub struct ClientIp(pub String);

impl FromRequestParts<AppState> for ClientIp {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        if state.k.cfg.trust_proxy {
            if let Some(ip) =
                parts.headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()).and_then(forwarded_client)
            {
                return Ok(ClientIp(ip));
            }
        }
        let ip = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|c| c.0.ip().to_string())
            .unwrap_or_else(|| "unknown".into());
        Ok(ClientIp(ip))
    }
}

/// The address of the client in `X-Forwarded-For`: the LAST entry, the one the trusted reverse proxy
/// added. The entries before it come from the request as the client sent it and can be anything (a
/// client choosing its own address would get around the limit on sign-in attempts per address).
pub fn forwarded_client(header: &str) -> Option<String> {
    header.rsplit(',').map(str::trim).find(|s| !s.is_empty()).map(str::to_string)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_address_added_by_the_proxy_counts() {
        assert_eq!(super::forwarded_client("6.6.6.6, 10.0.0.7").as_deref(), Some("10.0.0.7"));
        assert_eq!(super::forwarded_client("10.0.0.7").as_deref(), Some("10.0.0.7"));
        assert_eq!(super::forwarded_client(" , ").as_deref(), None);
    }
}
