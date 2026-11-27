//! A field with `references` holds the id of an item of another resource of the plugin: the kernel refuses what is not
//! one. Run with `MOSAIKIT_TEST_BACKEND=sqlite` for SQLite.

use std::collections::BTreeMap;

use mosaikit_kernel::testing::{start, test_key, TestKernel};
use mosaikit_kernel::{crud, Caller};
use serde_json::{json, Value};

const REL: &str = "com.test.relations";

const MANIFEST: &str = r#"id = "com.test.relations"
name = "Relations"
version = "1.0.0"
[contribution]
icon = "x"
label = "Relations"
[requires]
mosaikit = ">=1.0"
[[resources]]
name = "project"
fields = [{ key = "name", kind = "text" }]
[[resources]]
name = "task"
fields = [{ key = "title", kind = "text" }, { key = "project", kind = "text", hidden = true, references = "project" }]
"#;

async fn install(t: &TestKernel) {
    let mut files = BTreeMap::new();
    files.insert("plugin.toml".to_string(), MANIFEST.as_bytes().to_vec());
    let pkg = mosaikit_mskp::pack(&files, Some(&test_key())).unwrap();
    t.install_package(&pkg).await.unwrap();
}

fn vals(v: Value) -> serde_json::Map<String, Value> {
    v.as_object().unwrap().clone()
}

async fn make(t: &TestKernel, c: &Caller, resource: &str, v: Value) -> String {
    crud::create(t, c, REL, resource, &vals(v), None).await.unwrap()["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_relation_must_point_at_an_item_the_person_can_read() {
    let t = start().await;
    install(&t).await;
    let alfa = t.tenant("alfa").await;
    let a = t.home(&alfa).await;
    let beta = t.tenant("beta").await;
    let b = t.home(&beta).await;

    let project = make(&t, &a, "project", json!({ "name": "P" })).await;
    let foreign = make(&t, &b, "project", json!({ "name": "Not yours" })).await;

    // an item that exists, none at all
    let ok = make(&t, &a, "task", json!({ "title": "t", "project": project })).await;
    make(&t, &a, "task", json!({ "title": "free" })).await;

    // a made-up id, a word, an id of another tenant, and the id of an item of another kind: refused on create and update
    let ghost = uuid::Uuid::new_v4().to_string();
    let a_task = ok.clone();
    for bad in [ghost.as_str(), "not-an-id", foreign.as_str(), a_task.as_str()] {
        let e = crud::create(&t, &a, REL, "task", &vals(json!({ "title": "x", "project": bad })), None)
            .await
            .unwrap_err();
        assert!(e.message.contains("no such item"), "{bad}: {e}");
        let e = crud::update(&t, &a, REL, "task", ok.parse().unwrap(), &vals(json!({ "project": bad })))
            .await
            .unwrap_err();
        assert!(e.message.contains("no such item"), "{bad}: {e}");
    }

    // the relation can be cleared and changed to another item
    let other = make(&t, &a, "project", json!({ "name": "Q" })).await;
    crud::update(&t, &a, REL, "task", ok.parse().unwrap(), &vals(json!({ "project": other }))).await.unwrap();
    crud::update(&t, &a, REL, "task", ok.parse().unwrap(), &vals(json!({ "project": Value::Null })))
        .await
        .unwrap();

    // an item in the trash: it cannot be chosen, but the relations it already has stay and can be edited around
    crud::update(&t, &a, REL, "task", ok.parse().unwrap(), &vals(json!({ "project": project })))
        .await
        .unwrap();
    crud::delete(&t, &a, REL, "project", project.parse().unwrap()).await.unwrap();
    crud::update(&t, &a, REL, "task", ok.parse().unwrap(), &vals(json!({ "title": "renamed" })))
        .await
        .unwrap();
    let e = crud::create(&t, &a, REL, "task", &vals(json!({ "title": "y", "project": project })), None)
        .await
        .unwrap_err();
    assert!(e.message.contains("no such item"), "{e}");
}
