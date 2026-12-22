//! Brand of the product: name, version, texts, logo, favicon, colours.
//!
//! A distribution based on Mosaikit provides a folder with
//! `brand.toml` and the files it names; without a folder the Mosaikit brand is used.
//! See `branding/brand.toml` for the list of properties.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// A text of the brand: one plain string, or one string per language (`en`, `it`, ...).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum LText {
    Plain(String),
    PerLang(BTreeMap<String, String>),
}

impl Default for LText {
    fn default() -> LText {
        LText::Plain(String::new())
    }
}

impl From<&str> for LText {
    fn from(s: &str) -> LText {
        LText::Plain(s.to_string())
    }
}

impl LText {
    /// The text without a language: the plain string, else the `en` one, else the first one.
    pub fn plain(&self) -> &str {
        match self {
            LText::Plain(s) => s,
            LText::PerLang(m) => m.get("en").or_else(|| m.values().next()).map(String::as_str).unwrap_or(""),
        }
    }

    /// The texts of the languages, when there are any.
    pub fn per_lang(&self) -> Option<&BTreeMap<String, String>> {
        match self {
            LText::PerLang(m) if !m.is_empty() => Some(m),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Brand {
    /// name of the product (page title, sign-in, notification area)
    #[serde(default = "d_name")]
    pub name: String,
    /// version of the product (default: the one of Mosaikit)
    #[serde(default)]
    pub version: Option<String>,
    /// phrase under the name on the sign-in page
    #[serde(default = "d_tagline")]
    pub tagline: LText,
    /// message on the sign-in page (e.g. whom to ask for an account)
    #[serde(default)]
    pub login_message: LText,
    /// footer text (e.g. copyright)
    #[serde(default)]
    pub footer: LText,
    /// support or documentation address
    #[serde(default)]
    pub support_url: Option<String>,
    /// file of the logo in the brand folder (svg, png, webp)
    #[serde(default)]
    pub logo: Option<String>,
    /// file of the favicon (svg, png, ico)
    #[serde(default)]
    pub favicon: Option<String>,
    /// icon for the notification area and the desktop executable (ico)
    #[serde(default)]
    pub icon: Option<String>,
    /// A static landing page of the product, served at `/` in place of the sign-in page when the platform has two
    /// or more active tenants (one tenant: no landing, `/` leads to it). A file of the brand folder, with its
    /// assets in the same folder, for example `landing/index.html`; the assets are served at `/landing/...` and the
    /// shell is also at `/app/`. The page may use `<mosaikit-tenant-picker>` (script `/picker.js`).
    #[serde(default)]
    pub landing: Option<String>,
    /// Who is listed on the sign-in page and in the picker when there are two or more tenants: `all` (default),
    /// `opt_in` (only the tenants whose Tenant Manager chose to be listed) or `none` (nobody: the person types the
    /// name of the organization, an exact match).
    #[serde(default = "d_directory")]
    pub tenant_directory: String,
    /// colours of the theme: accent, bg, panel, panel2, line, fg, dim, ok, err
    #[serde(default)]
    pub colors: BTreeMap<String, String>,
    #[serde(skip)]
    pub dir: Option<PathBuf>,
}

fn d_directory() -> String {
    "all".into()
}
fn d_name() -> String {
    "Mosaikit".into()
}
fn d_tagline() -> LText {
    "apps, data and sharing for every tenant".into()
}

impl Default for Brand {
    fn default() -> Brand {
        toml::from_str("").expect("default brand")
    }
}

/// Allowed colours and the matching CSS variable.
const COLORS: &[(&str, &str)] = &[
    ("accent", "--acc"),
    ("bg", "--bg"),
    ("panel", "--panel"),
    ("panel2", "--panel2"),
    ("line", "--line"),
    ("fg", "--fg"),
    ("dim", "--dim"),
    ("ok", "--ok"),
    ("err", "--err"),
];

/// Only `#rgb`, `#rrggbb`, `#rrggbbaa`: no arbitrary CSS in the page.
fn hex_color(v: &str) -> Option<(u8, u8, u8)> {
    let h = v.strip_prefix('#')?;
    if !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let p = |s: &str| u8::from_str_radix(s, 16).ok();
    match h.len() {
        3 => {
            let c: Vec<String> = h.chars().map(|c| format!("{c}{c}")).collect();
            Some((p(&c[0])?, p(&c[1])?, p(&c[2])?))
        }
        6 | 8 => Some((p(&h[0..2])?, p(&h[2..4])?, p(&h[4..6])?)),
        _ => None,
    }
}

/// File of the brand folder: plain names only, no paths.
fn safe_file(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\']) && !name.starts_with('.') && name.len() < 128
}

impl Brand {
    /// Reads `<dir>/brand.toml` and checks colours and files.
    pub fn load(dir: &Path) -> Result<Brand> {
        let file = dir.join("brand.toml");
        let text =
            std::fs::read_to_string(&file).map_err(|e| Error::bad(format!("{}: {e}", file.display())))?;
        let mut b: Brand =
            toml::from_str(&text).map_err(|e| Error::bad(format!("{}: {e}", file.display())))?;
        for (k, v) in &b.colors {
            if !COLORS.iter().any(|(n, _)| n == k) {
                return Err(Error::bad(format!("brand.toml: unknown colour {k}")));
            }
            if hex_color(v).is_none() {
                return Err(Error::bad(format!("brand.toml: invalid colour {k}: {v} (expected #rrggbb)")));
            }
        }
        for f in [&b.logo, &b.favicon, &b.icon].into_iter().flatten() {
            if !safe_file(f) || !dir.join(f).is_file() {
                return Err(Error::bad(format!("brand.toml: file {f} not found in {}", dir.display())));
            }
        }
        if !matches!(b.tenant_directory.as_str(), "all" | "opt_in" | "none") {
            return Err(Error::bad("brand.toml: tenant_directory is all, opt_in or none"));
        }
        if let Some(l) = &b.landing {
            let ok = l.starts_with("landing/")
                && !l.is_empty()
                && l.len() < 200
                && l.split('/').all(safe_file)
                && dir.join(l).is_file();
            if !ok {
                return Err(Error::bad(format!("brand.toml: landing {l} not found in {}", dir.display())));
            }
        }
        b.dir = Some(dir.to_path_buf());
        Ok(b)
    }

    pub fn version(&self) -> &str {
        self.version.as_deref().unwrap_or(crate::KERNEL_VERSION)
    }

    /// CSS rules with the colours of the brand (the transparent variants of the accent too).
    pub fn css(&self) -> String {
        let mut out = String::new();
        for (k, var) in COLORS {
            if let Some(v) = self.colors.get(*k) {
                out.push_str(&format!("{var}:{v};"));
                if *k == "accent" {
                    if let Some((r, g, b)) = hex_color(v) {
                        out.push_str(&format!(
                            "--acc-soft:rgba({r},{g},{b},0.12);--acc-line:rgba({r},{g},{b},0.45);--acc-glow:rgba({r},{g},{b},0.22);"
                        ));
                    }
                }
            }
        }
        if out.is_empty() {
            String::new()
        } else {
            format!(":root{{{out}}}")
        }
    }

    /// Path of a brand file (logo, favicon, icon), if configured.
    pub fn file(&self, which: &str) -> Option<PathBuf> {
        let name = match which {
            "logo" => self.logo.as_ref(),
            "favicon" => self.favicon.as_ref(),
            "icon" => self.icon.as_ref(),
            _ => None,
        }?;
        Some(self.dir.as_ref()?.join(name))
    }

    /// Public data for the UI (sign-in page included).
    pub fn public(&self) -> serde_json::Value {
        // the plain values keep their name; the texts of a language are in `texts`
        let mut texts = serde_json::Map::new();
        for (k, v) in
            [("tagline", &self.tagline), ("login_message", &self.login_message), ("footer", &self.footer)]
        {
            if let Some(m) = v.per_lang() {
                texts.insert(k.into(), serde_json::json!(m));
            }
        }
        serde_json::json!({
            "name": self.name,
            "version": self.version(),
            "kernel_version": crate::KERNEL_VERSION,
            "tagline": self.tagline.plain(),
            "login_message": self.login_message.plain(),
            "footer": self.footer.plain(),
            "texts": texts,
            "support_url": self.support_url,
            "logo": self.logo.is_some(),
            "landing": self.landing.is_some(),
            "tenant_directory": self.tenant_directory,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validated_colours_and_css() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("logo.svg"), "<svg/>").unwrap();
        std::fs::write(
            dir.path().join("brand.toml"),
            "name = \"Atlante\"\nversion = \"2.1.0\"\nlogo = \"logo.svg\"\n[colors]\naccent = \"#1e88e5\"\n",
        )
        .unwrap();
        let b = Brand::load(dir.path()).unwrap();
        assert_eq!(b.name, "Atlante");
        assert_eq!(b.version(), "2.1.0");
        assert!(b.css().contains("--acc:#1e88e5;--acc-soft:rgba(30,136,229,0.12)"));
        assert!(b.file("logo").unwrap().ends_with("logo.svg"));

        for bad in [
            "[colors]\naccent = \"red;}body{display:none\"",
            "[colors]\nbackground = \"#000\"",
            "logo = \"../secret.svg\"",
            "logo = \"missing.svg\"",
        ] {
            std::fs::write(dir.path().join("brand.toml"), bad).unwrap();
            assert!(Brand::load(dir.path()).is_err(), "{bad}");
        }
        // one text per language, or one plain string
        std::fs::write(
            dir.path().join("brand.toml"),
            "tagline = \"Maps\"
[login_message]
it = \"Per un account scrivi a noi\"
en = \"Write to us\"
[footer]
it = \"Solo italiano\"
",
        )
        .unwrap();
        let b = Brand::load(dir.path()).unwrap();
        let p = b.public();
        assert_eq!(p["tagline"], "Maps");
        assert_eq!(p["login_message"], "Write to us");
        assert_eq!(p["footer"], "Solo italiano");
        assert_eq!(p["texts"]["login_message"]["it"], "Per un account scrivi a noi");
        assert!(p["texts"].get("tagline").is_none());
        assert_eq!(Brand::default().name, "Mosaikit");
        assert_eq!(Brand::default().css(), "");
    }
}
