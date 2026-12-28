//! Pages a tenant composes with blocks: a draft that nobody sees, the publication per language, and blocks that never carry
//! free HTML or an address that runs a script.

use mosaikit_kernel::tenant_pages::{self, discard, editor, publish, save_draft};
use mosaikit_kernel::testing::start;
use mosaikit_kernel::{Kind, Role};
use serde_json::json;

#[tokio::test]
async fn a_tenant_composes_its_pages_with_a_draft_and_a_publication_per_language() {
    let t = start().await;
    let g = t.tenant("alfa").await;
    let mgr = t.home(&g).await;
    mosaikit_kernel::tenancy::create_member(
        &t,
        &mgr,
        "anna",
        "Anna",
        "anna@example.org",
        "password-anna-1",
        Role::User,
    )
    .await
    .unwrap();
    let anna = t.home(&t.member(&g, "bea").await).await;
    let tenant = mgr.tenant.tenant_id;

    // only a Tenant Manager edits
    let page = json!({ "options": { "background": "soft" }, "blocks": [
        { "type": "heading", "text": "Welcome", "level": 1, "align": "center" },
        { "type": "text", "text": "Services of the city", "tone": "muted", "html": "<b>x</b>" },
        { "type": "button", "label": "Open data", "href": "https://example.org/data", "style": "outline" },
        { "type": "cards", "items": [{ "title": "Maps", "text": "Layers", "href": "#/t/alfa" }] },
        { "type": "divider" }, { "type": "spacer", "size": "l" }
    ] });
    assert_eq!(save_draft(&t, &anna, "login", "en", &page).await.unwrap_err().kind, Kind::Forbidden);
    assert_eq!(editor(&t, &anna, "login", "en").await.unwrap_err().kind, Kind::Forbidden);
    let saved = save_draft(&t, &mgr, "login", "en", &page).await.unwrap();
    // only the known fields stay: no free HTML
    assert!(!saved.to_string().contains("<b>"));
    assert_eq!(saved["options"]["background"], "soft");

    // a draft is not public
    assert!(tenant_pages::published(&t, tenant, "login", "en").await.unwrap().is_none());
    let e = editor(&t, &mgr, "login", "en").await.unwrap();
    assert!(e["draft"].is_object() && e["published"].is_null());
    publish(&t, &mgr, "login", "en").await.unwrap();
    assert_eq!(publish(&t, &mgr, "login", "en").await.unwrap_err().kind, Kind::BadRequest, "no draft left");
    let p = tenant_pages::published(&t, tenant, "login", "en").await.unwrap().unwrap();
    assert_eq!(p["blocks"][0]["text"], "Welcome");
    // another language falls back to the page for every language, which does not exist yet
    assert!(tenant_pages::published(&t, tenant, "login", "it").await.unwrap().is_none());
    save_draft(&t, &mgr, "login", "", &json!({ "blocks": [{ "type": "text", "text": "Per tutti" }] }))
        .await
        .unwrap();
    publish(&t, &mgr, "login", "").await.unwrap();
    assert_eq!(
        tenant_pages::published(&t, tenant, "login", "it").await.unwrap().unwrap()["blocks"][0]["text"],
        "Per tutti"
    );
    assert_eq!(
        tenant_pages::published(&t, tenant, "login", "en").await.unwrap().unwrap()["blocks"][0]["text"],
        "Welcome"
    );
    assert_eq!(editor(&t, &mgr, "login", "en").await.unwrap()["langs"], json!(["", "en"]));

    // what is not allowed
    for bad in [
        json!({ "blocks": [{ "type": "script", "text": "x" }] }),
        json!({ "blocks": [{ "type": "button", "label": "x", "href": "javascript:alert(1)" }] }),
        json!({ "blocks": [{ "type": "button", "label": "x", "href": "http://plain.example" }] }),
        json!({ "blocks": [{ "type": "heading", "text": "x", "level": 9 }] }),
        json!({ "blocks": [{ "type": "text", "text": "x", "tone": "red" }] }),
        json!({ "blocks": [{ "type": "text", "text": "x".repeat(2001) }] }),
        json!({ "options": { "background": "url(x)" }, "blocks": [] }),
        json!({ "blocks": (0..41).map(|_| json!({ "type": "divider" })).collect::<Vec<_>>() }),
    ] {
        assert_eq!(
            save_draft(&t, &mgr, "login", "", &bad).await.unwrap_err().kind,
            Kind::BadRequest,
            "{bad}"
        );
    }
    assert_eq!(save_draft(&t, &mgr, "nope", "", &page).await.unwrap_err().kind, Kind::NotFound);
    assert_eq!(save_draft(&t, &mgr, "login", "EN us!", &page).await.unwrap_err().kind, Kind::BadRequest);

    // taking the published page down
    discard(&t, &mgr, "login", "en", true).await.unwrap();
    assert_eq!(
        tenant_pages::published(&t, tenant, "login", "en").await.unwrap().unwrap()["blocks"][0]["text"],
        "Per tutti"
    );
    // the Home stays the one of the product; a page the tenant adds is reached from a pill of the Home
    assert_eq!(save_draft(&t, &mgr, "home", "", &page).await.unwrap_err().kind, Kind::BadRequest);
    let own = json!({ "options": { "title": "Services" }, "blocks": [{ "type": "text", "text": "Hello" }] });
    assert_eq!(save_draft(&t, &anna, "x-services", "", &own).await.unwrap_err().kind, Kind::Forbidden);
    assert_eq!(
        save_draft(&t, &mgr, "x-services", "", &json!({ "blocks": [] })).await.unwrap_err().kind,
        Kind::BadRequest,
        "a page needs a name"
    );
    assert_eq!(save_draft(&t, &mgr, "x-Bad Name", "", &own).await.unwrap_err().kind, Kind::NotFound);
    save_draft(&t, &mgr, "x-services", "", &own).await.unwrap();
    assert!(tenant_pages::published_list(&t, tenant, "en").await.unwrap().is_empty(), "a draft has no pill");
    assert_eq!(tenant_pages::manage_list(&t, &mgr).await.unwrap()[0]["published"], false);
    publish(&t, &mgr, "x-services", "").await.unwrap();
    assert_eq!(
        tenant_pages::published_list(&t, tenant, "en").await.unwrap(),
        vec![json!({ "id": "x-services", "title": "Services" })]
    );
    tenant_pages::remove(&t, &mgr, "x-services").await.unwrap();
    assert!(tenant_pages::published_list(&t, tenant, "en").await.unwrap().is_empty());
    // another tenant never sees it
    let h = t.tenant("beta").await;
    let other = t.home(&h).await;
    assert!(tenant_pages::published(&t, other.tenant.tenant_id, "login", "").await.unwrap().is_none());
}
