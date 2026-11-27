//! `mosaikit-plugin` executable.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{bail, Result};
use clap::{Parser, Subcommand};
use mosaikit_plugin_cli::{install, package, project, scaffold, toolchain, validate, Plugin};

#[derive(Parser)]
#[command(name = "mosaikit-plugin", version, about = "Tool of Mosaikit plugin developers")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// New plugin from the template (a folder of its own, or a member of the workspaces of the folder)
    New {
        name: String,
        /// id of the plugin (default com.example.<name>)
        #[arg(long)]
        id: Option<String>,
        /// what the plugin is: app (logic and UI, the default), ui, service, extension, language, layout
        #[arg(long, value_parser = parse_variant)]
        variant: Option<scaffold::Variant>,
        /// a complete commented example with a walkthrough: todo, insights, note-priority
        #[arg(long, value_parser = parse_example)]
        example: Option<scaffold::Example>,
        /// language code of a language plugin (default: the part of the name after `lang-`)
        #[arg(long)]
        lang: Option<String>,
        /// without WASM logic (manifest, migrations and UI only)
        #[arg(long)]
        no_logic: bool,
        /// without UI (manifest, migrations and logic only)
        #[arg(long)]
        no_ui: bool,
        /// folder to create the plugin folder in (default: the current one)
        #[arg(long)]
        into: Option<PathBuf>,
        /// use the plugin SDK from this folder instead of the published one
        #[arg(long, env = "MOSAIKIT_SDK_PATH")]
        sdk_path: Option<PathBuf>,
        /// use @mosaikit/plugin-api from this folder instead of the published one
        #[arg(long, env = "MOSAIKIT_PLUGIN_API_PATH")]
        plugin_api_path: Option<PathBuf>,
        /// folder of an unpacked Mosaikit kit: its sdk/ and plugin-api/ stand for the two paths above (default: the kit this tool is in)
        #[arg(long, env = "MOSAIKIT_KIT")]
        kit: Option<PathBuf>,
        /// run `npm install` after adding the UI to an npm workspace
        #[arg(long)]
        install: bool,
        /// make the data side from a model (`plugin.model.toml`: entities, fields, relations, views): the manifest, the KPIs and the pages
        #[arg(long)]
        model: Option<PathBuf>,
    },
    /// Asks the questions of a plugin (entities, fields, relations, views, languages) and makes it from the answers
    Wizard {
        /// name of the plugin (asked when missing)
        name: Option<String>,
        /// folder to create the plugin folder in (default: the current one)
        #[arg(long)]
        into: Option<PathBuf>,
        #[arg(long, env = "MOSAIKIT_SDK_PATH")]
        sdk_path: Option<PathBuf>,
        #[arg(long, env = "MOSAIKIT_PLUGIN_API_PATH")]
        plugin_api_path: Option<PathBuf>,
        #[arg(long, env = "MOSAIKIT_KIT")]
        kit: Option<PathBuf>,
        /// run `npm install` after adding the UI to an npm workspace
        #[arg(long)]
        install: bool,
    },
    /// Rewrites the generated part of a plugin from its model: the manifest block, new KPI migrations, the generated UI
    Gen {
        #[arg(default_value = ".")]
        dir: PathBuf,
    },
    /// Changes the model of a plugin and runs `gen`: a new entity, a new field
    Add {
        #[command(subcommand)]
        what: AddCmd,
    },
    /// Builds the logic (WASM) and the UI of a plugin
    Build {
        #[arg(default_value = ".")]
        dir: PathBuf,
        #[arg(long)]
        release: bool,
    },
    /// Builds, validates and packs a plugin into a signed .mskp
    Pack {
        #[arg(default_value = ".")]
        dir: PathBuf,
        #[arg(long)]
        release: bool,
        /// folder of the package (default: dist in the plugin folder)
        #[arg(long)]
        out: Option<PathBuf>,
        /// private key file (default: MOSAIKIT_SIGNING_KEY, MOSAIKIT_SIGNING_KEY_FILE, then the development key)
        #[arg(long)]
        key: Option<PathBuf>,
        /// pack what is already built
        #[arg(long)]
        no_build: bool,
    },
    /// Validates the plugin (strict conformance), runs the tests of its logic and the checks of its UI
    Test {
        #[arg(default_value = ".")]
        dir: PathBuf,
    },
    /// Signs a .mskp again with another key (or signs an unsigned one)
    Sign {
        package: PathBuf,
        #[arg(long)]
        key: Option<PathBuf>,
        /// write the signed package here (default: over the original)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Generates an ed25519 key pair to sign packages
    Keygen {
        /// file for the private key (it is never overwritten)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Checks the manifest, migrations and permissions of a plugin folder or a .mskp
    Validate {
        #[arg(default_value = ".")]
        path: PathBuf,
        /// the conformance suite a plugin passes before it is proposed to an Administrator: metadata and
        /// version ranges required, permissions against what the logic calls, migrations for PostgreSQL and
        /// SQLite, the UI (size, outside requests, CSP), i18n coverage, the layout contract of mountCrud pages
        #[arg(long)]
        strict: bool,
    },
    /// Uploads a .mskp to a test server (as an Administrator would from the shell)
    Install {
        package: PathBuf,
        /// address of the server, with its base path if it has one (http://localhost:8080)
        #[arg(long)]
        server: String,
        #[arg(long, env = "MOSAIKIT_ADMIN_USER")]
        user: Option<String>,
        #[arg(long, env = "MOSAIKIT_ADMIN_PASSWORD", hide_env_values = true)]
        password: Option<String>,
        /// current code of the second factor, if the Administrator has one
        #[arg(long)]
        totp: Option<String>,
    },
    /// Checks the toolchain: Rust, the wasm32 target, Node
    Doctor {
        /// install what is missing and can be installed (the wasm32 target)
        #[arg(long)]
        fix: bool,
    },
    /// Updates this kit from a release: checks the signature and the hash, shows the breaking changes, then replaces the kit
    SelfUpdate {
        /// only say whether a newer version exists and what it breaks
        #[arg(long)]
        check: bool,
        /// a given version instead of the latest
        #[arg(long)]
        version: Option<String>,
        /// GitHub repository of the releases (default mosaikit/mosaikit)
        #[arg(long)]
        repo: Option<String>,
        /// a folder with the files of a release (archive, SHA256SUMS, SHA256SUMS.sig, RELEASE-NOTES.md) instead of GitHub
        #[arg(long)]
        from_dir: Option<PathBuf>,
        /// public key of the releases, or a file that holds it (default: MOSAIKIT_KIT_KEY, then trusted_key.txt of this kit)
        #[arg(long)]
        trusted_key: Option<String>,
        /// accept a new major version or the breaking changes the release lists
        #[arg(long)]
        yes: bool,
        /// the kit folder to update (default: the one this tool is in)
        #[arg(long)]
        kit: Option<PathBuf>,
    },
    /// Starts the development server (developer profile) for a plugin folder, opens the browser and prints the test users
    Dev {
        #[arg(default_value = ".")]
        dir: PathBuf,
        /// the `mosaikit-server` executable of the kit (default: MOSAIKIT_SERVER_BIN, then next to this tool)
        #[arg(long, env = "MOSAIKIT_SERVER_BIN")]
        server: Option<PathBuf>,
        /// port of the app; the plugins use the next one (default: the first free pair from 8080)
        #[arg(long)]
        port: Option<u16>,
        /// data folder of the server (default: .mosaikit-dev in the plugin folder)
        #[arg(long)]
        data: Option<PathBuf>,
        /// do not open the browser
        #[arg(long)]
        no_open: bool,
        /// do not build the logic and the UI (the server still reloads what is already built)
        #[arg(long)]
        no_build: bool,
        /// build once, then do not rebuild when the sources change
        #[arg(long)]
        no_watch: bool,
        /// start from an empty database: the test tenant, the test users and the sample content again
        #[arg(long)]
        fresh: bool,
        /// run on a PostgreSQL database of this computer instead of SQLite (a plugin with `[requires] database = "postgres"`,
        /// PostGIS...): `postgres://user:password@localhost:5432/name`, an empty database prepared as the section on
        /// PostgreSQL of docs/devkit/data.md says. Not read from the environment of the shell, on purpose
        #[arg(long, env = "MOSAIKIT_DEV_DATABASE_URL")]
        database: Option<String>,
    },
}

#[derive(Subcommand)]
enum AddCmd {
    /// A new entity: `add entity task --field title:text! --field done:bool`
    Entity {
        name: String,
        /// key:kind[:arg] (kinds text, number, bool, date, choice, ref; `!` after the kind: required)
        #[arg(long = "field", required = true)]
        fields: Vec<String>,
        #[arg(long, default_value = ".")]
        dir: PathBuf,
    },
    /// One more field of an entity: `add field task due:date`. A field is never removed or changed by the tool
    Field {
        entity: String,
        /// key:kind[:arg]
        spec: String,
        #[arg(long, default_value = ".")]
        dir: PathBuf,
    },
}

/// Applies a change to the model, runs `gen`, and puts the old model back when `gen` refuses the result.
fn change_model(
    dir: &Path,
    change: impl FnOnce(&mut mosaikit_plugin_cli::model::Model) -> Result<()>,
) -> Result<()> {
    use mosaikit_plugin_cli::{generate, model};
    let mut m = model::Model::load(dir)?;
    let file = dir.join(model::FILE);
    let before = std::fs::read_to_string(&file)?;
    change(&mut m)?;
    std::fs::write(&file, m.to_toml()?)?;
    match generate::generate(dir) {
        Ok(r) => print_gen(&r),
        Err(e) => {
            std::fs::write(&file, before)?;
            return Err(e.context("the model was put back as it was"));
        }
    }
    Ok(())
}

fn print_gen(r: &mosaikit_plugin_cli::generate::Report) {
    for f in &r.written {
        println!("  wrote {f}");
    }
    if r.untranslated > 0 {
        println!(
            "  {} text(s) of the other languages are still in English: translate them in `i18n` of the model",
            r.untranslated
        );
    }
}

fn parse_variant(s: &str) -> Result<scaffold::Variant, String> {
    scaffold::Variant::parse(s).map_err(|e| e.to_string())
}

fn parse_example(s: &str) -> Result<scaffold::Example, String> {
    scaffold::Example::parse(s).map_err(|e| e.to_string())
}

fn plugin(dir: &Path) -> Result<Plugin> {
    Plugin::load(dir)
}

fn run(cli: Cli) -> Result<ExitCode> {
    match cli.cmd {
        Cmd::New {
            name,
            id,
            variant,
            example,
            lang,
            no_logic,
            no_ui,
            into,
            sdk_path,
            plugin_api_path,
            kit,
            install,
            model,
        } => {
            let opts = scaffold::NewOptions {
                name,
                id,
                variant,
                example,
                lang,
                no_logic,
                no_ui,
                into: into.unwrap_or_else(|| PathBuf::from(".")),
                sdk_path,
                plugin_api_path,
                kit: kit.or_else(scaffold::kit_of_this_tool),
                install,
            };
            let dir = match model {
                Some(f) => {
                    let text =
                        std::fs::read_to_string(&f).map_err(|e| anyhow::anyhow!("{}: {e}", f.display()))?;
                    mosaikit_plugin_cli::generate::new_from_model(
                        &opts,
                        &mosaikit_plugin_cli::model::Model::parse(&text)?,
                    )?
                }
                None => scaffold::new_plugin(&opts)?,
            };
            println!("plugin created in {}", dir.display());
            println!("  next: cd {} && mosaikit-plugin dev", dir.display());
            println!(
                "  (dev builds it and runs it in a development server; to ship it later: build, pack, sign)"
            );
        }
        Cmd::Wizard { name, into, sdk_path, plugin_api_path, kit, install } => {
            let stdin = std::io::stdin();
            let answers =
                mosaikit_plugin_cli::wizard::run(&mut stdin.lock(), &mut std::io::stdout(), name.as_deref())?;
            let dir = mosaikit_plugin_cli::generate::new_from_model(
                &scaffold::NewOptions {
                    name: answers.name,
                    id: answers.id,
                    into: into.unwrap_or_else(|| PathBuf::from(".")),
                    sdk_path,
                    plugin_api_path,
                    kit: kit.or_else(scaffold::kit_of_this_tool),
                    install,
                    ..Default::default()
                },
                &answers.model,
            )?;
            println!("plugin created in {} (its model is plugin.model.toml)", dir.display());
            println!("  next: cd {} && mosaikit-plugin dev", dir.display());
            println!("  change the entities with `mosaikit-plugin add entity|field` or by editing the model, then `mosaikit-plugin gen`");
        }
        Cmd::Gen { dir } => {
            let r = mosaikit_plugin_cli::generate::generate(&dir)?;
            print_gen(&r);
        }
        Cmd::Add { what } => match what {
            AddCmd::Entity { name, fields, dir } => change_model(&dir, |m| m.add_entity(&name, &fields))?,
            AddCmd::Field { entity, spec, dir } => change_model(&dir, |m| m.add_field(&entity, &spec))?,
        },
        Cmd::Build { dir, release } => {
            let p = plugin(&dir)?;
            project::build_wasm(std::slice::from_ref(&p), release)?;
            project::build_ui(std::slice::from_ref(&p))?;
        }
        Cmd::Pack { dir, release, out, key, no_build } => {
            let p = plugin(&dir)?;
            let report = validate::validate(&p.dir)?;
            if !report.ok() {
                report.print();
                bail!("{}: the plugin does not validate, nothing was packed", p.id);
            }
            if !no_build {
                project::build_wasm(std::slice::from_ref(&p), release)?;
                project::build_ui(std::slice::from_ref(&p))?;
            }
            let (k, source) = package::signing_key(key.as_deref(), &package::default_key_path())?;
            eprintln!("signing with: {source}");
            let out = out.unwrap_or_else(|| p.dir.join("dist"));
            let (path, sha) = package::pack(&p, release, &k, &out)?;
            let after = validate::validate(&path)?;
            if !after.ok() {
                after.print();
                bail!("the package does not validate");
            }
            println!("{}\nsha256 {sha}\npublisher key {}", path.display(), mosaikit_mskp::public_key_b64(&k));
        }
        Cmd::Test { dir } => mosaikit_plugin_cli::test(&plugin(&dir)?)?,
        Cmd::Sign { package: file, key, out } => {
            let (k, source) = package::signing_key(key.as_deref(), &package::default_key_path())?;
            eprintln!("signing with: {source}");
            let (path, sha, public) = package::sign(&file, &k, out.as_deref())?;
            println!("{}\nsha256 {sha}\npublisher key {public}", path.display());
        }
        Cmd::Keygen { out } => {
            let (private, public) = package::keygen(out.as_deref())?;
            match &out {
                Some(p) => println!("private key saved in {}", p.display()),
                None => println!("private key (MOSAIKIT_SIGNING_KEY): {private}"),
            }
            println!("public key (trusted_keys):            {public}");
        }
        Cmd::Validate { path, strict } => {
            let report = validate::validate_with(&path, validate::Options { strict })?;
            report.print();
            if !report.ok() {
                return Ok(ExitCode::from(1));
            }
        }
        Cmd::Install { package: file, server, user, password, totp } => {
            let done = install::install(
                &server,
                &file,
                &install::Login {
                    user: user.unwrap_or_default(),
                    password: password.unwrap_or_default(),
                    totp,
                },
            )?;
            println!("installed {} {} ({})", done.id, done.version, done.status);
            match &done.signed_by {
                Some(k) => println!("signed by {k}"),
                None => println!("unsigned"),
            }
            if let Some(h) = install::activation_hint(&done) {
                println!("{h}");
            }
        }
        Cmd::Doctor { fix } => {
            let checks = toolchain::doctor(fix);
            toolchain::print(&checks);
            if !toolchain::all_good(&checks) {
                return Ok(ExitCode::from(1));
            }
        }
        Cmd::SelfUpdate { check, version, repo, from_dir, trusted_key, yes, kit } => {
            mosaikit_plugin_cli::update::self_update(&mosaikit_plugin_cli::update::Options {
                check,
                version,
                repo,
                from_dir,
                trusted_key,
                yes,
                kit,
            })?;
        }
        Cmd::Dev { dir, server, port, data, no_open, no_build, no_watch, fresh, database } => {
            mosaikit_plugin_cli::dev::dev(&mosaikit_plugin_cli::dev::Options {
                dir,
                server,
                port,
                data,
                no_open,
                no_build,
                no_watch,
                fresh,
                database,
            })?;
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(1)
        }
    }
}
