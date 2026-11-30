//! `cargo xtask e2e`: tests in the browser on a full installation.
//!
//! New database, plugins built, signed and preinstalled from the registry
//! (as in production), server under the base path `/mosaikit`, Playwright.
//!
//! Several checkouts (worktrees) can run their suites at the same time: each one has its own
//! database (`mosaikit_e2e` plus the folder name of the checkout) and takes the first free ports
//! from 18080 (in steps of 10), or `MOSAIKIT_E2E_PORT`: the app, the plugins on the next one and
//! the test identity provider (`mosaikit-fake-idp`, OIDC) on the one after.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};

use crate::dev::kill_tree;
use crate::util::{exe, npm, output, pg_bin, root, run, which};
use crate::{plugins, report};

/// Set once the first installation of a parallel run has built the plugins and the server.
static BUILT: std::sync::Mutex<bool> = std::sync::Mutex::new(false);
/// A parallel run (`--shards`): the installations after the first reuse its build.
static SHARDED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(crate) const ADMIN_PASSWORD: &str = "e2e-admin-password";

/// Administrative role of the tests: `MOSAIKIT_TEST_DATABASE_URL` (CI) or the development cluster.
pub(crate) fn admin_url() -> String {
    std::env::var("MOSAIKIT_TEST_DATABASE_URL").unwrap_or_else(|_| crate::db::test_url())
}

pub(crate) fn psql(sql: &str) -> Result<String> {
    let psql = pg_bin()
        .map(|b| b.join(exe("psql")))
        .or_else(|| which("psql"))
        .context("psql not found (MOSAIKIT_PG_BIN or PATH)")?;
    output(Command::new(psql).args(["-v", "ON_ERROR_STOP=1", "-d"]).arg(admin_url()).args(["-tAc", sql]))
}

/// `base` for the checkout in a folder called `mosaikit`, otherwise `base` plus the suffix, so that
/// several checkouts (worktrees) never share a test database.
pub fn checkout_db(base: &str) -> String {
    let folder = root().file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    db_with_suffix(base, &folder, std::env::var("MOSAIKIT_DB_SUFFIX").ok().as_deref())
}

/// Pure part of [`checkout_db`]: the explicit suffix, else the folder name without `mosaikit`.
pub fn db_with_suffix(base: &str, folder: &str, explicit: Option<&str>) -> String {
    let folder = folder.to_lowercase();
    let raw = match explicit.map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) => s.to_lowercase(),
        None => folder.strip_prefix("mosaikit").unwrap_or(&folder).to_owned(),
    };
    let suffix: String = raw.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    let suffix = suffix.trim_matches('_');
    if suffix.is_empty() {
        base.into()
    } else {
        format!("{base}_{suffix}")
    }
}

/// The app port of this run (the plugins use the next one, the test identity provider the one after):
/// `MOSAIKIT_E2E_PORT`, or the first three free on 127.0.0.1 among 18080, 18090, 18100…
fn ports(skip: &[u16]) -> Result<u16> {
    if let Some(p) = std::env::var("MOSAIKIT_E2E_PORT").ok().and_then(|p| p.parse().ok()) {
        if skip.is_empty() {
            return Ok(p);
        }
    }
    let free = |p: u16| std::net::TcpListener::bind(("127.0.0.1", p)).is_ok();
    (0..20)
        .map(|i| 18080 + i * 10)
        .find(|&p| !skip.contains(&p) && free(p) && free(p + 1) && free(p + 2))
        .context("no three free ports from 18080 to 18272")
}

pub(crate) fn reset_db(db: &str) -> Result<()> {
    drop_db(db)?;
    psql(&format!("create database {db}"))?;
    Ok(())
}

/// Drops a database and its roles (`msk_<db>_*`).
pub(crate) fn drop_db(db: &str) -> Result<()> {
    psql(&format!("drop database if exists {db} with (force)"))?;
    // the roles of this database only: `msk_mosaikit_e2e_%` also matches the roles of another
    // checkout's `mosaikit_e2e_phase8`, so the roles of longer database names are left out
    let others = psql(&format!("select datname from pg_database where datname like '{db}\\_%'"))?;
    let mut sql = format!("select rolname from pg_roles where rolname like 'msk_{db}\\_%'");
    for o in others.lines().map(str::trim).filter(|l| !l.is_empty()) {
        sql.push_str(&format!(" and rolname not like 'msk_{o}\\_%'"));
    }
    for r in psql(&sql)?.lines().map(str::trim).filter(|l| !l.is_empty()) {
        // the name of a role is shortened for a long database name (`..._wt_shell_sc_p_...`), so the filter above can
        // take the role of another checkout's database: PostgreSQL refuses to drop it while that database uses it, and
        // it must stay
        let _ = psql(&format!("drop role if exists \"{r}\""));
    }
    Ok(())
}

pub(crate) fn wait_health(url: &str) -> Result<()> {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(120) {
        let ok = Command::new("curl")
            .args(["-s", "-o", if cfg!(windows) { "NUL" } else { "/dev/null" }, "-w", "%{http_code}", url])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout) == "200")
            .unwrap_or(false);
        if ok {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    bail!("the server does not answer on {url}")
}

/// The plugins of `tests/fixtures/e2e-plugins` (only the browser tests install them): each folder holds a
/// `plugin.toml` and a `ui/` that is copied as it is into the `ui/dist` of a copy under `dir`, because the
/// packages carry `ui/dist` and a `dist` folder is not committed.
fn fixture_plugins(dir: &std::path::Path) -> Result<Vec<plugins::Plugin>> {
    let src = root().join("tests").join("fixtures").join("e2e-plugins");
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(&src) else { return Ok(out) };
    let mut folders: Vec<_> =
        rd.flatten().map(|e| e.path()).filter(|p| p.join("plugin.toml").is_file()).collect();
    folders.sort();
    for from in folders {
        let name = from.file_name().context("fixture name")?.to_owned();
        let to = dir.join("fixture-plugins").join(&name);
        std::fs::create_dir_all(to.join("ui").join("dist"))?;
        std::fs::copy(from.join("plugin.toml"), to.join("plugin.toml"))?;
        if let Ok(files) = std::fs::read_dir(from.join("ui")) {
            for f in files.flatten().filter(|f| f.path().is_file()) {
                std::fs::copy(f.path(), to.join("ui").join("dist").join(f.file_name()))?;
            }
        }
        out.push(plugins::Plugin::load(&to)?);
    }
    Ok(out)
}

/// A full installation for the browser tests: new database, plugins built, signed and preinstalled from
/// the registry, the server and the test identity provider, on the first free ports.
pub(crate) struct Instance {
    pub port: u16,
    pub idp_port: u16,
    pub dir: std::path::PathBuf,
    wildcard: bool,
    server: std::process::Child,
    idp: std::process::Child,
}

impl Instance {
    /// `suite` names the database prefix and the folder under `.dev` (`e2e`, `manual`).
    pub(crate) fn start(suite: &str) -> Result<Instance> {
        Instance::start_with(suite, false)
    }

    /// `wildcard`: one origin per plugin (`http://<plugin>.localhost:<port>`, the browser resolves
    /// `*.localhost` to the computer itself), for the scenario of specs/wildcard.spec.ts only.
    pub(crate) fn start_with(suite: &str, wildcard: bool) -> Result<Instance> {
        if std::env::var_os("MOSAIKIT_TEST_DATABASE_URL").is_none() {
            crate::db::up()?;
        }
        let db = checkout_db(&format!("mosaikit_{suite}"));
        reset_db(&db)?;
        // the wildcard run keeps its own folder: it must not wipe the logs of the run before
        let dir =
            root().join(".dev").join(if wildcard { format!("{suite}-wildcard") } else { suite.to_string() });
        if dir.exists() {
            std::fs::remove_dir_all(&dir)?;
        }
        std::fs::create_dir_all(&dir)?;

        let mut all = plugins::discover()?;
        if suite.starts_with("e2e") {
            all.extend(fixture_plugins(&dir)?);
        }
        // the shards of a parallel run start one after the other and build once
        let mut built = BUILT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if !*built {
            plugins::ensure_npm()?;
            run(npm().current_dir(root()).args(["run", "build"]))?;
            plugins::build_ui(&all)?;
            plugins::build_wasm(&all, false)?;
        }
        plugins::pack_all(&all, false, &dir.join("registry"))?;
        let trusted = std::fs::read_to_string(dir.join("registry").join("trusted_key.txt"))?;
        let url = admin_url().replace("/postgres", &format!("/{db}"));
        if !*built {
            run(Command::new("cargo").current_dir(root()).args(["build", "-p", "mosaikit-server"]))?;
        }
        // in a parallel run the next installations reuse this build
        *built = SHARDED.load(std::sync::atomic::Ordering::Relaxed);
        drop(built);
        // another checkout may take the ports between the check and the start of the server: then the
        // server (or the provider) exits at once and the next free ports are tried
        let mut taken = Vec::new();
        for _ in 0..5 {
            let port = ports(&taken)?;
            taken.push(port);
            eprintln!(
                "== {suite} on http://127.0.0.1:{port}/mosaikit (plugins on {}), database {db}",
                port + 1
            );
            let extra = if wildcard {
                format!("plugin_url = \"http://*.localhost:{}/mosaikit\"\nadmin_totp = false\n", port + 1)
            } else {
                String::new()
            };
            std::fs::write(
                dir.join("mosaikit.toml"),
                format!(
                    "# installation of the browser tests (properties described in mosaikit.example.toml)\n\
                     url = \"http://127.0.0.1:{port}/mosaikit\"\ndata_dir = \"data\"\n{extra}allow_private_fetch = true\n\
                     registry = \"registry/index.json\"\npreinstall = true\ntrusted_keys = [\"{}\"]\n\n\
                     [database]\nurl = \"{url}\"\n",
                    trusted.trim()
                ),
            )?;
            let server = Command::new(plugins::target_dir().join("debug").join(exe("mosaikit-server")))
                .args(["--config"])
                .arg(dir.join("mosaikit.toml"))
                .env("MOSAIKIT_ADMIN_PASSWORD", ADMIN_PASSWORD)
                .env("MOSAIKIT_ADMIN_EMAIL", "admin@example.test")
                .stdout(Stdio::from(std::fs::File::create(dir.join("server.log"))?))
                .stderr(Stdio::from(std::fs::File::create(dir.join("server.err.log"))?))
                .spawn()?;
            let idp_port = port + 2;
            let idp = Command::new(plugins::target_dir().join("debug").join(exe("mosaikit-fake-idp")))
                .args(["--port", &idp_port.to_string()])
                .stdout(Stdio::from(std::fs::File::create(dir.join("idp.log"))?))
                .stderr(Stdio::from(std::fs::File::create(dir.join("idp.err.log"))?))
                .spawn()?;
            let mut me = Instance { port, idp_port, dir: dir.clone(), wildcard, server, idp };
            let health =
                wait_health(&format!("http://127.0.0.1:{port}/mosaikit/api/health")).and_then(|_| {
                    wait_health(&format!("http://127.0.0.1:{idp_port}/.well-known/openid-configuration"))
                });
            // answered, but by the server of another checkout? Ours must still be running
            let ours = matches!(me.server.try_wait(), Ok(None)) && matches!(me.idp.try_wait(), Ok(None));
            match (health, ours) {
                (Ok(()), true) => return Ok(me),
                (_, false) => {
                    eprintln!("   ports {port}-{idp_port} taken by another process: trying the next ones");
                    me.stop(false);
                }
                (Err(e), true) => {
                    me.stop(true);
                    return Err(e);
                }
            }
        }
        bail!("no free ports for the {suite} installation after 5 attempts")
    }

    /// The addresses for Playwright.
    pub(crate) fn env(&self, cmd: &mut Command) {
        cmd.env("E2E_ADMIN_PASSWORD", ADMIN_PASSWORD)
            .env("E2E_BASE_URL", format!("http://127.0.0.1:{}/mosaikit/", self.port))
            .env(
                "E2E_PLUGIN_ORIGIN",
                if self.wildcard {
                    format!("http://localhost:{}", self.port + 1)
                } else {
                    format!("http://127.0.0.1:{}", self.port + 1)
                },
            )
            .env("E2E_IDP_URL", format!("http://127.0.0.1:{}", self.idp_port))
            .env("E2E_REGISTRY_DIR", self.dir.join("registry"))
            // the spec of the developer profile starts a server of its own
            .env("E2E_SERVER_BIN", plugins::target_dir().join("debug").join(exe("mosaikit-server")));
    }

    pub(crate) fn stop(&mut self, failed: bool) {
        kill_tree(&mut self.server);
        kill_tree(&mut self.idp);
        if failed {
            eprintln!("server log: {}", self.dir.join("server.err.log").display());
        }
    }
}

/// The scenario of specs/wildcard.spec.ts on an installation with one origin per plugin
/// (`http://<plugin>.localhost:<port>`). `json`: the results for the report (the full run) or nothing.
fn wildcard_run(headed: bool, json: Option<&std::path::Path>) -> Result<bool> {
    let mut inst = Instance::start_with("e2e", true)?;
    let mut cmd = npm();
    cmd.current_dir(root()).args(["run", "e2e", "-w", "tests/e2e"]);
    inst.env(&mut cmd);
    if headed {
        cmd.env("E2E_HEADED", "1");
    }
    cmd.env("E2E_WILDCARD", "1");
    // Playwright empties its output folder at the start: keep the results of the first run
    cmd.env("E2E_OUTPUT_DIR", "test-results-wildcard");
    cmd.args(["--", "specs/wildcard.spec.ts"]);
    let ok = match json {
        Some(json) => {
            let _ = std::fs::remove_file(json);
            cmd.env("E2E_JSON", json);
            report::run_suite(report::Suite {
                id: "e2e-wildcard".into(),
                title: "End-to-end tests with one origin per plugin (Playwright)".into(),
                order: 91,
                format: report::Format::Playwright,
                junit_from: None,
                cmd: &mut cmd,
            })?
        }
        None => run(&mut cmd).is_ok(),
    };
    inst.stop(!ok);
    Ok(ok)
}

fn shards_file() -> Result<serde_json::Value> {
    let file = root().join("tests").join("e2e").join("shards.json");
    serde_json::from_str(&std::fs::read_to_string(&file)?)
        .with_context(|| format!("{} is not valid JSON", file.display()))
}

fn shard_names(json: &serde_json::Value) -> Vec<String> {
    json["shards"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default()
}

/// The specs of a shard of `tests/e2e/shards.json`: the setup spec first, then the ones of the group.
fn shard_specs(name: &str) -> Result<Vec<String>> {
    let json = shards_file()?;
    let list = json["shards"][name].as_array().with_context(|| {
        format!("no shard `{name}` in tests/e2e/shards.json (have: {})", shard_names(&json).join(", "))
    })?;
    let mut out = Vec::new();
    if let Some(setup) = json["setup"].as_str() {
        out.push(format!("specs/{setup}"));
    }
    out.extend(list.iter().filter_map(|v| v.as_str()).map(|f| format!("specs/{f}")));
    Ok(out)
}

/// One shard on an installation of its own (database `mosaikit_e2e_<name>`, results and state in
/// `tests/e2e/test-results-<name>`): what a CI job runs. `start` serialises the start of the installations
/// of a parallel run (build, ports). Returns whether the specs passed.
fn shard_run(name: &str, headed: bool, start: &std::sync::Mutex<()>) -> Result<bool> {
    let specs = shard_specs(name)?;
    let mut inst = {
        let _one = start.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        Instance::start(&format!("e2e_{}", name.replace('-', "_")))?
    };
    let results = format!("test-results-{name}");
    let mut cmd = npm();
    cmd.current_dir(root()).args(["run", "e2e", "-w", "tests/e2e"]);
    inst.env(&mut cmd);
    if headed {
        cmd.env("E2E_HEADED", "1");
    }
    cmd.env("E2E_OUTPUT_DIR", &results);
    cmd.env("E2E_STATE_DIR", root().join("tests").join("e2e").join(format!("{results}-state")));
    cmd.arg("--").args(&specs);
    eprintln!("== shard {name}: {}", specs.join(" "));
    let ok = run(&mut cmd).is_ok();
    inst.stop(!ok);
    Ok(ok)
}

/// Every shard in parallel (at most `jobs` installations at once) and the wildcard scenario: the quick local
/// check, the same split as CI. The report of the whole suite is not touched.
fn shards_run(headed: bool, jobs: usize) -> Result<()> {
    let names: Vec<String> = shard_names(&shards_file()?).into_iter().filter(|n| n != "smoke").collect();
    SHARDED.store(true, std::sync::atomic::Ordering::Relaxed);
    let workers = jobs.clamp(1, names.len().max(1));
    let queue = std::sync::Mutex::new(names);
    let failed = std::sync::Mutex::new(Vec::new());
    let start = std::sync::Mutex::new(());
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| loop {
                let next = queue.lock().unwrap_or_else(std::sync::PoisonError::into_inner).pop();
                let Some(name) = next else { break };
                if !shard_run(&name, headed, &start).unwrap_or(false) {
                    failed.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(name);
                }
            });
        }
    });
    SHARDED.store(false, std::sync::atomic::Ordering::Relaxed);
    let wild = wildcard_run(headed, None)?;
    let failed = failed.into_inner().unwrap_or_default();
    if !failed.is_empty() || !wild {
        bail!("end-to-end tests failed: shards {failed:?}{}", if wild { "" } else { " and wildcard" });
    }
    Ok(())
}

pub fn e2e(
    headed: bool,
    wildcard: bool,
    shard: Option<&str>,
    shards: bool,
    jobs: usize,
    only: &[String],
) -> Result<()> {
    let _slot = crate::heavy::acquire("e2e", "xtask e2e")?;
    if shards {
        return shards_run(headed, jobs);
    }
    if let Some(name) = shard {
        if !shard_run(name, headed, &std::sync::Mutex::new(()))? {
            bail!("end-to-end tests (shard {name}) failed");
        }
        return Ok(());
    }
    // `--wildcard` (or `MOSAIKIT_E2E_WILDCARD=1`): only the scenario with one origin per plugin, report untouched
    if wildcard || std::env::var("MOSAIKIT_E2E_WILDCARD").is_ok_and(|v| v == "1") {
        if !wildcard_run(headed, None)? {
            bail!("end-to-end tests (wildcard) failed");
        }
        return Ok(());
    }
    let mut inst = Instance::start("e2e")?;
    let mut cmd = npm();
    cmd.current_dir(root()).args(["run", "e2e", "-w", "tests/e2e"]);
    inst.env(&mut cmd);
    if headed {
        cmd.env("E2E_HEADED", "1");
    }
    if !only.is_empty() {
        // a part of the suite (files, `-g` grep): run it directly, the report of the whole suite stays
        cmd.arg("--").args(only);
        let result = run(&mut cmd);
        inst.stop(result.is_err());
        return result;
    }
    let json = report::dir().join("e2e.json");
    std::fs::create_dir_all(report::dir())?;
    let _ = std::fs::remove_file(&json);
    cmd.env("E2E_JSON", &json);
    let ok = report::run_suite(report::Suite {
        id: "e2e".into(),
        title: "End-to-end tests in the browser (Playwright)".into(),
        order: 90,
        format: report::Format::Playwright,
        junit_from: None,
        cmd: &mut cmd,
    })?;
    inst.stop(!ok);
    // the second installation, with one origin per plugin
    let wild = wildcard_run(headed, Some(&report::dir().join("e2e-wildcard.json")))?;
    // the report also when the run failed (a missing result marks the suite)
    report::generate()?;
    if !ok || !wild {
        bail!("end-to-end tests failed");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{db_with_suffix, shard_names, shards_file};

    /// A new spec must be put in a group of `tests/e2e/shards.json`, or CI never runs it (one that makes data for
    /// the others may be in several).
    #[test]
    fn every_spec_is_in_a_group() {
        let json = shards_file().unwrap();
        let setup = json["setup"].as_str().unwrap().to_owned();
        let mut seen = std::collections::HashMap::<String, usize>::new();
        for name in shard_names(&json).into_iter().filter(|n| n != "smoke") {
            for f in json["shards"][&name].as_array().unwrap() {
                *seen.entry(f.as_str().unwrap().to_owned()).or_default() += 1;
            }
        }
        let dir = crate::util::root().join("tests").join("e2e").join("specs");
        let mut specs: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|f| f.ends_with(".spec.ts") && f != "wildcard.spec.ts" && *f != setup)
            .collect();
        specs.sort();
        for f in &specs {
            assert!(seen.contains_key(f), "{f} must be in a group of tests/e2e/shards.json");
        }
        for f in seen.keys() {
            assert!(specs.contains(f), "{f} of tests/e2e/shards.json does not exist");
        }
        for f in json["shards"]["smoke"].as_array().unwrap() {
            assert!(seen.contains_key(f.as_str().unwrap()), "smoke spec {f} is in no group");
        }
    }

    #[test]
    fn database_names() {
        assert_eq!(db_with_suffix("mosaikit_e2e", "mosaikit", None), "mosaikit_e2e");
        assert_eq!(db_with_suffix("mosaikit_e2e", "mosaikit-Phase8", None), "mosaikit_e2e_phase8");
        // a worktree container holds a folder called `mosaikit`: the explicit suffix keeps databases apart
        assert_eq!(
            db_with_suffix("mosaikit_e2e", "mosaikit", Some("wt_devtools")),
            "mosaikit_e2e_wt_devtools"
        );
        assert_eq!(db_with_suffix("mosaikit_perf", "mosaikit", Some("wt-x")), "mosaikit_perf_wt_x");
        assert_eq!(db_with_suffix("mosaikit_e2e", "mosaikit", Some("  ")), "mosaikit_e2e");
    }
}
