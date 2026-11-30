//! The logic that `mosaikit-plugin gen` writes from a model (`logic = true`) runs in the kernel: the texts are trimmed, a
//! default fills what is missing, a number outside its range is refused, and an item that others point at (`on_delete =
//! "restrict"`) cannot be deleted. The plugin is generated, built to WASM and installed here, so the rules run on the same
//! database as the platform (PostgreSQL; `MOSAIKIT_TEST_BACKEND=sqlite` for SQLite). Needs the `wasm32-unknown-unknown` target.

use std::path::{Path, PathBuf};

use mosaikit_kernel::testing::{pack_dir, start, TestKernel};
use mosaikit_kernel::{crud, Caller};
use mosaikit_plugin_cli::{generate, model::Model, scaffold::NewOptions};
use serde_json::{json, Value};
use uuid::Uuid;

const ID: &str = "com.test.tracker";

const MODEL: &str = r#"logic = true
[[entity]]
name = "project"
[[entity.field]]
key = "name"
kind = "text"
required = true
[[entity]]
name = "task"
[[entity.field]]
key = "title"
kind = "text"
required = true
[[entity.field]]
key = "project"
kind = "ref"
to = "project"
on_delete = "restrict"
[[entity.field]]
key = "points"
kind = "number"
min = 1
max = 13
default = "3"
"#;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// Generates the plugin of `MODEL` in a folder of its own and builds its logic; returns the signed package.
fn package(work: &Path) -> Vec<u8> {
    let o = NewOptions {
        name: "tracker".into(),
        id: Some(ID.into()),
        into: work.to_path_buf(),
        sdk_path: Some(root().join("crates").join("plugin-sdk")),
        plugin_api_path: Some(root().join("ui").join("plugin-api")),
        ..Default::default()
    };
    let dir = generate::new_from_model(&o, &Model::parse(MODEL).expect("model")).expect("generated plugin");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let target = work.join("target");
    let out = std::process::Command::new(cargo)
        .current_dir(&dir)
        .env("CARGO_TARGET_DIR", &target)
        .env("CARGO_NET_OFFLINE", "true")
        .args(["build", "--quiet", "--target", "wasm32-unknown-unknown"])
        .output()
        .expect("cargo build of the generated plugin");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    pack_dir(&dir, Some(&target.join("wasm32-unknown-unknown").join("debug").join("tracker.wasm")))
}

fn vals(v: Value) -> serde_json::Map<String, Value> {
    v.as_object().unwrap().clone()
}

async fn create(t: &TestKernel, c: &Caller, resource: &str, v: Value) -> mosaikit_kernel::Result<Value> {
    crud::create(t, c, ID, resource, &vals(v), None).await
}

fn id_of(v: &Value) -> Uuid {
    v["id"].as_str().unwrap().parse().unwrap()
}

#[tokio::test]
async fn the_rules_of_the_model_run_in_the_kernel() {
    let work = match std::env::var_os("MOSAIKIT_TEMP") {
        Some(t) => {
            std::fs::create_dir_all(&t).unwrap();
            tempfile::Builder::new().prefix("generated-logic-").tempdir_in(t).unwrap()
        }
        None => tempfile::tempdir().unwrap(),
    };
    let pkg = package(work.path());
    let t = start().await;
    t.install_package(&pkg).await.expect("the generated plugin installs");
    let alfa = t.tenant("alfa").await;
    let c = t.home(&alfa).await;

    // the texts are trimmed; a required one that is empty after the trim is refused
    let project = create(&t, &c, "project", json!({ "name": "  Website  " })).await.unwrap();
    let shown = crud::get(&t, &c, ID, "project", id_of(&project)).await.unwrap();
    assert_eq!(shown["values"]["name"], "Website", "{shown}");
    assert!(create(&t, &c, "project", json!({ "name": "   " })).await.is_err());

    // the default fills a number that is missing; a number out of its range is refused, on create and on update
    let pid = id_of(&project).to_string();
    let task = create(&t, &c, "task", json!({ "title": "Design", "project": pid })).await.unwrap();
    assert_eq!(task["values"]["points"].as_f64(), Some(3.0), "the default of the model: {task}");
    let e = create(&t, &c, "task", json!({ "title": "Too big", "points": 14 })).await.unwrap_err();
    assert!(e.message.contains("13"), "{}", e.message);
    assert!(create(&t, &c, "task", json!({ "title": "Too small", "points": 0 })).await.is_err());
    let tid = id_of(&task);
    assert!(crud::update(&t, &c, ID, "task", tid, &vals(json!({ "points": 99 }))).await.is_err());
    let ok = crud::update(&t, &c, ID, "task", tid, &vals(json!({ "points": 8 }))).await.unwrap();
    assert_eq!(ok["values"]["points"].as_f64(), Some(8.0));

    // a project with tasks cannot be deleted; once the tasks are gone it can (the guard counts what the person can see)
    let e = crud::delete(&t, &c, ID, "project", id_of(&project)).await.unwrap_err();
    assert!(!e.message.is_empty());
    assert!(crud::get(&t, &c, ID, "project", id_of(&project)).await.is_ok(), "the project is still there");
    crud::delete(&t, &c, ID, "task", tid).await.unwrap();
    crud::delete(&t, &c, ID, "project", id_of(&project)).await.unwrap();
}
