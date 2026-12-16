//! What a distribution sets in `distribution.toml` beyond the brand and the seeds (dev kit, phase 11):
//!
//! ```toml
//! [product]
//! base = ">=1.0, <2"            # the versions of the base the product release works with (checked at start)
//!
//! [defaults]                    # values of the settings of the platform, in place of the built-in defaults
//! "identity.welcome" = "Welcome"
//! "security.password_min" = 12
//!
//! [locked]                      # settings that neither the Administrator nor the tenants can change
//! keys = ["identity.name", "theme"]
//!
//! [languages]                   # sugar for the settings lang.enabled and lang.default
//! enabled = ["it", "en"]
//! default = "it"
//!
//! [bootstrap]                   # first start (the environment variables of the same meaning win)
//! tenant = "work"               # slug of the first tenant (MOSAIKIT_INITIAL_TENANT)
//! tenant_name = "Work"          # its name (default: the name of the product)
//! trial_days = 30               # optional trial period of that tenant
//! admin_email = "ops@example.com"
//!
//! [bootstrap.quota]             # quotas of that tenant (the quotas of the tenant itself; omitted: the platform ones)
//! storage_mb = 5000
//! people = 50
//! items = 100000
//!
//! [database]
//! extensions = ["postgis"]      # PostgreSQL extensions that must be installed (checked at start)
//!
//! [about]                       # shown in the About dialog and in the log
//! licence = "Proprietary"
//! text = "Support: support@example.com"
//! changelog = "CHANGELOG.md"    # release notes of the product (`## <version>`, `- ` items, `### ` groups);
//! changelog_it = "CHANGELOG.it.md"  # optional, per language; paths inside the folder of this file
//! ```
//!
//! The file is the one of `plugin_settings_file` (`MOSAIKIT_PLUGIN_SETTINGS_FILE`), the same that carries the
//! seeds. Everything is optional; a mistake (an unknown setting, a value the setting refuses, a bad range) stops
//! the start with a message that names the key.

use mosaikit_mskp::{Version, VersionReq};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::{config::Config, Error, Result};

/// Version of the base (this kernel).
pub const BASE_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Default, Deserialize)]
pub struct ProductSection {
    /// range of the versions of the base the product works with
    #[serde(default)]
    pub base: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LockedSection {
    #[serde(default)]
    pub keys: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanguagesSection {
    #[serde(default)]
    pub enabled: Vec<String>,
    #[serde(default)]
    pub default: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bootstrap {
    /// slug of the first tenant
    #[serde(default)]
    pub tenant: Option<String>,
    /// name of the first tenant (default: the name of the product)
    #[serde(default)]
    pub tenant_name: Option<String>,
    /// trial period of the first tenant, in days
    #[serde(default)]
    pub trial_days: Option<u32>,
    /// address of the Administrator
    #[serde(default)]
    pub admin_email: Option<String>,
    /// quotas of the first tenant (a quota left out is the one of the platform)
    #[serde(default)]
    pub quota: Option<BootstrapQuota>,
    /// a second tenant that signs in through an identity provider (OIDC), to try the integration
    #[serde(default)]
    pub idp_demo: Option<BootstrapIdp>,
}

/// A sample tenant that signs in through an identity provider, made at the first start (never in the developer
/// profile). The client secret is read from an environment variable, never written in the file.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BootstrapIdp {
    /// slug of the tenant
    pub tenant: String,
    /// name of the tenant (default: the slug)
    #[serde(default)]
    pub tenant_name: Option<String>,
    pub issuer: String,
    pub client_id: String,
    /// the environment variable that holds the client secret (default `MOSAIKIT_OIDC_CLIENT_SECRET`)
    #[serde(default)]
    pub client_secret_env: Option<String>,
    /// groups of the provider that make a Tenant Manager and a User; with none the Tenant Manager gives the roles
    #[serde(default)]
    pub manager_groups: Vec<String>,
    #[serde(default)]
    pub user_groups: Vec<String>,
    /// text of the sign-in button
    #[serde(default)]
    pub button_text: Option<String>,
}

/// Quotas of the first tenant.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BootstrapQuota {
    /// storage in megabytes (1 MB = 1 048 576 bytes)
    #[serde(default)]
    pub storage_mb: Option<i64>,
    #[serde(default)]
    pub people: Option<i64>,
    #[serde(default)]
    pub items: Option<i64>,
}

impl BootstrapQuota {
    /// The `quota` object of the settings of the tenant (`{metric: {limit}}`), `None` when nothing is set.
    pub fn to_settings(&self) -> Option<Value> {
        let mut m = Map::new();
        if let Some(mb) = self.storage_mb {
            m.insert("storage".into(), serde_json::json!({ "limit": mb.saturating_mul(1_048_576) }));
        }
        if let Some(n) = self.people {
            m.insert("people".into(), serde_json::json!({ "limit": n }));
        }
        if let Some(n) = self.items {
            m.insert("items".into(), serde_json::json!({ "limit": n }));
        }
        (!m.is_empty()).then_some(Value::Object(m))
    }

    fn check(&self) -> std::result::Result<(), String> {
        for (k, v) in [("storage_mb", self.storage_mb), ("people", self.people), ("items", self.items)] {
            if v.is_some_and(|v| v < 0) {
                return Err(format!(
                    "distribution.toml [bootstrap.quota] {k}: a quota cannot be negative (leave it out for the quota of the platform)"
                ));
            }
        }
        if self.storage_mb.is_some_and(|v| v > 1_000_000_000) {
            return Err("distribution.toml [bootstrap.quota] storage_mb: too large".into());
        }
        Ok(())
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DatabaseSection {
    #[serde(default)]
    pub extensions: Vec<String>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct About {
    #[serde(default)]
    pub licence: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    /// file of the product with its release notes, in English (a path inside the folder of the seed file)
    #[serde(default)]
    pub changelog: Option<String>,
    /// the same notes in Italian
    #[serde(default)]
    pub changelog_it: Option<String>,
}

/// The release notes of the product, read from the files of `[about]`.
#[derive(Debug, Default, Clone)]
pub struct ProductNotes {
    pub en: Option<String>,
    pub it: Option<String>,
}

/// Most a file of release notes may hold.
const NOTES_MAX: u64 = 256 * 1024;

/// Reads the file `rel` of `[about]` (`key` names it in the message): a plain relative path inside `dir`.
pub fn read_notes(dir: &std::path::Path, key: &str, rel: &str) -> Result<String> {
    let p = std::path::Path::new(rel);
    let plain = p.components().all(|c| matches!(c, std::path::Component::Normal(_)));
    if rel.trim().is_empty() || p.is_absolute() || !plain {
        return Err(Error::bad(format!("[about] {key} = \"{rel}\": a path inside the folder of the file")));
    }
    let f = dir.join(p);
    let meta =
        std::fs::metadata(&f).map_err(|e| Error::bad(format!("[about] {key}: {}: {e}", f.display())))?;
    if meta.len() > NOTES_MAX {
        return Err(Error::bad(format!(
            "[about] {key}: {} is larger than {} KB",
            f.display(),
            NOTES_MAX / 1024
        )));
    }
    std::fs::read_to_string(&f).map_err(|e| Error::bad(format!("[about] {key}: {}: {e}", f.display())))
}

/// The checked policy of the product, kept by the kernel.
#[derive(Debug, Default, Clone)]
pub struct ProductPolicy {
    /// range of the versions of the base the product works with, as written
    pub base: Option<String>,
    /// name and version of the product, for the About dialog and the log
    pub name: Option<String>,
    pub version: Option<String>,
    /// values of the settings of the platform in place of the built-in defaults (key -> value)
    pub defaults: Map<String, Value>,
    /// keys of the settings nobody can change
    pub locked: Vec<String>,
    pub bootstrap: Bootstrap,
    /// PostgreSQL extensions that must be installed
    pub extensions: Vec<String>,
    pub about: About,
    /// release notes of the product (files of `[about]`)
    pub notes: ProductNotes,
}

impl ProductPolicy {
    /// The policy of the seed file of the configuration; none without a file. A malformed file or a wrong
    /// entry stops the start.
    pub fn load(cfg: &Config) -> Result<ProductPolicy> {
        let Some(path) = &cfg.plugin_settings_file else { return Ok(ProductPolicy::default()) };
        let f = crate::seed::SeedFile::load(path)?;
        let mut p = Self::from_seed(&f, BASE_VERSION)?;
        let dir = path.parent().map(std::path::Path::to_path_buf).unwrap_or_default();
        if let Some(rel) = &p.about.changelog {
            p.notes.en = Some(read_notes(&dir, "changelog", rel)?);
        }
        if let Some(rel) = &p.about.changelog_it {
            p.notes.it = Some(read_notes(&dir, "changelog_it", rel)?);
        }
        Ok(p)
    }

    /// Checks the entries of a seed file against the base `base_version`.
    pub fn from_seed(f: &crate::seed::SeedFile, base_version: &str) -> Result<ProductPolicy> {
        let mut p = ProductPolicy {
            base: f.product.base.clone(),
            name: f.product.name.clone(),
            version: f.product.version.clone(),
            bootstrap: f.bootstrap.clone(),
            extensions: f.database.extensions.clone(),
            about: f.about.clone(),
            ..Default::default()
        };
        // the range of the base
        if let Some(range) = &p.base {
            let req = VersionReq::parse(range).ok_or_else(|| {
                Error::bad(format!("distribution.toml [product] base = \"{range}\": not a range of versions (e.g. \">=1.0, <2\")"))
            })?;
            let v = Version::parse_lenient(base_version)
                .ok_or_else(|| Error::bad(format!("version of the base unreadable: {base_version}")))?;
            if !req.matches(v) {
                return Err(Error::bad(format!(
                    "this product works with Mosaikit {range} and this is {base_version}: use a base inside the range, or a release of the product built for this one"
                ))
                .with_code("product_base"));
            }
        }
        // defaults, checked against the settings
        for (key, v) in &f.defaults {
            let v = serde_json::to_value(v).map_err(|e| Error::bad(format!("[defaults] {key}: {e}")))?;
            crate::tenancy::levels::check_platform_default(key, &v)
                .map_err(|e| Error::bad(format!("distribution.toml [defaults] {key}: {}", e.message)))?;
            p.defaults.insert(key.clone(), v);
        }
        if !f.languages.enabled.is_empty() && !p.defaults.contains_key("lang.enabled") {
            let v = Value::from(f.languages.enabled.clone());
            crate::tenancy::levels::check_platform_default("lang.enabled", &v)
                .map_err(|e| Error::bad(format!("distribution.toml [languages] enabled: {}", e.message)))?;
            p.defaults.insert("lang.enabled".into(), v);
        }
        if let Some(d) = &f.languages.default {
            if !p.defaults.contains_key("lang.default") {
                let v = Value::from(d.clone());
                crate::tenancy::levels::check_platform_default("lang.default", &v).map_err(|e| {
                    Error::bad(format!("distribution.toml [languages] default: {}", e.message))
                })?;
                p.defaults.insert("lang.default".into(), v);
            }
        }
        for key in &f.locked.keys {
            if !crate::tenancy::levels::is_setting(key) {
                return Err(Error::bad(format!("distribution.toml [locked] keys: unknown setting {key}")));
            }
            if !p.locked.contains(key) {
                p.locked.push(key.clone());
            }
        }
        if let Some(t) = &f.bootstrap.tenant {
            if !crate::tenancy::valid_slug(&t.trim().to_lowercase()) {
                return Err(Error::bad(format!(
                    "distribution.toml [bootstrap] tenant = \"{t}\": lower case letters, digits and '-'"
                )));
            }
        }
        if let Some(e) = &f.bootstrap.admin_email {
            if !crate::notify::valid_email(e) {
                return Err(Error::bad(format!(
                    "distribution.toml [bootstrap] admin_email = \"{e}\": not an address"
                )));
            }
        }
        if let Some(q) = &f.bootstrap.quota {
            q.check().map_err(Error::bad)?;
        }
        for x in &f.database.extensions {
            if x.is_empty()
                || !x.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
            {
                return Err(Error::bad(format!(
                    "distribution.toml [database] extensions: \"{x}\" is not an extension name"
                )));
            }
        }
        Ok(p)
    }

    pub fn is_locked(&self, key: &str) -> bool {
        self.locked.iter().any(|k| k == key)
    }
}

/// The extensions that are missing in the database (PostgreSQL only; SQLite has none).
pub async fn missing_extensions(db: &crate::Db, postgres: bool, wanted: &[String]) -> Result<Vec<String>> {
    if wanted.is_empty() || !postgres {
        return Ok(Vec::new());
    }
    let have: Vec<String> =
        mosaikit_db::query_scalar("select extname::text from pg_extension").fetch_all(db).await?;
    Ok(wanted.iter().filter(|w| !have.iter().any(|h| h == *w)).cloned().collect())
}

/// The text of the missing-extension error: names the extensions and says how to install them.
pub fn missing_message(missing: &[String]) -> String {
    format!(
        "the product needs the PostgreSQL extension{} {} and the database does not have {}: install {} in the database server (for example `create extension {};` as a superuser, or use a database image that has {})",
        if missing.len() == 1 { "" } else { "s" },
        missing.join(", "),
        if missing.len() == 1 { "it" } else { "them" },
        if missing.len() == 1 { "it" } else { "them" },
        missing[0],
        if missing.len() == 1 { "it" } else { "them" },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::SeedFile;

    fn load(text: &str, base: &str) -> Result<ProductPolicy> {
        let f: SeedFile = toml::from_str(text).unwrap();
        ProductPolicy::from_seed(&f, base)
    }

    #[test]
    fn an_unknown_key_in_a_policy_table_is_refused() {
        for bad in [
            "[bootstrap]
quotas = { people = 5 }
",
            "[bootstrap.quota]
peopl = 5
",
            "[locked]
key = [\"theme\"]
",
            "[languages]
enable = [\"en\"]
",
            "[database]
extension = [\"postgis\"]
",
            "[about]
license = \"x\"
",
        ] {
            assert!(toml::from_str::<SeedFile>(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn an_empty_file_is_an_empty_policy() {
        let p = load("[product]\nid = \"x\"\nname = \"X\"\nversion = \"1\"\n", "1.0.0").unwrap();
        assert!(p.defaults.is_empty() && p.locked.is_empty() && p.base.is_none());
    }

    #[test]
    fn the_range_of_the_base_is_checked() {
        assert!(load("[product]\nbase = \">=1.0, <2\"\n", "1.4.2").is_ok());
        let e = load("[product]\nbase = \">=2.0\"\n", "1.4.2").unwrap_err();
        assert!(e.message.contains(">=2.0") && e.message.contains("1.4.2"), "{}", e.message);
        assert!(load("[product]\nbase = \"banana\"\n", "1.0.0").is_err());
    }

    #[test]
    fn defaults_and_languages_are_checked_against_the_settings() {
        let p = load("[defaults]\n\"security.password_min\" = 14\n[languages]\nenabled = [\"it\", \"en\"]\ndefault = \"it\"\n", "1.0.0").unwrap();
        assert_eq!(p.defaults["security.password_min"], 14);
        assert_eq!(p.defaults["lang.default"], "it");
        assert!(load("[defaults]\n\"no.such\" = 1\n", "1.0.0").unwrap_err().message.contains("no.such"));
        assert!(load("[defaults]\n\"security.password_min\" = \"many\"\n", "1.0.0").is_err());
    }

    #[test]
    fn locked_keys_must_be_settings() {
        let p = load("[locked]\nkeys = [\"theme\", \"identity.name\"]\n", "1.0.0").unwrap();
        assert!(p.is_locked("theme") && !p.is_locked("layout"));
        assert!(load("[locked]\nkeys = [\"nope\"]\n", "1.0.0").unwrap_err().message.contains("nope"));
    }

    #[test]
    fn bootstrap_and_database_entries_are_checked() {
        assert!(load("[bootstrap]\ntenant = \"Work Place\"\n", "1.0.0").is_err());
        assert!(load("[bootstrap]\nadmin_email = \"nope\"\n", "1.0.0").is_err());
        assert!(load("[database]\nextensions = [\"post gis\"]\n", "1.0.0").is_err());
        let p = load(
            "[bootstrap]\ntenant = \"work\"\ntrial_days = 30\n[database]\nextensions = [\"postgis\"]\n",
            "1.0.0",
        )
        .unwrap();
        assert_eq!(p.bootstrap.trial_days, Some(30));
        assert_eq!(p.extensions, ["postgis"]);
    }

    #[test]
    fn bootstrap_quotas_are_checked_and_converted() {
        assert!(load(
            "[bootstrap.quota]
people = -1
",
            "1.0.0"
        )
        .is_err());
        assert!(load(
            "[bootstrap.quota]
storage_mb = 5000000000
",
            "1.0.0"
        )
        .is_err());
        let p = load(
            "[bootstrap.quota]
storage_mb = 2
people = 5
",
            "1.0.0",
        )
        .unwrap();
        let v = p.bootstrap.quota.unwrap().to_settings().unwrap();
        assert_eq!(v["storage"]["limit"], 2_097_152);
        assert_eq!(v["people"]["limit"], 5);
        assert!(v.get("items").is_none());
        assert!(BootstrapQuota::default().to_settings().is_none());
    }

    #[test]
    fn the_missing_extension_message_names_it() {
        let m = missing_message(&["postgis".to_string()]);
        assert!(m.contains("postgis") && m.contains("create extension"), "{m}");
    }
}
