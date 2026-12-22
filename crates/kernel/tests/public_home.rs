//! Public access: published items are visible to everybody (also anonymous), read only, while the tenant allows it.

use mosaikit_kernel::acl;
use mosaikit_kernel::catalog::{catalog, CatalogQuery};
use mosaikit_kernel::tenancy::{anonymous, set_settings};
use mosaikit_kernel::testing::{start, TestKernel};
use mosaikit_kernel::{crud, public_home, Caller, Kind};
use serde_json::{json, Value};
use uuid::Uuid;

const NOTES: &str = "com.mosaikit.notes";

async fn setup() -> (TestKernel, Caller, Caller, Caller) {
    let t = start().await;
    t.install("notes").await;
    let g = t.tenant("alfa").await;
    let anna = t.member(&g, "anna").await;
    let bruno = t.member(&g, "bruno").await;
    let (g, a, b) = (t.home(&g).await, t.home(&anna).await, t.home(&bruno).await);
    (t, g, a, b)
}

async fn note(t: &TestKernel, c: &Caller, title: &str) -> Uuid {
    let row = crud::create(t, c, NOTES, "notes", json!({ "title": title }).as_object().unwrap(), None)
        .await
        .unwrap();
    row["id"].as_str().unwrap().parse().unwrap()
}

fn titles(v: &[Value]) -> Vec<String> {
    let mut t: Vec<String> =
        v.iter().map(|r| r["values"]["title"].as_str().unwrap_or_default().to_string()).collect();
    t.sort();
    t
}

async fn switch(t: &TestKernel, mgr: &Caller, on: bool) {
    let mut s = mgr.tenant.settings.clone();
    s.public_access_enabled = on;
    set_settings(t, mgr, &s).await.unwrap();
}

#[tokio::test]
async fn publishing_makes_an_item_readable_by_everybody_while_the_tenant_allows_it() {
    let (t, mgr, anna, bruno) = setup().await;
    let open = note(&t, &anna, "open").await;
    let closed = note(&t, &anna, "closed").await;

    // off by default: nobody publishes and nobody enters without signing in
    assert_eq!(public_home::publish(&t, &anna, open).await.unwrap_err().code(), "public_access_off");
    assert_eq!(anonymous(&t, "alfa").await.unwrap_err().kind, Kind::Unauthorized);

    switch(&t, &mgr, true).await;
    let anna = t.caller(&anna.user, "alfa").await;
    let bruno = t.caller(&bruno.user, "alfa").await;
    // only the people who manage an item publish it
    assert_eq!(public_home::publish(&t, &bruno, open).await.unwrap_err().kind, Kind::NotFound);
    assert_eq!(public_home::publish(&t, &anna, open).await.unwrap().inside, 0);
    // twice is not an error and the event is written once
    public_home::publish(&t, &anna, open).await.unwrap();

    // the visitor reads the published item and nothing else
    let anon = anonymous(&t, "alfa").await.unwrap();
    assert!(anon.anon && !anon.is_manager());
    let m = acl::meta(&t, &anon, open).await.unwrap();
    assert_eq!((m.my_level, m.title.as_str()), ("read", "open"));
    assert_eq!(acl::meta(&t, &anon, closed).await.unwrap_err().kind, Kind::NotFound);
    assert_eq!(titles(&crud::list(&t, &anon, NOTES, "notes", None, None).await.unwrap().rows), ["open"]);
    crud::get(&t, &anon, NOTES, "notes", open).await.unwrap();
    assert!(crud::get(&t, &anon, NOTES, "notes", closed).await.is_err());

    // ... and never writes
    let w = json!({ "title": "x" });
    assert!(crud::create(&t, &anon, NOTES, "notes", w.as_object().unwrap(), None).await.is_err());
    assert!(crud::update(&t, &anon, NOTES, "notes", open, w.as_object().unwrap()).await.is_err());
    assert!(crud::delete(&t, &anon, NOTES, "notes", open).await.is_err());
    assert!(public_home::publish(&t, &anon, closed).await.is_err());
    assert!(public_home::unpublish(&t, &anon, open, None).await.is_err());

    // a signed-in member who was not given the item sees it too, read only
    assert_eq!(titles(&crud::list(&t, &bruno, NOTES, "notes", None, None).await.unwrap().rows), ["open"]);
    assert_eq!(acl::meta(&t, &bruno, open).await.unwrap().my_level, "read");
    assert!(crud::update(&t, &bruno, NOTES, "notes", open, w.as_object().unwrap()).await.is_err());

    // the tenant turns it off: the items stay marked, nobody outside the owner sees them, nobody enters
    switch(&t, &mgr, false).await;
    assert_eq!(anonymous(&t, "alfa").await.unwrap_err().kind, Kind::Unauthorized);
    assert!(crud::list(&t, &bruno, NOTES, "notes", None, None).await.unwrap().rows.is_empty());
    switch(&t, &mgr, true).await;
    assert_eq!(
        acl::meta(&t, &bruno, open).await.unwrap().my_level,
        "read",
        "published again without publishing again"
    );
}

#[tokio::test]
async fn the_owner_withdraws_and_the_manager_only_as_an_exception() {
    let (t, mgr, anna, bruno) = setup().await;
    switch(&t, &mgr, true).await;
    let (mgr, anna, bruno) = (
        t.caller(&mgr.user, "alfa").await,
        t.caller(&anna.user, "alfa").await,
        t.caller(&bruno.user, "alfa").await,
    );
    let a = note(&t, &anna, "a").await;
    let b = note(&t, &anna, "b").await;
    public_home::publish(&t, &anna, a).await.unwrap();
    public_home::publish(&t, &anna, b).await.unwrap();

    // somebody else cannot withdraw it; the Tenant Manager can, the owner is told and the item stays
    assert_eq!(public_home::unpublish(&t, &bruno, a, None).await.unwrap_err().kind, Kind::Forbidden);
    let page = public_home::published(&t, &mgr, &Default::default()).await.unwrap();
    assert_eq!(page.total, 2);
    assert_eq!(
        public_home::published(&t, &anna, &Default::default()).await.unwrap_err().kind,
        Kind::Forbidden
    );
    public_home::unpublish(&t, &mgr, a, Some("personal data")).await.unwrap();
    assert!(public_home::is_published(&t, &anna, a).await.is_ok_and(|p| !p));
    assert_eq!(public_home::unpublish(&t, &mgr, a, None).await.unwrap_err().kind, Kind::NotFound);
    let anon = anonymous(&t, "alfa").await.unwrap();
    assert_eq!(acl::meta(&t, &anon, a).await.unwrap_err().kind, Kind::NotFound);
    // the owner withdraws her own
    public_home::unpublish(&t, &anna, b, None).await.unwrap();
    assert_eq!(public_home::published(&t, &mgr, &Default::default()).await.unwrap().total, 0);
}

#[tokio::test]
async fn publishing_can_be_reserved_to_the_tenant_managers() {
    let (t, mgr, anna, _) = setup().await;
    let mut s = mgr.tenant.settings.clone();
    s.public_access_enabled = true;
    s.public_publish_managers_only = true;
    set_settings(&t, &mgr, &s).await.unwrap();
    let (mgr, anna) = (t.caller(&mgr.user, "alfa").await, t.caller(&anna.user, "alfa").await);
    let n = note(&t, &anna, "n").await;
    assert_eq!(public_home::publish(&t, &anna, n).await.unwrap_err().code(), "public_managers_only");
    // the manager must see the item to manage it: the owner shares it with the manager first
    acl::set_grant(&t, &anna, n, "user", mgr.user.user_id, Some(acl::Level::Manage)).await.unwrap();
    public_home::publish(&t, &mgr, n).await.unwrap();
}

#[tokio::test]
async fn the_catalog_is_the_same_page_for_a_visitor_and_a_person_with_other_content() {
    let (t, mgr, anna, bruno) = setup().await;
    switch(&t, &mgr, true).await;
    let (anna, bruno) = (t.caller(&anna.user, "alfa").await, t.caller(&bruno.user, "alfa").await);
    let open = note(&t, &anna, "Visitor guide").await;
    let mine = note(&t, &bruno, "Meeting notes").await;
    let shared = note(&t, &bruno, "Budget").await;
    acl::set_grant(&t, &bruno, shared, "user", anna.user.user_id, Some(acl::Level::Read)).await.unwrap();
    public_home::publish(&t, &anna, open).await.unwrap();
    let _ = mine;

    let q = CatalogQuery::default();
    // the visitor: only what is published, and the filters count only that
    let anon = anonymous(&t, "alfa").await.unwrap();
    let v = catalog(&t, &anon, &q).await.unwrap();
    assert_eq!((v.all, v.total), (1, 1));
    assert_eq!(v.items[0].title, "Visitor guide");
    assert!(v.items[0].public && !v.items[0].mine && v.items[0].level == "read");
    assert!(v.facets.iter().all(|f| f.key != "visibility"), "no visibility filter for a visitor");
    // a visitor does not learn who owns what
    assert!(v.facets.iter().all(|f| f.key != "owner"), "no owner filter for a visitor");
    assert!(v.items[0].owner.is_empty() && v.items[0].owner_id.is_nil());

    // anna: her item (public), what bruno shared with her, never bruno's private one
    let a = catalog(&t, &anna, &q).await.unwrap();
    let mut got: Vec<_> =
        a.items.iter().map(|i| (i.title.as_str(), i.mine, i.shared_with_me, i.public)).collect();
    got.sort();
    assert_eq!(got, [("Budget", false, true, false), ("Visitor guide", true, false, true)]);
    // the filters: by source and by text
    let f = |source: &str, text: &str| CatalogQuery {
        source: vec![source.into()],
        q: text.into(),
        ..Default::default()
    };
    assert_eq!(catalog(&t, &anna, &f("shared", "")).await.unwrap().total, 1);
    assert_eq!(catalog(&t, &anna, &f("public", "guide")).await.unwrap().total, 1);
    assert_eq!(catalog(&t, &anna, &f("public", "budget")).await.unwrap().total, 0);
    // the counts of a filter ignore that filter: with `source=mine` the three sources still show their numbers
    let c = catalog(&t, &anna, &f("mine", "")).await.unwrap();
    let src = c.facets.iter().find(|f| f.key == "source").unwrap();
    assert!(src.values.iter().any(|v| v.value == "shared" && v.count == 1));
    // a visitor has only public items: no source filter either
    assert!(v.facets.iter().all(|f| f.key != "source"), "no source filter for a visitor");
}

#[tokio::test]
async fn an_app_brings_filters_for_its_own_items() {
    let t = start().await;
    t.install("tasks").await;
    let g = t.tenant("alfa").await;
    let anna = t.member(&g, "anna").await;
    let anna = t.home(&anna).await;
    const TASKS: &str = "com.mosaikit.tasks";
    for (title, priority) in [("a", "high"), ("b", "high"), ("c", "low")] {
        let v = json!({ "title": title, "priority": priority });
        crud::create(&t, &anna, TASKS, "tasks", v.as_object().unwrap(), None).await.unwrap();
    }
    let q = |plugin: &[&str], attr: &[&str]| CatalogQuery {
        plugin: plugin.iter().map(|x| x.to_string()).collect(),
        attr: attr.iter().map(|x| x.to_string()).collect(),
        ..Default::default()
    };
    // the filters of an app appear once that app is chosen, with the count of every value
    assert!(catalog(&t, &anna, &q(&[], &[]))
        .await
        .unwrap()
        .facets
        .iter()
        .all(|f| !f.key.starts_with("attr:")));
    let c = catalog(&t, &anna, &q(&[TASKS], &[])).await.unwrap();
    let p = c.facets.iter().find(|f| f.key == "attr:priority").expect("priority filter");
    assert_eq!(p.label, "Priority");
    let counts: Vec<_> = p.values.iter().map(|v| (v.value.as_str(), v.count)).collect();
    assert_eq!(counts, [("high", 2), ("low", 1)]);
    // choosing a value narrows the list; the counts of that filter stay
    let c = catalog(&t, &anna, &q(&[TASKS], &["priority=high"])).await.unwrap();
    assert_eq!(c.total, 2);
    let p = c.facets.iter().find(|f| f.key == "attr:priority").unwrap();
    assert_eq!(p.values.len(), 2);
    // two apps chosen: no filter of an app
    let c = catalog(&t, &anna, &q(&[TASKS, NOTES], &[])).await.unwrap();
    assert!(c.facets.iter().all(|f| !f.key.starts_with("attr:")));
}
