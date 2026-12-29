//! The metadata sheet of an item: a base profile, fields a plugin adds, checks, and a public version that follows the
//! publication of the item.

use mosaikit_kernel::publication_review::{self as review, ListFilter};
use mosaikit_kernel::tenancy::{anonymous, set_settings};
use mosaikit_kernel::testing::{pack_dir, start};
use mosaikit_kernel::{crud, metadata, public_home, Kind};
use serde_json::{json, Value};
use uuid::Uuid;

const ID: &str = "com.example.sheets";

fn package() -> Vec<u8> {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("plugin.toml"),
        r#"
id = "com.example.sheets"
name = "Sheets"
version = "1.0.0"
kind = "app"
description = "Items with a profile"
public_read = true
[requires]
mosaikit = ">=1.6, <2"
api = 1
[contribution]
icon = "S"
label = "Sheets"
[[resources]]
name = "sheets"
label = "Sheets"
title_field = "title"
fields = [ { key = "title", label = "Title", kind = "text", required = true } ]
[[metadata]]
resource = "sheets"
fields = [
  { key = "series", label = "Series", kind = "choice", options = ["A", "B"], required = true },
  { key = "scale", label = "Scale", kind = "number" },
]
[ui]
entry = "index.html"
"#,
    )
    .unwrap();
    std::fs::create_dir_all(dir.path().join("ui")).unwrap();
    std::fs::write(dir.path().join("ui").join("index.html"), "<!doctype html><title>s</title>").unwrap();
    pack_dir(dir.path(), None)
}

fn obj(v: Value) -> serde_json::Map<String, Value> {
    v.as_object().unwrap().clone()
}

#[tokio::test]
async fn a_sheet_is_checked_and_its_public_version_follows_the_publication() {
    let t = start().await;
    t.install_package(&package()).await.unwrap();
    let g = t.tenant("alfa").await;
    let mgr = t.home(&g).await;
    let anna = t.member(&g, "anna").await;
    let anna = t.home(&anna).await;
    let bruno = t.member(&g, "bruno").await;
    let bruno = t.home(&bruno).await;
    let mut s = mgr.tenant.settings.clone();
    s.public_access_enabled = true;
    set_settings(&t, &mgr, &s).await.unwrap();
    let (mgr, anna, bruno) = (
        t.caller(&mgr.user, "alfa").await,
        t.caller(&anna.user, "alfa").await,
        t.caller(&bruno.user, "alfa").await,
    );
    let anon = anonymous(&t, "alfa").await.unwrap();

    let row = crud::create(&t, &anna, ID, "sheets", &obj(json!({ "title": "roads" })), None).await.unwrap();
    let id: Uuid = row["id"].as_str().unwrap().parse().unwrap();

    // the profile: the base fields and the ones of the plugin
    let m = metadata::get(&t, &anna, id).await.unwrap();
    let keys: Vec<&str> =
        m["profile"]["fields"].as_array().unwrap().iter().map(|f| f["key"].as_str().unwrap()).collect();
    assert_eq!(&keys[..3], ["keywords", "licence", "contact_name"]);
    assert_eq!(&keys[keys.len() - 2..], ["series", "scale"]);
    assert_eq!(m["can_edit"], true);
    // somebody who has no access sees nothing, and a person who can only read cannot change it
    assert_eq!(metadata::get(&t, &bruno, id).await.unwrap_err().kind, Kind::NotFound);

    // checks: language, email, address, a bad box, an unknown field, an option that does not exist
    for bad in [
        json!({ "language": "Italian, English" }),
        json!({ "contact_email": "nobody" }),
        json!({ "contact_url": "ftp://x" }),
        json!({ "bbox": [1, 2, 3] }),
        json!({ "colour": "red" }),
        json!({ "series": "C" }),
    ] {
        assert_eq!(metadata::put(&t, &anna, id, &obj(bad)).await.unwrap_err().kind, Kind::BadRequest);
    }
    let sheet = json!({ "licence": "All the roads", "keywords": "roads, transport", "language": "it en",
        "contact_email": "gis@example.org", "created": "2024-01-31", "bbox": [6, 36, 19, 47], "scale": 25000 });
    let m = metadata::put(&t, &anna, id, &obj(sheet)).await.unwrap();
    assert_eq!(m["data"]["keywords"], json!(["roads", "transport"]));
    assert_eq!(m["data"]["language"], "it, en");

    // a field the plugin marks required has to be filled before the item is published
    assert_eq!(public_home::publish(&t, &anna, id).await.unwrap_err().code(), "metadata_incomplete");
    let mut full = m["data"].as_object().unwrap().clone();
    full.insert("series".into(), json!("A"));
    metadata::put(&t, &anna, id, &full).await.unwrap();
    public_home::publish(&t, &anna, id).await.unwrap();

    // the visitor reads the public version (and cannot change anything)
    let v = metadata::get(&t, &anon, id).await.unwrap();
    assert_eq!((v["data"]["licence"].as_str(), v["can_edit"].clone()), (Some("All the roads"), json!(false)));
    assert_eq!(v["published"]["version"], 1);
    assert_eq!(metadata::put(&t, &anon, id, &full).await.unwrap_err().kind, Kind::Forbidden);

    // without review a change is public at once, as a new version
    full.insert("licence".into(), json!("Roads of Italy"));
    metadata::put(&t, &anna, id, &full).await.unwrap();
    let v = metadata::get(&t, &anon, id).await.unwrap();
    assert_eq!(
        (v["data"]["licence"].as_str(), v["published"]["version"].clone()),
        (Some("Roads of Italy"), json!(2))
    );

    // with review it waits: the visitor keeps the approved version
    let mut s = mgr.tenant.settings.clone();
    s.publication_review_required = true;
    set_settings(&t, &mgr, &s).await.unwrap();
    let (mgr, anna) = (t.caller(&mgr.user, "alfa").await, t.caller(&anna.user, "alfa").await);
    full.insert("licence".into(), json!("Roads, revised"));
    full.insert("keywords".into(), json!("roads, transport, revised"));
    metadata::put(&t, &anna, id, &full).await.unwrap();
    let v = metadata::get(&t, &anon, id).await.unwrap();
    assert_eq!(v["data"]["licence"], "Roads of Italy");
    let todo = review::list(&t, &mgr, &ListFilter::default()).await.unwrap();
    assert_eq!((todo.total, todo.items[0].request_type.as_str()), (1, "change"));
    review::decide(&t, &mgr, todo.items[0].id, true, "").await.unwrap();
    let v = metadata::get(&t, &anon, id).await.unwrap();
    assert_eq!(
        (v["data"]["licence"].as_str(), v["published"]["version"].clone()),
        (Some("Roads, revised"), json!(3))
    );

    // the Home search reads the title and the sheet: a visitor the public version, never a draft
    let n = |c: &mosaikit_kernel::Caller, q: &str| {
        let (t, c, q) = (&t, c.clone(), q.to_string());
        async move {
            let query = mosaikit_kernel::catalog::CatalogQuery { q, ..Default::default() };
            mosaikit_kernel::catalog::catalog(t, &c, &query).await.unwrap().total
        }
    };
    assert_eq!((n(&anon, "roads").await, n(&anon, "transport").await, n(&anon, "revised").await), (1, 1, 1));
    full.insert("keywords".into(), json!("roads, transport, revised, secret"));
    metadata::put(&t, &anna, id, &full).await.unwrap();
    assert_eq!((n(&anon, "secret").await, n(&anna, "secret").await), (0, 1));

    // withdrawn from the Home: no public version, and the visitor cannot see the item
    public_home::unpublish(&t, &anna, id, None).await.unwrap();
    assert_eq!(metadata::get(&t, &anon, id).await.unwrap_err().kind, Kind::NotFound);
    assert_eq!(metadata::get(&t, &anna, id).await.unwrap()["published"], Value::Null);
}

#[tokio::test]
async fn a_plugin_changes_some_fields_and_keeps_the_others() {
    let t = start().await;
    t.install_package(&package()).await.unwrap();
    let g = t.tenant("alfa").await;
    let anna = t.member(&g, "anna").await;
    let anna = t.home(&anna).await;
    let anna = t.caller(&anna.user, "alfa").await;
    let row = crud::create(&t, &anna, ID, "sheets", &obj(json!({ "title": "roads" })), None).await.unwrap();
    let id: Uuid = row["id"].as_str().unwrap().parse().unwrap();

    metadata::put(&t, &anna, id, &obj(json!({ "licence": "All the roads", "scale": 25000 }))).await.unwrap();
    let m = metadata::merge(&t, &anna, id, &obj(json!({ "series": "B", "scale": null }))).await.unwrap();
    assert_eq!(m["data"]["licence"], "All the roads");
    assert_eq!(m["data"]["series"], "B");
    assert!(m["data"].get("scale").is_none());
    // the checks are the ones of a person's save
    let e = metadata::merge(&t, &anna, id, &obj(json!({ "series": "C" }))).await.unwrap_err();
    assert_eq!(e.kind, Kind::BadRequest);
}
