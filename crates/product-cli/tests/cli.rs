//! The `mosaikit-product` executable: the wizard and the flags of `new`, and a product that keeps a generated plugin.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn run(dir: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mosaikit-product"))
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("mosaikit-product starts");
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

fn temp() -> tempfile::TempDir {
    // CLAUDE.md: temporary work under MOSAIKIT_TEMP when it is set
    match std::env::var_os("MOSAIKIT_TEMP") {
        Some(t) => {
            std::fs::create_dir_all(&t).unwrap();
            tempfile::Builder::new().prefix("product-cli-").tempdir_in(t).unwrap()
        }
        None => tempfile::tempdir().unwrap(),
    }
}

fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

#[test]
fn the_wizard_makes_a_product_that_validates() {
    let d = temp();
    let answers = "acme-maps\nAcme Maps\n\nnotes files\nall\nnone\ncontacts\nit, fr\nfr\nsqlite\nAcme Corp\n30\nops@acme.example\n";
    let o = run(d.path(), &["wizard"], answers);
    assert!(o.status.success(), "{}", text(&o));
    let root = d.path().join("acme-maps");
    let dist = std::fs::read_to_string(root.join("distribution.toml")).unwrap();
    for needle in [
        "include = [\"*\", \"com.mosaikit.notes\"",
        "com.mosaikit.lang-fr",
        "[languages]",
        "default = \"fr\"",
        "[bootstrap]",
        "tenant = \"acme-corp\"",
        "[[nav_groups]]",
        "id = \"people\"",
    ] {
        assert!(dist.contains(needle), "{needle} in:\n{dist}");
    }
    assert!(!dist.contains("id = \"communication\""), "no group for the apps that are not kept");
    // the product is valid: against a base whose registry has the official plugins it keeps (no server here: the
    // policy tables are not checked)
    let base = d.path().join("base");
    std::fs::create_dir_all(base.join("registry")).unwrap();
    let ids: Vec<String> = [
        "notes",
        "files",
        "tasks",
        "projects",
        "calendar",
        "dashboard",
        "maps",
        "ai-assistant",
        "contacts",
        "approvals",
        "forms",
        "surveys",
        "polls",
        "lang-fr",
    ]
    .iter()
    .map(|a| format!("{{\"id\":\"com.mosaikit.{a}\"}}"))
    .collect();
    std::fs::write(base.join("registry/index.json"), format!("{{\"plugins\":[{}]}}", ids.join(","))).unwrap();
    let v = run(&root, &["validate", "--server", "no-such-server", "--base", base.to_str().unwrap()], "");
    assert!(v.status.success() && !text(&v).contains("not in the registry"), "{}", text(&v));
    // answers that stop half way make nothing
    let o = run(d.path(), &["wizard", "short"], "\n\nnotes\n");
    assert!(!o.status.success() && !d.path().join("short").exists(), "{}", text(&o));
}

#[test]
fn new_takes_the_same_choices_as_flags() {
    let d = temp();
    let o = run(
        d.path(),
        &[
            "new",
            "flagged",
            "--apps",
            "tasks,calendar",
            "--languages",
            "it,es",
            "--default-language",
            "es",
            "--postgres",
            "--extensions",
            "postgis",
            "--tenant",
            "Main",
            "--trial-days",
            "14",
        ],
        "",
    );
    assert!(o.status.success(), "{}", text(&o));
    let dist = std::fs::read_to_string(d.path().join("flagged/distribution.toml")).unwrap();
    for needle in [
        "com.mosaikit.tasks",
        "com.mosaikit.lang-es",
        "database = \"postgres\"",
        "postgis/postgis",
        "trial_days = 14",
        "id = \"work\"",
    ] {
        assert!(dist.contains(needle), "{needle} in:\n{dist}");
    }
    // `--apps all` keeps every app of the catalog
    let o = run(d.path(), &["new", "everything", "--apps", "all"], "");
    assert!(o.status.success(), "{}", text(&o));
    let dist = std::fs::read_to_string(d.path().join("everything/distribution.toml")).unwrap();
    assert_eq!(dist.matches("[[nav_groups]]").count(), 4);
    // what is wrong is refused and nothing is made
    for (args, why) in [
        (vec!["new", "w1", "--apps", "nope"], "unknown app"),
        (vec!["new", "w2", "--extensions", "postgis"], "need PostgreSQL"),
        (vec!["new", "w3", "--languages", "it", "--default-language", "fr"], "default language"),
    ] {
        let o = run(d.path(), &args, "");
        assert!(!o.status.success() && text(&o).contains(why), "{args:?}: {}", text(&o));
        assert!(!d.path().join(args[1]).exists());
    }
}

#[test]
fn a_product_keeps_a_plugin_made_from_a_model() {
    let d = temp();
    assert!(run(d.path(), &["new", "shop"], "").status.success());
    let root = d.path().join("shop");
    // a plugin from a model, inside the plugins of the product: what `mosaikit-plugin wizard --into plugins` makes
    let model = mosaikit_plugin_cli::model::Model::parse(
        "[[entity]]\nname = \"order\"\nviews = [\"list\", \"board\"]\n[[entity.field]]\nkey = \"title\"\nkind = \"text\"\n[[entity.field]]\nkey = \"state\"\nkind = \"choice\"\noptions = [\"new\", \"paid\"]\n",
    )
    .unwrap();
    mosaikit_plugin_cli::generate::new_from_model(
        &mosaikit_plugin_cli::scaffold::NewOptions {
            name: "orders".into(),
            id: Some("com.shop.orders".into()),
            into: root.join("plugins"),
            ..Default::default()
        },
        &model,
    )
    .unwrap();
    // validate checks the own plugins strictly: a generated plugin passes
    let v = run(&root, &["validate", "--server", "no-such-server"], "");
    assert!(v.status.success(), "{}", text(&v));
    assert!(text(&v).contains("com.shop.orders"), "the plugin is found: {}", text(&v));
}
