//! What a distribution sets in `distribution.toml` (dev kit, phase 11): defaults, locked settings, the first
//! start. The unit tests of `product.rs` cover the checks of the file; here the kernel starts with one.

use mosaikit_kernel::tenancy::levels::{self, platform_settings, set_platform, set_tenant, tenant_settings};
use mosaikit_kernel::testing::start_with;
use serde_json::{json, Map, Value};

fn map(v: Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap()
}

fn get<'a>(l: &'a [levels::Setting], key: &str) -> &'a levels::Setting {
    l.iter().find(|s| s.key == key).unwrap()
}

fn seed_file(text: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("distribution.toml");
    std::fs::write(&path, text).unwrap();
    (dir, path)
}

#[tokio::test]
async fn defaults_and_locked_settings_of_a_product() {
    let (_dir, file) = seed_file(
        "[product]\nid = \"x\"\nname = \"X\"\nversion = \"1.0.0\"\nbase = \">=1.0, <2\"\n\
         [defaults]\n\"identity.welcome\" = \"Hello from the product\"\n\"security.password_min\" = 12\n\
         [locked]\nkeys = [\"identity.footer\"]\n\
         [languages]\nenabled = [\"it\", \"en\"]\ndefault = \"it\"\n",
    );
    let t = start_with(|c| c.plugin_settings_file = Some(file.clone())).await;
    let admin = t.admin().await;
    let p = platform_settings(&t).await.unwrap();
    // the values of the product are the defaults
    assert_eq!(get(&p, "identity.welcome").value, json!("Hello from the product"));
    assert_eq!(get(&p, "identity.welcome").source, "default");
    assert_eq!(get(&p, "security.password_min").value, json!(12));
    assert_eq!(get(&p, "lang.default").value, json!("it"));
    assert_eq!(get(&p, "lang.enabled").value, json!(["it", "en"]));
    // a setting that is not locked can still be changed by the Administrator
    let v = map(json!({ "identity.welcome": "Changed" }));
    set_platform(&t, &admin, &v, &Map::new()).await.unwrap();
    assert_eq!(get(&platform_settings(&t).await.unwrap(), "identity.welcome").value, json!("Changed"));
    // a locked one cannot, and says so
    assert!(get(&p, "identity.footer").locked);
    let v = map(json!({ "identity.footer": "© me" }));
    let e = set_platform(&t, &admin, &v, &Map::new()).await.unwrap_err();
    assert_eq!(e.code(), "setting_locked", "{e}");
    // nor can a tenant
    let g = t.tenant("alfa").await;
    let manager = t.home(&g).await;
    let l = tenant_settings(&t, manager.tenant.tenant_id).await.unwrap();
    assert!(get(&l, "identity.footer").locked);
    let e = set_tenant(&t, &manager, &map(json!({ "identity.footer": "© alfa" }))).await.unwrap_err();
    assert_eq!(e.code(), "setting_locked", "{e}");
}

#[tokio::test]
async fn the_first_tenant_of_a_product() {
    let (_dir, file) = seed_file(
        "[product]\nid = \"x\"\nname = \"X\"\nversion = \"1.0.0\"\n\
         [bootstrap]\ntenant = \"work\"\ntenant_name = \"Work Co\"\ntrial_days = 30\nadmin_email = \"ops@example.com\"\n\
         [bootstrap.quota]\nstorage_mb = 2\npeople = 7\n",
    );
    let t = start_with(|c| c.plugin_settings_file = Some(file.clone())).await;
    let q = |col: &str| format!("select {col} from core.tenants where not is_system");
    let slug: String = mosaikit_db::query_scalar(q("slug").as_str()).fetch_one(&t.db).await.unwrap();
    let name: String = mosaikit_db::query_scalar(q("name").as_str()).fetch_one(&t.db).await.unwrap();
    let trial: bool =
        mosaikit_db::query_scalar(q("trial_until is not null").as_str()).fetch_one(&t.db).await.unwrap();
    assert_eq!((slug.as_str(), name.as_str(), trial), ("work", "Work Co", true));
    let email: Option<String> = mosaikit_db::query_scalar(
        "select email from core.users where username = 'admin' and is_system_admin",
    )
    .fetch_one(&t.db)
    .await
    .unwrap();
    assert_eq!(email.as_deref(), Some("ops@example.com"));
    // the quotas of the first tenant: its own, the rest inherited from the platform (no limit)
    let id: uuid::Uuid = mosaikit_db::query_scalar(q("id").as_str()).fetch_one(&t.db).await.unwrap();
    let l = mosaikit_kernel::quotas::limits(&t, id).await.unwrap();
    assert_eq!((l.storage, l.people, l.items), (Some(2 * 1_048_576), Some(7), None));
}

#[tokio::test]
async fn the_sample_tenant_of_an_identity_provider() {
    // the secret comes from the environment, never from the file
    std::env::set_var("MOSAIKIT_TEST_IDP_SECRET", "s3cret-1234");
    let (_dir, file) = seed_file(
        "[product]
id = \"x\"
name = \"X\"
version = \"1.0.0\"
         [bootstrap]
tenant = \"work\"
         [bootstrap.idp_demo]
tenant = \"idp-demo\"
tenant_name = \"IdP demo\"
         issuer = \"http://localhost:8180/realms/x\"
client_id = \"x\"
client_secret_env = \"MOSAIKIT_TEST_IDP_SECRET\"
         manager_groups = [\"x-managers\"]
user_groups = [\"x-users\"]
button_text = \"Sign in with Keycloak\"
",
    );
    let t = start_with(|c| c.plugin_settings_file = Some(file.clone())).await;
    let row = mosaikit_db::query(
        "select o.enabled, o.issuer, o.client_id, o.secret_hint, o.roles_source, o.button_text, t.name
         from core.tenant_oidc o join core.tenants t on t.id = o.tenant_id where t.slug = 'idp-demo'",
    )
    .fetch_one(&t.db)
    .await
    .unwrap();
    let (enabled, issuer, client, hint, roles, button, name): (
        bool,
        String,
        String,
        String,
        String,
        String,
        String,
    ) = (row.get(0), row.get(1), row.get(2), row.get(3), row.get(4), row.get(5), row.get(6));
    assert!(enabled);
    assert_eq!(
        (issuer.as_str(), client.as_str(), hint.as_str()),
        ("http://localhost:8180/realms/x", "x", "1234")
    );
    assert_eq!(
        (roles.as_str(), button.as_str(), name.as_str()),
        ("idp", "Sign in with Keycloak", "IdP demo")
    );
    // the first tenant is a local one, and it is not touched
    let local: i64 = mosaikit_db::query_scalar("select count(*) from core.tenant_oidc o join core.tenants t on t.id = o.tenant_id where t.slug = 'work'")
        .fetch_one(&t.db)
        .await
        .unwrap();
    assert_eq!(local, 0);
    // a second start does not make it again
    mosaikit_kernel::oidc::seed_demo(&t).await.unwrap();
    let n: i64 = mosaikit_db::query_scalar("select count(*) from core.tenants where slug = 'idp-demo'")
        .fetch_one(&t.db)
        .await
        .unwrap();
    assert_eq!(n, 1);
}

#[tokio::test]
async fn a_base_outside_the_range_of_the_product_does_not_start() {
    let (_dir, file) =
        seed_file("[product]\nid = \"x\"\nname = \"X\"\nversion = \"1.0.0\"\nbase = \">=99.0\"\n");
    let cfg =
        mosaikit_kernel::Config { plugin_settings_file: Some(file), ..mosaikit_kernel::Config::default() };
    let e = mosaikit_kernel::product::ProductPolicy::load(&cfg).unwrap_err();
    assert_eq!(e.code(), "product_base", "{e}");
    assert!(e.message.contains(">=99.0"), "{e}");
}

#[tokio::test]
async fn a_product_hides_an_app_from_the_sidebar_and_adds_a_settings_page() {
    let (_dir, file) = seed_file(
        "[product]\nid = \"x\"\nname = \"X\"\nversion = \"1.0.0\"\nbase = \">=1.0, <2\"\n\
         [[plugin_labels]]\nplugin = \"com.mosaikit.notes\"\nhidden = true\nsettings_page = \"keys\"\n",
    );
    let t = start_with(|c| c.plugin_settings_file = Some(file.clone())).await;
    t.install("notes").await;
    let p = t.plugins.get("com.mosaikit.notes").unwrap();
    // the name stays the plugin's own; the view tells the shell to leave the app out of the sidebar
    assert_eq!(p.manifest.name, "Notes");
    let v = serde_json::to_value(mosaikit_kernel::plugins::PluginView::of(&t.cfg, &p)).unwrap();
    assert_eq!(v["nav_hidden"], true);
    assert_eq!(v["settings_page"], "keys");
}

#[tokio::test]
async fn a_product_names_an_official_app_in_every_language() {
    let (_dir, file) = seed_file(
        "[product]\nid = \"x\"\nname = \"X\"\nversion = \"1.0.0\"\nbase = \">=1.0, <2\"\n\
         [[plugin_labels]]\nplugin = \"com.mosaikit.notes\"\nlabel = \"Memos\"\n\
         [plugin_labels.i18n.it]\nlabel = \"Appunti\"\n",
    );
    let t = start_with(|c| c.plugin_settings_file = Some(file.clone())).await;
    t.install("notes").await;
    let m = &t.plugins.get("com.mosaikit.notes").unwrap().manifest;
    assert_eq!(m.name, "Memos");
    // the name wins over the manifest's own translation and over a language without one of its own
    assert_eq!(m.localized("it").name, "Appunti");
    assert_eq!(m.localized("it").contribution.label, "Appunti");
    assert_eq!(m.localized("fr").name, "Memos");
    assert_eq!(m.localized("en").contribution.label, "Memos");
}

#[tokio::test]
async fn a_product_brings_its_own_release_notes() {
    let (dir, file) = seed_file(
        "[product]\nid = \"x\"\nname = \"X\"\nversion = \"0.3.2\"\nbase = \">=1.0, <2\"\n\
         [about]\nchangelog = \"CHANGELOG.md\"\nchangelog_it = \"notes/CHANGELOG.it.md\"\n",
    );
    std::fs::write(dir.path().join("CHANGELOG.md"), "## 0.3.2\n\n- a fix\n").unwrap();
    std::fs::create_dir(dir.path().join("notes")).unwrap();
    std::fs::write(dir.path().join("notes").join("CHANGELOG.it.md"), "## 0.3.2\n\n- una correzione\n")
        .unwrap();
    let t = start_with(|c| c.plugin_settings_file = Some(file.clone())).await;
    assert_eq!(t.k.product.notes.en.as_deref(), Some("## 0.3.2\n\n- a fix\n"));
    assert!(t.k.product.notes.it.as_deref().unwrap().contains("una correzione"));
}

#[test]
fn the_files_of_the_release_notes_stay_inside_the_folder_of_the_product() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("CHANGELOG.md"), "## 1.0.0\n").unwrap();
    assert!(mosaikit_kernel::product::read_notes(dir.path(), "changelog", "CHANGELOG.md").is_ok());
    for bad in ["../CHANGELOG.md", "/etc/passwd", "", "a/../CHANGELOG.md", "missing.md"] {
        let e = mosaikit_kernel::product::read_notes(dir.path(), "changelog", bad).unwrap_err();
        assert!(e.to_string().contains("[about] changelog"), "{bad}: {e}");
    }
}
