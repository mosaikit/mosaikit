//! Restricted access (docs/shell-scope-plan.md): a person limited to one app, or to one resource of it.

use mosaikit_kernel::testing::{start, TestKernel};
use mosaikit_kernel::{access, crud, tenancy, Caller, Kind};
use serde_json::{json, Map, Value};
use uuid::Uuid;

const NOTES: &str = "com.mosaikit.notes";
const CONTACTS: &str = "com.mosaikit.contacts";

fn vals(v: Value) -> Map<String, Value> {
    v.as_object().unwrap().clone()
}

fn id(row: &Value) -> Uuid {
    row["id"].as_str().unwrap().parse().unwrap()
}

async fn note(t: &TestKernel, c: &Caller, title: &str) -> Uuid {
    id(&crud::create(t, c, NOTES, "notes", &vals(json!({ "title": title, "body": "x" })), None)
        .await
        .unwrap())
}

async fn titles(t: &TestKernel, c: &Caller) -> Vec<String> {
    let mut v: Vec<String> = crud::list(t, c, NOTES, "notes", None, None)
        .await
        .unwrap()
        .rows
        .iter()
        .map(|r| r["values"]["title"].as_str().unwrap().to_string())
        .collect();
    v.sort();
    v
}

async fn set(t: &TestKernel, mgr: &Caller, list: Value) -> mosaikit_kernel::Result<()> {
    tenancy::levels::set_tenant(t, mgr, &vals(json!({ "access.scopes": list }))).await.map(|_| ())
}

#[tokio::test]
async fn a_person_limited_to_an_app_reaches_only_that_app() {
    let t = start().await;
    t.install("notes").await;
    t.install("contacts").await;
    let g = t.tenant("alfa").await;
    let anna = t.member(&g, "anna").await;
    let mgr = t.home(&g).await;
    let before = t.home(&anna).await;
    assert!(before.tenant.scope.is_none());
    assert!(access::effective_all(&t, before.tenant.tenant_id, before.user.user_id, before.tenant.role)
        .await
        .unwrap()
        .contains_key(CONTACTS));

    set(&t, &mgr, json!([{ "id": "a1", "subject": { "kind": "user", "id": anna.user_id }, "app": NOTES }]))
        .await
        .unwrap();
    let anna_c = t.home(&anna).await;
    let scope = anna_c.tenant.scope.clone().expect("scope");
    assert_eq!((scope.app.as_str(), scope.resource), (NOTES, None));
    let perms = access::effective_all(&t, anna_c.tenant.tenant_id, anna_c.user.user_id, anna_c.tenant.role)
        .await
        .unwrap();
    assert_eq!(perms.keys().collect::<Vec<_>>(), [NOTES]);
    // the other app is refused by the kernel, not only hidden
    let e = crud::list(&t, &anna_c, CONTACTS, "contacts", None, None).await.unwrap_err();
    assert_eq!(e.kind, Kind::Forbidden);
    assert!(crud::list(&t, &anna_c, NOTES, "notes", None, None).await.is_ok());
    // the Tenant Manager is never restricted
    assert!(t.home(&g).await.tenant.scope.is_none());

    // removing the assignment gives everything back
    set(&t, &mgr, json!([])).await.unwrap();
    assert!(t.home(&anna).await.tenant.scope.is_none());
}

#[tokio::test]
async fn each_person_sees_only_their_resource() {
    let t = start().await;
    t.install("notes").await;
    let g = t.tenant("alfa").await;
    let anna = t.member(&g, "anna").await;
    let bruno = t.member(&g, "bruno").await;
    let mgr = t.home(&g).await;
    let a1 = note(&t, &mgr, "A1").await;
    let a2 = note(&t, &mgr, "A2").await;
    // bruno already has a share on A1 from the past: the assignment to A2 must cut it
    mosaikit_kernel::acl::set_grant(
        &t,
        &mgr,
        a1,
        "user",
        bruno.user_id,
        Some(mosaikit_kernel::acl::Level::Read),
    )
    .await
    .unwrap();

    set(
        &t,
        &mgr,
        json!([
            { "id": "u1", "subject": { "kind": "user", "id": anna.user_id }, "app": NOTES, "resource": a1 },
            { "id": "u2", "subject": { "kind": "user", "id": bruno.user_id }, "app": NOTES, "resource": a2, "level": "write" }
        ]),
    )
    .await
    .unwrap();
    let (ca, cb) = (t.home(&anna).await, t.home(&bruno).await);
    assert_eq!(ca.tenant.scope.as_ref().and_then(|s| s.resource), Some(a1));
    // the assignment shared the resource with the person
    assert_eq!(titles(&t, &ca).await, ["A1"]);
    assert_eq!(titles(&t, &cb).await, ["A2"]);
    assert_eq!(crud::get(&t, &ca, NOTES, "notes", a2).await.unwrap_err().kind, Kind::NotFound);
    // write level: bruno changes A2, anna only reads A1
    crud::update(&t, &cb, NOTES, "notes", a2, &vals(json!({ "body": "edited" }))).await.unwrap();
    assert_eq!(
        crud::update(&t, &ca, NOTES, "notes", a1, &vals(json!({ "body": "edited" }))).await.unwrap_err().kind,
        Kind::Forbidden
    );
    // nothing new outside the resource
    assert!(crud::create(&t, &ca, NOTES, "notes", &vals(json!({ "title": "loose", "body": "x" })), None)
        .await
        .is_err());
}

#[tokio::test]
async fn a_group_assignment_and_the_order_of_matches() {
    let t = start().await;
    t.install("notes").await;
    t.install("contacts").await;
    let g = t.tenant("alfa").await;
    let anna = t.member(&g, "anna").await;
    let bruno = t.member(&g, "bruno").await;
    let mgr = t.home(&g).await;
    let all =
        mosaikit_kernel::visibility::all_members_group(&t, mgr.tenant.tenant_id).await.unwrap().unwrap();
    let team = tenancy::create_group(&t, &mgr, "Team").await.unwrap();
    tenancy::set_group_member(&t, &mgr, team, anna.user_id, true).await.unwrap();

    set(
        &t,
        &mgr,
        json!([
            { "id": "g1", "subject": { "kind": "group", "id": team }, "app": CONTACTS },
            { "id": "g2", "subject": { "kind": "group", "id": all }, "app": NOTES },
            { "id": "u1", "subject": { "kind": "user", "id": bruno.user_id }, "app": CONTACTS }
        ]),
    )
    .await
    .unwrap();
    // first matching group of the list
    assert_eq!(t.home(&anna).await.tenant.scope.unwrap().app, CONTACTS);
    // the person's own assignment wins over «All members»
    assert_eq!(t.home(&bruno).await.tenant.scope.unwrap().app, CONTACTS);
}

#[tokio::test]
async fn the_setting_is_checked() {
    let t = start().await;
    t.install("notes").await;
    t.install("contacts").await;
    let g = t.tenant("alfa").await;
    let anna = t.member(&g, "anna").await;
    let other = t.tenant("beta").await;
    let mgr = t.home(&g).await;
    let mgr_user = mgr.user.user_id;
    let a1 = note(&t, &mgr, "A1").await;
    let subject = |id: Uuid| json!({ "kind": "user", "id": id });

    // a Tenant Manager is not a subject, nor a person of another tenant
    for who in [mgr_user, other.user_id] {
        assert!(set(&t, &mgr, json!([{ "id": "x", "subject": subject(who), "app": NOTES }])).await.is_err());
    }
    // unknown app, resource of another app, duplicated subject, bad level
    assert!(set(&t, &mgr, json!([{ "id": "x", "subject": subject(anna.user_id), "app": "com.nope" }]))
        .await
        .is_err());
    assert!(set(
        &t,
        &mgr,
        json!([{ "id": "x", "subject": subject(anna.user_id), "app": CONTACTS, "resource": a1 }])
    )
    .await
    .is_err());
    assert!(set(
        &t,
        &mgr,
        json!([
            { "id": "x", "subject": subject(anna.user_id), "app": NOTES },
            { "id": "y", "subject": subject(anna.user_id), "app": CONTACTS }
        ])
    )
    .await
    .is_err());
    assert!(set(
        &t,
        &mgr,
        json!([{ "id": "x", "subject": subject(anna.user_id), "app": NOTES, "level": "own" }])
    )
    .await
    .is_err());
    // nothing was stored by the failures
    assert!(t.home(&anna).await.tenant.scope.is_none());
}
