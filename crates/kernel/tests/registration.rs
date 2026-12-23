//! Self registration: off by default, open (confirm the address, choose the password) and by request (a Tenant Manager decides),
//! with a domain list, answers that never tell whether a name or an address is taken, and a limit on the requests.

use mosaikit_kernel::identity::login;
use mosaikit_kernel::mail::{self, EmailChange, EmailSettings, Security};
use mosaikit_kernel::tenancy::{
    self, confirm_registration, decide_registration, register, registration_requests, reset_with_link,
    set_settings,
};
use mosaikit_kernel::testing::{start, TestKernel, PASSWORD};
use mosaikit_kernel::{Kind, Role};

async fn mail_server(t: &TestKernel) {
    let admin = t.admin().await;
    mail::set_settings(
        t,
        &admin,
        &EmailChange {
            settings: EmailSettings {
                host: "127.0.0.1".into(),
                port: 1,
                security: Security::None,
                username: String::new(),
                sender: "Mosaikit <noreply@example.org>".into(),
                footer: "Automatic message".into(),
            },
            password: None,
        },
    )
    .await
    .unwrap();
}

async fn outbox(t: &TestKernel) -> Vec<(String, String, String)> {
    mosaikit_db::query("select to_addr, subject, body from core.mail_outbox order by created_at")
        .fetch_all(&t.db)
        .await
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1), r.get(2)))
        .collect()
}

fn token_of(body: &str, marker: &str) -> String {
    body.split_whitespace().find(|w| w.contains(marker)).unwrap().rsplit('/').next().unwrap().to_string()
}

#[tokio::test]
async fn people_register_themselves_when_the_tenant_lets_them() {
    let t = start().await;
    let g = t.tenant("alfa").await;
    let mgr = t.home(&g).await;
    tenancy::create_member(&t, &mgr, "anna", "Anna", "anna@example.org", PASSWORD, Role::User).await.unwrap();

    // off: not found
    assert_eq!(
        register(&t, "alfa", "bea", "Bea", "bea@example.org", "9.9.9.1").await.unwrap_err().kind,
        Kind::NotFound
    );
    // the setting needs the platform to send email, and a valid value
    let mut s = mgr.tenant.settings.clone();
    s.registration = "open".into();
    assert_eq!(set_settings(&t, &mgr, &s).await.unwrap_err().kind, Kind::BadRequest);
    mail_server(&t).await;
    s.registration = "sometimes".into();
    assert_eq!(set_settings(&t, &mgr, &s).await.unwrap_err().kind, Kind::BadRequest);
    s.registration = "open".into();
    s.registration_domains = vec!["@Example.org".into(), " ".into()];
    set_settings(&t, &mgr, &s).await.unwrap();

    // a domain that is not on the list is refused with a reason; a bad username too
    assert_eq!(
        register(&t, "alfa", "bea", "Bea", "bea@other.net", "9.9.9.1").await.unwrap_err().kind,
        Kind::BadRequest
    );
    assert_eq!(
        register(&t, "alfa", "B", "Bea", "bea@example.org", "9.9.9.1").await.unwrap_err().kind,
        Kind::BadRequest
    );
    assert!(outbox(&t).await.is_empty());
    // taken username or address: the same answer, no message
    register(&t, "alfa", "anna", "Other", "other@example.org", "9.9.9.2").await.unwrap();
    register(&t, "alfa", "other", "Other", "ANNA@example.org", "9.9.9.2").await.unwrap();
    assert!(outbox(&t).await.is_empty(), "nothing is sent for what is taken");

    // open: the message has a link; the confirmation makes the account and gives the token to choose a password
    register(&t, "alfa", "bea", "Bea", "Bea@Example.org", "9.9.9.3").await.unwrap();
    let mails = outbox(&t).await;
    assert_eq!((mails.len(), mails[0].0.as_str()), (1, "bea@example.org"));
    let token = token_of(&mails[0].2, "#/register/");
    assert_eq!(confirm_registration(&t, "nope").await.unwrap_err().code(), "register_expired");
    let done = confirm_registration(&t, &token).await.unwrap();
    assert_eq!(done.state, "open");
    assert_eq!(
        confirm_registration(&t, &token).await.unwrap_err().code(),
        "register_expired",
        "the link works once"
    );
    reset_with_link(&t, done.reset.as_deref().unwrap(), "a-new-password-1").await.unwrap();
    login(&t, "alfa", "bea", "a-new-password-1", "x").await.unwrap();

    // by request: the confirmation only moves it to the list; a Tenant Manager approves, the person gets the link
    s.registration = "request".into();
    s.registration_domains = vec![];
    set_settings(&t, &mgr, &s).await.unwrap();
    register(&t, "alfa", "carl", "Carl", "carl@elsewhere.net", "9.9.9.4").await.unwrap();
    register(&t, "alfa", "dora", "Dora", "dora@elsewhere.net", "9.9.9.4").await.unwrap();
    let mails = outbox(&t).await;
    for m in &mails[1..] {
        let r = confirm_registration(&t, &token_of(&m.2, "#/register/")).await.unwrap();
        assert_eq!((r.state, r.reset), ("request", None));
    }
    let waiting = registration_requests(&t, &mgr).await.unwrap();
    assert_eq!(waiting.len(), 2);
    // a person who is not a manager decides nothing
    let member = t.member(&g, "ugo").await;
    let ugo = t.home(&member).await;
    assert_eq!(registration_requests(&t, &ugo).await.unwrap_err().kind, Kind::Forbidden);
    let carl = waiting.iter().find(|r| r.username == "carl").unwrap().id;
    let dora = waiting.iter().find(|r| r.username == "dora").unwrap().id;
    decide_registration(&t, &mgr, carl, true).await.unwrap();
    decide_registration(&t, &mgr, dora, false).await.unwrap();
    assert!(registration_requests(&t, &mgr).await.unwrap().is_empty());
    let after = outbox(&t).await;
    let welcome = after.iter().find(|m| m.0 == "carl@elsewhere.net" && m.2.contains("#/reset/")).unwrap();
    reset_with_link(&t, &token_of(&welcome.2, "#/reset/"), "a-new-password-2").await.unwrap();
    login(&t, "alfa", "carl", "a-new-password-2", "x").await.unwrap();
    assert!(after.iter().any(|m| m.0 == "dora@elsewhere.net" && m.1.contains("Your request")));
    assert!(login(&t, "alfa", "dora", "x", "x").await.is_err());

    // too many requests from one address
    for i in 0..8 {
        let _ =
            register(&t, "alfa", &format!("user{i}"), "X", &format!("u{i}@elsewhere.net"), "9.9.9.5").await;
    }
    assert_eq!(
        register(&t, "alfa", "last", "X", "last@elsewhere.net", "9.9.9.5").await.unwrap_err().code(),
        "register_rate_limit"
    );
}
