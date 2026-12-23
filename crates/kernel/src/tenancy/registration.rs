//! Self registration (docs/architecture.md, "Registration"). A tenant turns it on in its settings: `open` (the person
//! confirms the email address and is in) or `request` (after the confirmation a Tenant Manager approves or refuses). The
//! person gives a username, a name and an address; the password is chosen with the link that comes at the end, as for a
//! lost password. The answer to a request never tells whether a username or an address is taken.

use chrono::{DateTime, Duration, Utc};
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use super::members::create_member_in;
use super::people::issue_token;
use crate::util::{random_token, sha256};
use crate::{events, Caller, Error, Kernel, Result, Role};

/// Hours the link of the confirmation works.
const CONFIRM_HOURS: i64 = 48;
const PER_ADDRESS: u32 = 5;
const PER_EMAIL: u32 = 3;
const WINDOW: std::time::Duration = std::time::Duration::from_secs(60 * 60);
/// Requests that wait for a decision at most, per tenant (the form is public: it must not fill the table).
const MAX_WAITING: i64 = 500;

/// A request that waits for the decision of a Tenant Manager.
#[derive(Debug, Clone, Serialize)]
pub struct RegistrationRequest {
    pub id: Uuid,
    pub username: String,
    pub display_name: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

/// Lower case, no `@`, no spaces: `example.org`.
pub(super) fn clean_domains(domains: &[String]) -> Result<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for d in domains {
        let d = d.trim().trim_start_matches('@').to_lowercase();
        if d.is_empty() {
            continue;
        }
        let ok = d.len() <= 253
            && d.contains('.')
            && d.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.');
        if !ok {
            return Err(Error::bad(format!("'{d}' is not a domain name")));
        }
        if !out.contains(&d) {
            out.push(d);
        }
    }
    Ok(out)
}

async fn settings(k: &Kernel, slug: &str) -> Result<(Uuid, String, crate::TenantSettings)> {
    let row = mosaikit_db::query(
        "select id, name, settings from core.tenants where slug = $1 and status = 'active' and not is_system",
    )
    .bind(slug.trim().to_lowercase())
    .fetch_optional(&k.db)
    .await?
    .ok_or_else(|| Error::not_found("registration is not open here"))?;
    let s: crate::TenantSettings =
        serde_json::from_value(row.get::<serde_json::Value, _>(2)).unwrap_or_default();
    Ok((row.get(0), row.get(1), s))
}

/// Asks for an account. The same answer whatever the username or address (`mail`: the platform can send the message).
pub async fn register(
    k: &Kernel,
    tenant: &str,
    username: &str,
    display_name: &str,
    email: &str,
    ip: &str,
) -> Result<()> {
    let (tid, tname, s) = settings(k, tenant).await?;
    if s.registration == "off" {
        return Err(Error::not_found("registration is not open here"));
    }
    if !crate::mail::is_configured(k).await? {
        return Err(Error::bad("this installation cannot send email: registration is not available"));
    }
    let email = crate::notify::required_email(email)?.to_lowercase();
    let username = username.trim().to_lowercase();
    if !crate::identity::valid_username(&username) {
        return Err(Error::bad("invalid username: lower case, digits, '.', '-', '_' (2-64)"));
    }
    let name = display_name.trim();
    if name.chars().count() > 120 {
        return Err(Error::bad("the name is too long"));
    }
    if !s.registration_domains.is_empty() {
        let domain = email.rsplit('@').next().unwrap_or_default();
        if !s.registration_domains.iter().any(|d| d == domain) {
            return Err(Error::bad(
                "registration is open to the addresses of: ".to_string() + &s.registration_domains.join(", "),
            ));
        }
    }
    let (key_ip, key_mail) = (format!("register-ip:{ip}"), format!("register:{tid}/{email}"));
    let blocked = k.limiter.blocked_after(&key_ip, PER_ADDRESS, WINDOW)
        || k.limiter.blocked_after(&key_mail, PER_EMAIL, WINDOW);
    k.limiter.fail_within(&key_ip, WINDOW);
    k.limiter.fail_within(&key_mail, WINDOW);
    if blocked {
        return Err(Error::new(crate::Kind::TooMany, "too many requests: try again later")
            .with_code("register_rate_limit"));
    }
    // expired requests go; a name or an address in use is not told: the message goes only when it is free
    mosaikit_db::query("delete from core.registrations where tenant_id = $1 and expires_at < now() and state = 'pending_email'")
        .bind(tid)
        .execute(&k.db)
        .await?;
    let waiting: i64 =
        mosaikit_db::query_scalar("select count(*) from core.registrations where tenant_id = $1")
            .bind(tid)
            .fetch_one(&k.db)
            .await?;
    let taken: bool = mosaikit_db::query_scalar(
        "select exists (select 1 from core.users u where u.home_tenant_id = $1 and (u.username = $2 or lower(u.email) = $3))
             or exists (select 1 from core.registrations r where r.tenant_id = $1 and (r.username = $2 or r.email = $3))",
    )
    .bind(tid)
    .bind(&username)
    .bind(&email)
    .fetch_one(&k.db)
    .await?;
    if taken || waiting >= MAX_WAITING {
        return Ok(());
    }
    let token = random_token(32);
    mosaikit_db::query(
        "insert into core.registrations (id, tenant_id, username, display_name, email, token_hash, expires_at)
         values ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(Uuid::new_v4())
    .bind(tid)
    .bind(&username)
    .bind(name)
    .bind(&email)
    .bind(hex::encode(sha256(token.as_bytes())))
    .bind(Utc::now() + Duration::hours(CONFIRM_HOURS))
    .execute(&k.db)
    .await?;
    let brand = &k.brand.name;
    let url = format!("{}/#/register/{token}", k.cfg.app_url.trim_end_matches('/'));
    let body = format!(
        "Somebody asked for an account called {username} in {tname} on {brand} with this address.\n\nConfirm it here, within {CONFIRM_HOURS} hours: {url}\n\nIf it was not you, ignore this message: nothing happens."
    );
    let _ = crate::mail::enqueue(k, &email, &format!("Confirm your address for {tname}"), &body).await;
    Ok(())
}

/// What the link of the confirmation leads to.
#[derive(Debug, Clone, Serialize)]
pub struct Confirmed {
    /// `open`: the account exists, `reset` is the token to choose the password; `request`: waits for a Tenant Manager
    pub state: &'static str,
    pub reset: Option<String>,
    pub tenant: String,
}

pub async fn confirm_registration(k: &Kernel, token: &str) -> Result<Confirmed> {
    let row = mosaikit_db::query(
        "select r.id, r.tenant_id, r.username, r.display_name, r.email, t.slug, t.name, t.settings
         from core.registrations r join core.tenants t on t.id = r.tenant_id
         where r.token_hash = $1 and r.state = 'pending_email' and r.expires_at > now() and t.status = 'active'",
    )
    .bind(hex::encode(sha256(token.as_bytes())))
    .fetch_optional(&k.db)
    .await?
    .ok_or_else(|| Error::not_found("the link is not valid any more: ask for a new one").with_code("register_expired"))?;
    let (id, tid, username, name, email): (Uuid, Uuid, String, String, String) =
        (row.get(0), row.get(1), row.get(2), row.get(3), row.get(4));
    let (slug, tname): (String, String) = (row.get(5), row.get(6));
    let s: crate::TenantSettings =
        serde_json::from_value(row.get::<serde_json::Value, _>(7)).unwrap_or_default();
    match s.registration.as_str() {
        "open" => {
            let user = create_member_in(
                k,
                tid,
                Uuid::nil(),
                &username,
                &name,
                &email,
                &random_token(24),
                Role::User,
            )
            .await?;
            mosaikit_db::query("delete from core.registrations where id = $1")
                .bind(id)
                .execute(&k.db)
                .await?;
            let (url, _) = issue_token(k, user, user).await?;
            let reset = url.rsplit('/').next().unwrap_or_default().to_string();
            events::record(
                k,
                Some(tid),
                Some(user),
                None,
                None,
                "person.registered",
                json!({ "username": username }),
            )
            .await;
            Ok(Confirmed { state: "open", reset: Some(reset), tenant: slug })
        }
        "request" => {
            mosaikit_db::query(
                "update core.registrations set state = 'pending_approval', expires_at = $2 where id = $1",
            )
            .bind(id)
            .bind(Utc::now() + Duration::days(60))
            .execute(&k.db)
            .await?;
            notify_managers(k, tid, &slug, &tname, &username).await;
            Ok(Confirmed { state: "request", reset: None, tenant: slug })
        }
        _ => Err(Error::not_found("registration is not open here")),
    }
}

async fn notify_managers(k: &Kernel, tid: Uuid, slug: &str, tname: &str, username: &str) {
    let rows = mosaikit_db::query(
        "select m.user_id from core.memberships m join core.users u on u.id = m.user_id
         where m.tenant_id = $1 and m.role = 'tenant_manager' and u.status = 'active'",
    )
    .bind(tid)
    .fetch_all(&k.db)
    .await
    .unwrap_or_default();
    for r in rows {
        crate::notify::emit(
            k,
            crate::notify::New {
                user: r.get(0),
                tenant: Some(tid),
                kind: crate::notify::NoteKind::Share,
                title: format!("{username} asks for an account in {tname}"),
                body: "Approve or refuse in People › Registration requests.".into(),
                link: format!("#/t/{slug}/people"),
                source: "kernel".into(),
                resource: None,
                data: json!({ "code": "registration.requested", "who": username }),
            },
        )
        .await;
    }
}

/// The requests that wait for the decision (Tenant Manager).
pub async fn registration_requests(k: &Kernel, c: &Caller) -> Result<Vec<RegistrationRequest>> {
    c.require_manager()?;
    let rows = mosaikit_db::query(
        "select id, username, display_name, email, created_at from core.registrations
         where tenant_id = $1 and state = 'pending_approval' order by created_at",
    )
    .bind(c.tenant.tenant_id)
    .fetch_all(&k.db)
    .await?;
    Ok(rows
        .iter()
        .map(|r| RegistrationRequest {
            id: r.get(0),
            username: r.get(1),
            display_name: r.get(2),
            email: r.get(3),
            created_at: r.get(4),
        })
        .collect())
}

/// Approves (the person is in and gets the link to choose a password) or refuses (the request is dropped).
pub async fn decide_registration(k: &Kernel, c: &Caller, id: Uuid, approve: bool) -> Result<()> {
    c.require_manager()?;
    let row = mosaikit_db::query(
        "select username, display_name, email from core.registrations
         where id = $1 and tenant_id = $2 and state = 'pending_approval'",
    )
    .bind(id)
    .bind(c.tenant.tenant_id)
    .fetch_optional(&k.db)
    .await?
    .ok_or_else(|| Error::not_found("the request does not exist or is already decided"))?;
    let (username, name, email): (String, String, String) = (row.get(0), row.get(1), row.get(2));
    if approve {
        let user = create_member_in(
            k,
            c.tenant.tenant_id,
            c.user.user_id,
            &username,
            &name,
            &email,
            &random_token(24),
            Role::User,
        )
        .await?;
        let (url, _) = issue_token(k, user, c.user.user_id).await?;
        let body = format!(
            "Your account {username} in {} is ready.\n\nChoose your password here, within a few hours: {url}",
            c.tenant.name
        );
        let _ = crate::mail::enqueue(k, &email, &format!("Your account in {}", c.tenant.name), &body).await;
    } else {
        let body = format!("Your request for an account in {} was not accepted.", c.tenant.name);
        let _ = crate::mail::enqueue(k, &email, &format!("Your request in {}", c.tenant.name), &body).await;
    }
    mosaikit_db::query("delete from core.registrations where id = $1").bind(id).execute(&k.db).await?;
    events::record(
        k,
        Some(c.tenant.tenant_id),
        Some(c.user.user_id),
        None,
        None,
        if approve { "registration.approve" } else { "registration.refuse" },
        json!({ "username": username }),
    )
    .await;
    Ok(())
}
