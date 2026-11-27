//! `new`: a standalone product folder.

use std::path::{Path, PathBuf};

use anyhow::{bail, Result};

fn write(root: &Path, rel: &str, text: &str) -> Result<()> {
    let p = root.join(rel);
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(p, text)?;
    Ok(())
}

/// What the wizard (or the flags of `new`) decided; the default is the plain product `new` always made.
#[derive(Debug, Clone, Default)]
pub struct Spec {
    /// name shown to users (default: the id with capitals)
    pub product_name: Option<String>,
    pub description: Option<String>,
    /// the official apps to keep, by short name (`notes`) or id; `None`: none besides your own plugins
    pub apps: Option<Vec<String>>,
    /// languages besides English; empty: the platform default
    pub languages: Vec<String>,
    pub default_language: Option<String>,
    /// PostgreSQL for the desktop version instead of SQLite
    pub postgres: bool,
    /// PostgreSQL extensions the product needs (`postgis`)
    pub extensions: Vec<String>,
    /// first tenant (written to `[bootstrap]` with the next two)
    pub tenant_name: Option<String>,
    pub trial_days: Option<u32>,
    pub admin_email: Option<String>,
}

fn q(s: &str) -> String {
    toml::Value::String(s.to_string()).to_string()
}

fn qlist(v: &[String]) -> String {
    format!("[{}]", v.iter().map(|s| q(s)).collect::<Vec<_>>().join(", "))
}

impl Spec {
    /// The checks of what a person typed; every message says what to type instead.
    pub fn validate(&self) -> Result<()> {
        for a in self.apps.iter().flatten() {
            if !a.contains('.') && !crate::catalog::is_app(a) {
                bail!(
                    "unknown app '{a}': one of {} (or the full id of a plugin)",
                    crate::catalog::all_apps().join(", ")
                );
            }
        }
        for l in &self.languages {
            if !crate::catalog::is_language(l) {
                bail!(
                    "unknown language '{l}': {} are built in or come as language plugins",
                    ["en"]
                        .iter()
                        .chain(crate::catalog::BUILT_IN_LANGUAGES)
                        .chain(crate::catalog::LANGUAGE_PACKS)
                        .copied()
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
        }
        if let Some(d) = &self.default_language {
            if d != "en" && !self.languages.contains(d) {
                bail!(
                    "the default language '{d}' is not among the enabled ones (en, {})",
                    self.languages.join(", ")
                );
            }
        }
        for e in &self.extensions {
            if e.is_empty()
                || !e.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
            {
                bail!("extension '{e}': lower case letters, digits, '_' and '-' (e.g. postgis)");
            }
        }
        if !self.extensions.is_empty() && !self.postgres {
            bail!("extensions need PostgreSQL: a desktop product on SQLite cannot have them (choose postgres, or drop the extensions)");
        }
        if self.tenant_name.as_deref().is_some_and(|t| t.trim().is_empty()) {
            bail!("the name of the first tenant is empty");
        }
        if self.admin_email.as_deref().is_some_and(|e| !e.contains('@')) {
            bail!("admin email: not an address");
        }
        Ok(())
    }

    /// `include` of `[plugins]`: your own plugins, the apps and the language plugins asked for.
    fn include(&self) -> Vec<String> {
        let mut v = vec!["*".to_string()];
        let mut add = |id: String| {
            if !v.contains(&id) {
                v.push(id);
            }
        };
        for a in self.apps.iter().flatten() {
            add(crate::catalog::plugin_id(a));
        }
        for l in &self.languages {
            if let Some(id) = crate::catalog::language_plugin(l) {
                add(id);
            }
        }
        v
    }

    /// `[[nav_groups]]` of the kept apps, in the order of the default sidebar.
    fn nav_groups(&self) -> String {
        let Some(apps) = &self.apps else { return String::new() };
        let ids: Vec<String> = apps.iter().map(|a| crate::catalog::plugin_id(a)).collect();
        let mut out = String::new();
        for g in crate::catalog::GROUPS {
            let mine: Vec<String> =
                g.apps.iter().map(|a| crate::catalog::plugin_id(a)).filter(|id| ids.contains(id)).collect();
            if !mine.is_empty() {
                out.push_str(&format!(
                    "\n[[nav_groups]]\nid = {}\nlabel = {}\nicon = {}\nplugins = {}\n",
                    q(g.id),
                    q(g.label),
                    q(g.icon),
                    qlist(&mine)
                ));
            }
        }
        if out.is_empty() {
            out
        } else {
            format!("\n# ---- the apps of the sidebar in groups (apps not listed stay flat at the bottom) ----{out}")
        }
    }
}

/// The name shown to people when none is given: the id with capitals (`acme-maps`: `Acme Maps`).
pub fn title_of(name: &str) -> String {
    name.split('-')
        .filter(|w| !w.is_empty())
        .map(|w| w[..1].to_uppercase() + &w[1..])
        .collect::<Vec<_>>()
        .join(" ")
}

/// A product folder `<into>/<name>`; the id is the name, the product name is the name with capitals.
pub fn new_product(name: &str, into: &Path) -> Result<PathBuf> {
    new_product_with(name, into, &Spec::default())
}

/// The same, with what the wizard decided.
pub fn new_product_with(name: &str, into: &Path, spec: &Spec) -> Result<PathBuf> {
    spec.validate()?;
    let id_ok =
        !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !id_ok {
        bail!("the name of a product is lower case letters, digits and '-' (it is the id: file names and Docker image)");
    }
    let root = into.join(name);
    if root.exists() {
        bail!("{} already exists", root.display());
    }
    let title = spec.product_name.clone().unwrap_or_else(|| title_of(name));
    let description = spec.description.clone().unwrap_or_else(|| format!("{title}, built on Mosaikit"));
    let include = qlist(&spec.include());
    let db = if spec.postgres { "postgres" } else { "sqlite" };
    let pg_image = if spec.extensions.iter().any(|e| e == "postgis") {
        "postgres_image = \"postgis/postgis:17-3.5-alpine\"".to_string()
    } else {
        "# postgres_image = \"postgis/postgis:17-3.5-alpine\"".to_string()
    };
    let languages = if spec.languages.is_empty() {
        "# [languages]\n# enabled = [\"en\", \"it\"]\n# default = \"en\"".to_string()
    } else {
        let mut enabled = vec!["en".to_string()];
        enabled.extend(spec.languages.iter().filter(|l| *l != "en").cloned());
        format!(
            "[languages]\nenabled = {}\ndefault = {}",
            qlist(&enabled),
            q(spec.default_language.as_deref().unwrap_or("en"))
        )
    };
    let bootstrap = if spec.tenant_name.is_none() && spec.trial_days.is_none() && spec.admin_email.is_none() {
        format!("# [bootstrap]                      # first start\n# tenant = \"main\"\n# tenant_name = {}\n# trial_days = 30", q(&title))
    } else {
        let tenant_name = spec.tenant_name.clone().unwrap_or_else(|| title.clone());
        let slug: String = tenant_name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        let mut b = format!(
            "[bootstrap]                      # first start\ntenant = {}\ntenant_name = {}",
            q(if slug.is_empty() { "main" } else { &slug }),
            q(&tenant_name)
        );
        if let Some(d) = spec.trial_days {
            b.push_str(&format!("\ntrial_days = {d}"));
        }
        if let Some(e) = &spec.admin_email {
            b.push_str(&format!("\nadmin_email = {}", q(e)));
        }
        b
    };
    let database = if spec.extensions.is_empty() {
        "# [database]\n# extensions = [\"postgis\"]         # PostgreSQL extensions the product needs (checked at start)".to_string()
    } else {
        format!("[database]\nextensions = {}", qlist(&spec.extensions))
    };
    let nav_groups = spec.nav_groups();
    let description_q = q(&description);
    write(
        &root,
        "distribution.toml",
        &format!(
            r#"# The product {title}: built on a compiled Mosaikit with `mosaikit-product build`.
# Every table of this file is described in docs/devkit/building-an-application.md.

[product]
# technical identifier: names of the release files and of the Docker image
id = "{name}"
# name shown to users (title, sign-in, icon in the notification area)
name = "{title}"
# version of the product
version = "0.1.0"
description = {description_q}
# the versions of the base this release works with; the base refuses to start outside the range
base = ">=1.0.3, <2"
# name of the desktop executable (without .exe)
executable = "{name}"

[brand]
dir = "branding"

[plugins]
# folders that contain your own plugins (a plugin folder, or a folder of plugin folders)
roots = ["plugins"]
# the plugins of the release: your own by id, the official ones you keep by id ("*": every one of the roots)
include = {include}

[desktop]
# "sqlite" (a single file) or "postgres" (embedded)
database = "{db}"
port = 48080

[docker]
# image of the product (default: the id) and of the database (a PostGIS image, for example)
image = "{name}"
{pg_image}
# Keycloak with a realm of the product, a sign-in page in your brand and a sample tenant that signs in through it
# (OpenID Connect): a demonstration, see keycloak/README.md in the Docker release. Remove it for a real release.
keycloak = true

# ---- identity, defaults and first start (optional) ----
# [defaults]                       # values of the settings of the platform, in place of the built-in ones
# "identity.welcome" = "Welcome to {title}"
# [locked]                         # settings nobody can change
# keys = ["identity.name"]
{languages}
{bootstrap}
{database}
# [about]
# licence = "Proprietary"
# text = "Support: support@example.com"
{nav_groups}"#
        ),
    )?;
    write(
        &root,
        "branding/brand.toml",
        &format!(
            "# brand of {title}: name, texts and colours (every property is optional)\nname = \"{title}\"\ntagline = \"built on Mosaikit\"\n# logo = \"logo.svg\"\n# favicon = \"favicon.svg\"\n# icon = \"icon.ico\"\n\n[colors]\n# accent = \"#5b5fc7\"\n"
        ),
    )?;
    write(
        &root,
        "plugins/README.md",
        "Your own plugins, one folder each (`mosaikit-plugin new <name> --into plugins`).\nThe official plugins you keep are named in `[plugins] include` of `distribution.toml`.\n",
    )?;
    write(&root, "shared/README.md", "Code used by several of your plugins (a Rust crate, an npm package): a plugin refers to it by path.\n")?;
    write(&root, "tests/README.md", "Tests of the product itself: `mosaikit-product test` runs the checks of the kit; put your own scripts here.\n")?;
    write(&root, ".gitignore", "dist/\n.mosaikit-product/\nnode_modules/\ntarget/\n*.key\n")?;
    write(
        &root,
        ".github/workflows/ci.yml",
        r#"name: ci
on: [push, pull_request]
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      # the kit (mosaikit-plugin, mosaikit-product and the server) must be on the PATH: see docs/devkit/getting-started.md
      - run: mosaikit-product validate .
      - run: mosaikit-product test .
"#,
    )?;
    write(
        &root,
        "README.md",
        &format!(
            "# {title}\n\nA product built on Mosaikit.\n\n```text\nmosaikit-product validate          check the product\nmosaikit-product dev               start it with the brand and the plugins loaded from their folders\nmosaikit-product build desktop     the desktop release, on the Base of this Dev Kit\nmosaikit-product build docker      the Docker release (add --build to build the image)\n```\n"
        ),
    )?;
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(root: &Path) -> String {
        std::fs::read_to_string(root.join("distribution.toml")).unwrap()
    }

    fn checked(root: &Path, scratch: &Path) -> crate::validate::Report {
        crate::validate::validate(
            root,
            &crate::validate::Options { server: Some(scratch.join("no-server")), ..Default::default() },
        )
        .unwrap()
    }

    #[test]
    fn a_spec_fills_in_the_distribution_and_it_validates() {
        let t = tempfile::tempdir().unwrap();
        let spec = Spec {
            product_name: Some("Acme Maps".into()),
            description: Some("Maps for Acme".into()),
            apps: Some(vec!["notes".into(), "files".into(), "tasks".into(), "com.mosaikit.contacts".into()]),
            languages: vec!["it".into(), "fr".into()],
            default_language: Some("fr".into()),
            postgres: true,
            extensions: vec!["postgis".into()],
            tenant_name: Some("Acme Corp".into()),
            trial_days: Some(30),
            admin_email: Some("ops@acme.example".into()),
        };
        let root = new_product_with("acme-maps", t.path(), &spec).unwrap();
        let text = read(&root);
        let v: toml::Value = toml::from_str(&text).unwrap();
        assert_eq!(v["product"]["description"].as_str(), Some("Maps for Acme"));
        let include: Vec<&str> =
            v["plugins"]["include"].as_array().unwrap().iter().filter_map(|x| x.as_str()).collect();
        assert_eq!(
            include,
            [
                "*",
                "com.mosaikit.notes",
                "com.mosaikit.files",
                "com.mosaikit.tasks",
                "com.mosaikit.contacts",
                "com.mosaikit.lang-fr"
            ],
            "the language plugin comes with the language; Italian is built in"
        );
        assert_eq!(v["desktop"]["database"].as_str(), Some("postgres"));
        assert_eq!(v["docker"]["postgres_image"].as_str(), Some("postgis/postgis:17-3.5-alpine"));
        assert_eq!(v["languages"]["enabled"].as_array().unwrap().len(), 3);
        assert_eq!(v["languages"]["default"].as_str(), Some("fr"));
        assert_eq!(v["bootstrap"]["tenant"].as_str(), Some("acme-corp"));
        assert_eq!(v["bootstrap"]["trial_days"].as_integer(), Some(30));
        assert_eq!(v["database"]["extensions"].as_array().unwrap()[0].as_str(), Some("postgis"));
        // the sidebar groups hold only the apps kept, in the order of the platform
        let groups = v["nav_groups"].as_array().unwrap();
        let ids: Vec<&str> = groups.iter().filter_map(|g| g["id"].as_str()).collect();
        assert_eq!(ids, ["information", "work", "people"], "no group for the apps that are not kept");
        assert_eq!(groups[0]["plugins"].as_array().unwrap().len(), 2);
        // the product loads, and nothing in it is an error (a group plugin is in `include`: no warning either)
        let d = crate::Distribution::load(&root).unwrap();
        assert_eq!(d.product.name, "Acme Maps");
        let r = checked(&root, t.path());
        assert!(r.ok(), "{:?}", r.findings);
        assert!(!format!("{:?}", r.findings).contains("not in [plugins] include"), "{:?}", r.findings);
    }

    #[test]
    fn the_default_spec_is_the_plain_product() {
        let t = tempfile::tempdir().unwrap();
        let root = new_product("plain", t.path()).unwrap();
        let text = read(&root);
        for kept in [
            "include = [\"*\"]",
            "database = \"sqlite\"",
            "# [languages]",
            "# [bootstrap]",
            "# [database]",
            "# postgres_image",
        ] {
            assert!(text.contains(kept), "{kept}");
        }
        assert!(!text.contains("[[nav_groups]]"));
        assert!(checked(&root, t.path()).ok());
    }

    #[test]
    fn a_wrong_spec_is_refused_before_a_folder_is_made() {
        let t = tempfile::tempdir().unwrap();
        let bad: Vec<(Spec, &str)> = vec![
            (Spec { apps: Some(vec!["nope".into()]), ..Default::default() }, "unknown app"),
            (Spec { languages: vec!["klingon".into()], ..Default::default() }, "unknown language"),
            (
                Spec {
                    languages: vec!["it".into()],
                    default_language: Some("fr".into()),
                    ..Default::default()
                },
                "default language",
            ),
            (Spec { extensions: vec!["postgis".into()], ..Default::default() }, "need PostgreSQL"),
            (Spec { postgres: true, extensions: vec!["Post GIS".into()], ..Default::default() }, "extension"),
            (Spec { tenant_name: Some(" ".into()), ..Default::default() }, "first tenant"),
            (Spec { admin_email: Some("nobody".into()), ..Default::default() }, "not an address"),
        ];
        for (spec, why) in bad {
            let err = new_product_with("never", t.path(), &spec).unwrap_err().to_string();
            assert!(err.contains(why), "{why}: {err}");
            assert!(!t.path().join("never").exists());
        }
    }

    #[test]
    fn a_new_product_loads_and_has_a_brand() {
        let t = tempfile::tempdir().unwrap();
        let root = new_product("acme-maps", t.path()).unwrap();
        let d = crate::Distribution::load(&root).unwrap();
        assert_eq!(d.product.name, "Acme Maps");
        assert_eq!(d.executable(), "acme-maps");
        assert!(d.brand_dir().is_some());
        assert!(new_product("acme-maps", t.path()).is_err(), "never over an existing folder");
        assert!(new_product("Acme Maps", t.path()).is_err());
    }
}
