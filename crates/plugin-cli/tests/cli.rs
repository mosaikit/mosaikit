//! The `mosaikit-plugin` executable against temporary folders: new, validate, pack, sign, build, test.
//! Nothing here knows the layout of the repository, except where the SDK is (the plugin takes it by path,
//! as the SDK is not published yet).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn tool(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mosaikit-plugin"))
        .current_dir(dir)
        .args(args)
        // everything is in the cache of the machine: the tests do not need the network
        .env("CARGO_NET_OFFLINE", "true")
        .env_remove("CARGO_TARGET_DIR")
        .env_remove("MOSAIKIT_SIGNING_KEY")
        .env_remove("MOSAIKIT_SIGNING_KEY_FILE")
        .output()
        .expect("mosaikit-plugin starts")
}

fn ok(dir: &Path, args: &[&str]) -> String {
    let o = tool(dir, args);
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(o.status.success(), "{args:?} failed:\n{out}\n{}", String::from_utf8_lossy(&o.stderr));
    out
}

fn temp() -> tempfile::TempDir {
    // CLAUDE.md: temporary work under MOSAIKIT_TEMP when it is set
    match std::env::var_os("MOSAIKIT_TEMP") {
        Some(t) => {
            std::fs::create_dir_all(&t).unwrap();
            tempfile::Builder::new().prefix("plugin-cli-").tempdir_in(t).unwrap()
        }
        None => tempfile::tempdir().unwrap(),
    }
}

fn sdk() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("plugin-sdk")
}

#[test]
fn new_validate_pack_sign_without_a_build() {
    let d = temp();
    let w = d.path();
    ok(w, &["new", "demo", "--id", "com.test.demo", "--no-logic", "--no-ui"]);
    let plugin = w.join("demo");
    assert!(plugin.join("plugin.toml").is_file() && plugin.join(".gitignore").is_file());

    ok(w, &["keygen", "--out", "publisher.key"]);
    // a key is never overwritten
    assert!(!tool(w, &["keygen", "--out", "publisher.key"]).status.success());

    assert!(ok(&plugin, &["validate"]).contains("0 error(s), 0 warning(s)"));
    let packed = ok(&plugin, &["pack", "--no-build", "--key", "../publisher.key"]);
    assert!(packed.contains("com.test.demo-0.1.0.mskp") && packed.contains("sha256"));
    let mskp = plugin.join("dist").join("com.test.demo-0.1.0.mskp");
    assert!(ok(w, &["validate", mskp.to_str().unwrap()]).contains("signature valid"));

    // signed again with a second key: another publisher, same content
    ok(w, &["keygen", "--out", "second.key"]);
    let before = std::fs::read(&mskp).unwrap();
    ok(w, &["sign", mskp.to_str().unwrap(), "--key", "second.key"]);
    assert_ne!(before, std::fs::read(&mskp).unwrap());
    assert!(ok(w, &["validate", mskp.to_str().unwrap()]).contains("signature valid"));

    // a broken manifest stops `pack` and fails `validate` with the exit code 1
    std::fs::write(plugin.join("plugin.toml"), "id = \"x\"\n").unwrap();
    assert_eq!(tool(&plugin, &["validate"]).status.code(), Some(1));
    assert!(!tool(&plugin, &["pack", "--no-build", "--key", "../publisher.key"]).status.success());
}

#[test]
fn doctor_dev_and_install_say_what_they_do() {
    let d = temp();
    let o = tool(d.path(), &["doctor"]);
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("rustc") && out.contains("wasm32 target") && out.contains("node"), "{out}");
    // `dev` without a server executable says where to get it and exits with 1; it builds nothing first
    let o = Command::new(env!("CARGO_BIN_EXE_mosaikit-plugin"))
        .current_dir(d.path())
        .args(["new", "devdemo", "--no-logic", "--no-ui"])
        .output()
        .unwrap();
    assert!(o.status.success());
    // the tool is copied to an empty folder: in a build folder of Cargo the server stands next to it
    let alone =
        d.path().join("alone").join(if cfg!(windows) { "mosaikit-plugin.exe" } else { "mosaikit-plugin" });
    std::fs::create_dir_all(alone.parent().unwrap()).unwrap();
    std::fs::copy(env!("CARGO_BIN_EXE_mosaikit-plugin"), &alone).unwrap();
    // a parallel test may fork while the copy is still open for writing: Linux answers "text file busy" (ETXTBSY), try again
    let mut tries = 0;
    let o = loop {
        match Command::new(&alone)
            .current_dir(d.path().join("devdemo"))
            .args(["dev", "--no-open"])
            .env_remove("MOSAIKIT_SERVER_BIN")
            .output()
        {
            Err(e) if e.raw_os_error() == Some(26) && tries < 20 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            r => break r.unwrap(),
        }
    };
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("--server") && err.contains("MOSAIKIT_SERVER_BIN"), "{err}");
    let o = Command::new(env!("CARGO_BIN_EXE_mosaikit-plugin"))
        .current_dir(d.path().join("devdemo"))
        .args(["dev", "--server", "nowhere/mosaikit-server"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&o.stderr).contains("does not exist"));
    // install needs a package and an Administrator before it sends anything
    let o = tool(d.path(), &["install", "nothing.mskp", "--server", "http://127.0.0.1:9"]);
    assert!(!o.status.success());
}

#[test]
fn new_build_pack_validate_with_logic() {
    let d = temp();
    let w = d.path();
    let sdk = sdk();
    ok(w, &["new", "weather", "--id", "com.test.weather", "--no-ui", "--sdk-path", sdk.to_str().unwrap()]);
    let plugin = w.join("weather");
    ok(w, &["keygen", "--out", "k.key"]);

    ok(&plugin, &["build", "--release"]);
    assert!(plugin.join("target/wasm32-unknown-unknown/release/weather.wasm").is_file());

    ok(&plugin, &["pack", "--release", "--no-build", "--key", "../k.key"]);
    let mskp = plugin.join("dist").join("com.test.weather-0.1.0.mskp");
    let report = ok(w, &["validate", mskp.to_str().unwrap()]);
    assert!(report.contains("0 error(s)") && report.contains("signature valid"), "{report}");

    // the tests of the logic run natively with the mock host of the SDK
    ok(&plugin, &["test"]);
}

/// The kit as the release builds it (phase 7): the SDK as the unpacked crate that `cargo package` makes, the UI package
/// as the unpacked tarball of `npm pack`. Nothing of the checkout is used by the plugins below except these two folders.
fn kit(root: &Path) -> PathBuf {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let kit = root.join("kit");
    let packed = root.join("packed");
    std::fs::create_dir_all(&packed).unwrap();
    let st = Command::new("cargo")
        .current_dir(&repo)
        .env("CARGO_TARGET_DIR", root.join("pkg-target"))
        .args(["package", "-p", "mosaikit-plugin-sdk", "--allow-dirty", "--no-verify", "--offline", "-q"])
        .status()
        .expect("cargo package");
    assert!(st.success(), "cargo package");
    let krate = root.join("pkg-target").join("package").join("mosaikit-plugin-sdk-1.0.0.crate");
    untar(&krate, &kit);
    std::fs::rename(kit.join("mosaikit-plugin-sdk-1.0.0"), kit.join("sdk")).unwrap();

    let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };
    let out = Command::new(npm)
        .current_dir(&packed)
        .args([
            "pack",
            repo.join("ui").join("plugin-api").to_str().unwrap(),
            "--pack-destination",
            ".",
            "--silent",
        ])
        .output()
        .expect("npm pack");
    assert!(out.status.success(), "npm pack: {}", String::from_utf8_lossy(&out.stderr));
    let tgz = std::fs::read_dir(&packed)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|e| e == "tgz"))
        .expect("the tarball of @mosaikit/plugin-api");
    untar(&tgz, &kit);
    std::fs::rename(kit.join("package"), kit.join("plugin-api")).unwrap();
    kit
}

fn untar(archive: &Path, into: &Path) {
    std::fs::create_dir_all(into).unwrap();
    let st = Command::new("tar")
        .args(["-xzf", archive.to_str().unwrap(), "-C", into.to_str().unwrap()])
        .status()
        .expect("tar");
    assert!(st.success(), "tar {}", archive.display());
}

/// Every variant and the three examples, made from the archives of the kit, then built, tested, packed and validated
/// (about two minutes: it installs the UI packages and builds the logic of four plugins). No Mosaikit checkout is read.
#[test]
fn every_variant_builds_and_packs_from_the_kit() {
    let d = temp();
    let w = d.path();
    let kit = kit(w);
    let kit_s = kit.to_str().unwrap().to_string();
    ok(w, &["keygen", "--out", "k.key"]);

    // (name, args of `new`, has something to build)
    let cases: [(&str, &[&str], bool); 8] = [
        ("e-todo", &["--example", "todo"], true),
        ("e-insights", &["--example", "insights"], true),
        ("v-ui", &["--variant", "ui"], true),
        ("v-service", &["--variant", "service"], true),
        ("e-priority", &["--example", "note-priority"], false),
        ("v-extension", &["--variant", "extension"], false),
        ("lang-fr", &["--variant", "language"], false),
        ("v-layout", &["--variant", "layout"], false),
    ];
    for (name, extra, build) in cases {
        let mut args = vec!["new", name, "--kit", kit_s.as_str()];
        args.extend_from_slice(extra);
        ok(w, &args);
        let plugin = w.join(name);
        let id = format!("com.example.{name}");
        if build {
            ok(&plugin, &["test"]);
            ok(&plugin, &["pack", "--release", "--key", "../k.key"]);
        } else {
            assert!(ok(&plugin, &["validate"]).contains("0 error(s), 0 warning(s)"), "{name}");
            ok(&plugin, &["pack", "--no-build", "--key", "../k.key"]);
        }
        let mskp = plugin.join("dist").join(format!("{id}-0.1.0.mskp"));
        let report = ok(w, &["validate", mskp.to_str().unwrap()]);
        assert!(report.contains("0 error(s)") && report.contains("signature valid"), "{name}: {report}");
    }
    // the UI of the examples is in the package, built from the vendored @mosaikit/plugin-api
    assert!(
        w.join("e-todo/ui/dist/index.html").is_file() && w.join("e-insights/ui/dist/index.html").is_file()
    );
    assert!(w.join("e-todo/target/wasm32-unknown-unknown/release/e_todo.wasm").is_file());
}

// ------------------------------------------------------------------ the conformance suite (`validate --strict`)

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures")
}

fn copy_over(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if src.is_dir() {
            copy_over(&src, &dst);
        } else {
            std::fs::copy(&src, &dst).unwrap();
        }
    }
}

/// The good fixture, with the files of a broken case laid over it.
fn fixture(case: Option<&str>) -> tempfile::TempDir {
    let d = temp();
    copy_over(&fixtures().join("good"), d.path());
    if let Some(c) = case {
        copy_over(&fixtures().join("broken").join(c), d.path());
    }
    d
}

fn strict(dir: &Path) -> (bool, String) {
    let o = tool(dir, &["validate", "--strict"]);
    (o.status.success(), String::from_utf8_lossy(&o.stdout).to_string())
}

#[test]
fn the_good_fixture_passes_the_strict_suite() {
    let d = fixture(None);
    let (ok, out) = strict(d.path());
    assert!(ok && out.contains("0 error(s)"), "{out}");
    assert!(
        out.contains("migrations checked for PostgreSQL and for SQLite") && out.contains("layout contract"),
        "{out}"
    );
    // the plain validate stays as it was: no conformance report
    assert!(!ok_plain(d.path()).contains("layout contract"));
}

fn ok_plain(dir: &Path) -> String {
    ok(dir, &["validate"])
}

#[test]
fn the_broken_fixtures_fail_the_strict_suite() {
    for (case, expected) in [
        ("undeclared-notify", "[permissions] notify is not set"),
        ("unused-permission", "files_read is set but the logic never reads the Files area"),
        ("hook-not-registered", "registers no hook of it"),
        ("migration-drop", "is irreversible"),
        ("migration-gap", "002 is expected"),
        ("migration-other-schema", "migrations/002_core.sql"),
        ("ui-outside", "outside origin"),
        ("i18n-incomplete", "[i18n.it] is incomplete"),
        ("crud-layout", "which [[resources]] does not declare"),
        ("no-metadata", "no description"),
    ] {
        let d = fixture(Some(case));
        let (ok, out) = strict(d.path());
        assert!(!ok && out.contains(expected), "{case}: expected `{expected}` in\n{out}");
    }
    // the inline script and the missing style are found too
    let (_, out) = strict(fixture(Some("ui-outside")).path());
    assert!(out.contains("inline script"), "{out}");
    let (_, out) = strict(fixture(Some("crud-layout")).path());
    assert!(out.contains("style.css") && out.contains("connect()"), "{out}");
}

#[test]
fn the_official_plugins_pass_the_strict_suite() {
    // the repository of the official plugins sits next to this one (CLAUDE.md); without it there is nothing to check
    let plugins =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..").join("mosaikit-plugins");
    if !plugins.join("notes").join("plugin.toml").is_file() {
        eprintln!("mosaikit-plugins is not next to this repository: skipped");
        return;
    }
    let mut failed = Vec::new();
    for e in std::fs::read_dir(&plugins).unwrap().flatten() {
        if e.path().join("plugin.toml").is_file() {
            let (ok, out) = strict(&e.path());
            if !ok {
                failed.push(out);
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

// ---- the generator: model, `new --model`, `wizard`, `gen`, `add` ----

const MODEL: &str = r#"
languages = ["it"]

[[entity]]
name = "project"
label = "Projects"
views = ["list", "board"]
[entity.i18n.it]
label = "Progetti"
fields = { name = "Nome", status = "Stato" }
options.status = { draft = "bozza", active = "attivo" }
[[entity.field]]
key = "name"
kind = "text"
required = true
[[entity.field]]
key = "status"
kind = "choice"
options = ["draft", "active"]

[[entity]]
name = "task"
label = "Tasks"
views = ["list", "cards"]
due_field = "due"
done_field = "done"
[[entity.field]]
key = "title"
kind = "text"
required = true
[[entity.field]]
key = "project"
kind = "ref"
to = "project"
[[entity.field]]
key = "due"
kind = "date"
[[entity.field]]
key = "done"
kind = "bool"
"#;

fn tool_stdin(dir: &Path, args: &[&str], input: &str) -> Output {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = Command::new(env!("CARGO_BIN_EXE_mosaikit-plugin"))
        .current_dir(dir)
        .args(args)
        .env("CARGO_NET_OFFLINE", "true")
        .env_remove("CARGO_TARGET_DIR")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("mosaikit-plugin starts");
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

#[test]
fn a_plugin_made_from_a_model_validates_strictly_and_gen_is_stable() {
    let d = temp();
    let w = d.path();
    std::fs::write(w.join("m.toml"), MODEL).unwrap();
    ok(w, &["new", "tracker", "--id", "com.test.tracker", "--model", "m.toml"]);
    let p = w.join("tracker");

    // the manifest has the resources, the navigation, the KPIs and the Italian texts; the folder has the model and the pages
    let manifest = read(&p.join("plugin.toml"));
    for needle in [
        "name = \"project\"",
        "name = \"task\"",
        "[[nav]]",
        "kpi_project_by_status",
        "[i18n.it.resources.project]",
        "hidden = true",
    ] {
        assert!(manifest.contains(needle), "{needle} in:\n{manifest}");
    }
    assert!(!manifest.contains("# CRUD resource"), "the sample resource of the template is gone");
    for f in [
        "plugin.model.toml",
        "migrations/001_project_kpi.sql",
        "migrations/002_task_kpi.sql",
        "ui/src/main.ts",
        "ui/src/custom.ts",
        "ui/src/generated/entities.ts",
        "ui/src/generated/entities.test.ts",
    ] {
        assert!(p.join(f).is_file(), "{f}");
    }
    assert!(
        !p.join("migrations/001_kpi.sql").exists() && !p.join("ui/src/i18n.ts").exists(),
        "the samples are gone"
    );
    // it passes the whole conformance suite: SQL guard on both databases, i18n coverage, permissions, UI rules
    let v = ok(&p, &["validate", "--strict"]);
    assert!(v.contains("0 error(s)"), "{v}");

    // gen again changes nothing; what the developer wrote survives
    std::fs::write(p.join("ui/src/custom.ts"), "export const overrides = { task: { columns: ['title'] } }\n")
        .unwrap();
    let mut head = read(&p.join("plugin.toml"));
    head = head.replace("author = \"Your name\"", "author = \"Me\"");
    std::fs::write(p.join("plugin.toml"), &head).unwrap();
    let before = (
        read(&p.join("plugin.toml")),
        read(&p.join("ui/src/generated/entities.ts")),
        read(&p.join("migrations/002_task_kpi.sql")),
    );
    ok(&p, &["gen"]);
    assert_eq!(
        before,
        (
            read(&p.join("plugin.toml")),
            read(&p.join("ui/src/generated/entities.ts")),
            read(&p.join("migrations/002_task_kpi.sql"))
        )
    );
    assert!(read(&p.join("ui/src/custom.ts")).contains("columns: ['title']"), "custom.ts is never rewritten");
    assert!(read(&p.join("plugin.toml")).contains("author = \"Me\""));
}

#[test]
fn add_changes_the_model_and_only_adds_to_the_database_side() {
    let d = temp();
    let w = d.path();
    std::fs::write(w.join("m.toml"), MODEL).unwrap();
    ok(w, &["new", "tracker", "--id", "com.test.tracker", "--model", "m.toml"]);
    let p = w.join("tracker");
    let first = read(&p.join("migrations/002_task_kpi.sql"));

    // a field with a choice: the manifest, the UI data and a new migration for the new KPI view
    ok(&p, &["add", "field", "task", "state:choice:open|closed"]);
    assert!(read(&p.join("plugin.model.toml")).contains("state"));
    assert!(read(&p.join("plugin.toml")).contains("\"state\""));
    assert!(read(&p.join("migrations/003_task_kpi.sql")).contains("kpi_task_by_state"));
    assert_eq!(
        read(&p.join("migrations/002_task_kpi.sql")),
        first,
        "a migration that exists is never edited"
    );

    // a new entity with a relation to an existing one
    ok(&p, &["add", "entity", "note", "--field", "title:text!", "--field", "task:ref:task"]);
    assert!(read(&p.join("plugin.toml")).contains("name = \"note\""));
    assert!(read(&p.join("ui/src/generated/entities.ts")).contains("\"note\""));
    assert!(ok(&p, &["validate", "--strict"]).contains("0 error(s)"));

    // a wrong change is refused and the model stays as it was
    let model = read(&p.join("plugin.model.toml"));
    for args in [
        &["add", "field", "task", "x:ref:ghost"][..],
        &["add", "field", "task", "title:text"],
        &["add", "entity", "task", "--field", "t:text"],
    ] {
        assert!(!tool(&p, args).status.success(), "{args:?}");
    }
    assert_eq!(read(&p.join("plugin.model.toml")), model);
}

#[test]
fn the_wizard_makes_the_same_plugin_from_answers() {
    let d = temp();
    let w = d.path();
    let answers = "tracker\ncom.test.tracker\nit\n\nproject\n\nname:text!\nstatus:choice:draft|active\n\nlist,board\n\ntask\n\ntitle:text!\nproject:ref:project\n\ncards\n\n";
    let o = tool_stdin(w, &["wizard"], answers);
    assert!(
        o.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    let p = w.join("tracker");
    assert!(read(&p.join("plugin.model.toml")).contains("name = \"project\""));
    assert!(read(&p.join("plugin.toml")).contains("id = \"com.test.tracker\""));
    assert!(ok(&p, &["validate", "--strict"]).contains("0 error(s)"));
    // a script that stops half way creates nothing
    let o = tool_stdin(w, &["wizard", "short"], "\n\n\nthing\n\ntitle:text\n");
    assert!(!o.status.success() && !w.join("short").exists());
}

#[test]
fn a_bad_model_is_refused_before_anything_is_made() {
    let d = temp();
    let w = d.path();
    std::fs::write(
        w.join("bad.toml"),
        "[[entity]]\nname = \"a\"\n[[entity.field]]\nkey = \"r\"\nkind = \"ref\"\nto = \"ghost\"\n",
    )
    .unwrap();
    let o = tool(w, &["new", "bad", "--model", "bad.toml"]);
    assert!(!o.status.success() && !w.join("bad").exists());
    assert!(String::from_utf8_lossy(&o.stderr).contains("ghost"));
    // a model does not mix with the variants and the examples
    std::fs::write(w.join("m.toml"), MODEL).unwrap();
    assert!(!tool(w, &["new", "x", "--model", "m.toml", "--example", "todo"]).status.success());
    // `gen` in a folder that has no model says what is missing
    ok(w, &["new", "plain", "--no-logic", "--no-ui"]);
    let o = tool(&w.join("plain"), &["gen"]);
    assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains("plugin.model.toml"));
}

/// `logic = true`: the plugin is an app, `gen` writes the Rust of the rules and keeps `[permissions] hooks` in step.
#[test]
fn a_model_with_logic_makes_an_app_whose_hooks_follow_the_entities() {
    let d = temp();
    let w = d.path();
    let model = r#"logic = true
languages = ["it"]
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
    std::fs::write(w.join("m.toml"), model).unwrap();
    let o = tool(w, &["new", "tracker", "--id", "com.test.tracker", "--model", "m.toml"]);
    let out = String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
    assert!(o.status.success(), "{out}");
    let p = w.join("tracker");
    for f in ["Cargo.toml", "src/lib.rs", "src/custom.rs", "src/generated.rs"] {
        assert!(p.join(f).is_file(), "{f}");
    }
    let generated = read(&p.join("src/generated.rs"));
    for needle in ["\"task.before_create\"", "x > 13.0", "from task where project = $1", "plugin_with"] {
        assert!(generated.contains(needle), "{needle}\n{generated}");
    }
    assert!(read(&p.join("plugin.toml")).contains("hooks = [\"project\", \"task\"]"));
    assert!(ok(&p, &["validate", "--strict"]).contains("0 error(s)"));

    // a new entity: its hooks are in the manifest and the code; what the developer wrote in lib.rs and custom.rs stays
    std::fs::write(p.join("src/custom.rs"), "// mine\n").unwrap();
    let lib = read(&p.join("src/lib.rs"));
    ok(&p, &["add", "entity", "note", "--field", "text:text!"]);
    assert!(read(&p.join("plugin.toml")).contains("hooks = [\"project\", \"task\", \"note\"]"));
    assert!(read(&p.join("src/generated.rs")).contains("\"note.after_delete\""));
    assert_eq!(read(&p.join("src/custom.rs")), "// mine\n");
    assert_eq!(read(&p.join("src/lib.rs")), lib);
    let again = read(&p.join("src/generated.rs"));
    ok(&p, &["gen"]);
    assert_eq!(read(&p.join("src/generated.rs")), again, "gen is stable");

    // a rule needs the logic; a model with rules and no `logic` is refused
    std::fs::write(w.join("bad.toml"), model.replace("logic = true\n", "")).unwrap();
    let o = tool(w, &["new", "nope", "--id", "com.test.nope", "--model", "bad.toml"]);
    assert!(!o.status.success() && !w.join("nope").exists());
    assert!(String::from_utf8_lossy(&o.stderr).contains("logic"), "{}", String::from_utf8_lossy(&o.stderr));
}
