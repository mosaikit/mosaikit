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
    /// Fonts of the product, files `.woff2` of the brand folder: `display` (headings) and `mono` (code, figures). They
    /// are served by the platform itself (`/brand/font/display`) and applied to the shell, the sign-in page and the
    /// Home.
    #[serde(default)]
    pub fonts: BTreeMap<String, String>,
    /// The theme of the product, light and dark (`[theme]`, `[theme.light]`, `[theme.dark]`): the variables of the
    /// themes of the shell (`background`, `foreground`, `primary`, ...), colours only. Kept as the platform theme
    /// `brand` and the default one until the Administrator chooses another; the contrast of the pairs that must read is
    /// checked when the brand is loaded (WCAG AA, as the theme editor does).
    #[serde(default)]
    pub theme: Option<BrandTheme>,
    #[serde(skip)]
    pub dir: Option<PathBuf>,
}

/// `[theme]` of `brand.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct BrandTheme {
    /// name shown in the list of themes
    #[serde(default = "d_theme_name")]
    pub name: String,
    #[serde(default)]
    pub light: BTreeMap<String, String>,
    #[serde(default)]
    pub dark: BTreeMap<String, String>,
}

fn d_theme_name() -> String {
    "Product".into()
}

impl BrandTheme {
    /// The variables with their `--` prefix (`primary` and `--primary` both work).
    pub fn variables(vars: &BTreeMap<String, String>) -> BTreeMap<String, String> {
        vars.iter()
            .map(|(k, v)| (if k.starts_with("--") { k.clone() } else { format!("--{k}") }, v.clone()))
            .collect()
    }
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
/// Largest font file of the brand.
const FONT_MAX: u64 = 1 << 20;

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
        for (k, f) in &b.fonts {
            if !matches!(k.as_str(), "display" | "mono") {
                return Err(Error::bad(format!("brand.toml: unknown font {k} (display, mono)")));
            }
            let path = dir.join(f);
            let ok = safe_file(f)
                && f.to_lowercase().ends_with(".woff2")
                && path.is_file()
                && std::fs::metadata(&path).is_ok_and(|m| m.len() <= FONT_MAX);
            if !ok {
                return Err(Error::bad(format!(
                    "brand.toml: font {f} must be a .woff2 file of at most {} KB in {}",
                    FONT_MAX / 1024,
                    dir.display()
                )));
            }
        }
        if let Some(t) = &b.theme {
            crate::tenancy::themes::validate_brand(
                &t.name,
                &BrandTheme::variables(&t.light),
                &BrandTheme::variables(&t.dark),
            )
            .map_err(|e| Error::bad(format!("brand.toml: [theme]: {}", e.message)))?;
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
    pub fn css(&self, app_url: &str) -> String {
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
        let mut css = if out.is_empty() { String::new() } else { format!(":root{{{out}}}") };
        // fonts of the product: served by the platform, same origin; headings and code follow them
        let base = app_url.trim_end_matches('/');
        for (key, family, rule) in [
            ("display", "Product Display", "h1,h2,h3,h4,.font-display{font-family:var(--font-display)}"),
            ("mono", "Product Mono", "code,kbd,pre,samp,.font-mono{font-family:var(--font-mono)}"),
        ] {
            if self.fonts.contains_key(key) {
                css.push_str(&format!(
                    "@font-face{{font-family:\"{family}\";src:url(\"{base}/brand/font/{key}\") format(\"woff2\");font-display:swap}}\
                     :root{{--font-{key}:\"{family}\",{fallback};}}{rule}",
                    fallback = if key == "mono" { "ui-monospace,SFMono-Regular,Menlo,Consolas,monospace" } else { "var(--font-sans,system-ui),sans-serif" },
                ));
            }
        }
        css
    }

    /// A font file of the brand, by the name `display` or `mono`.
    pub fn font_path(&self, which: &str) -> Option<PathBuf> {
        Some(self.dir.as_ref()?.join(self.fonts.get(which)?))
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
        assert!(b.css("http://x").contains("--acc:#1e88e5;--acc-soft:rgba(30,136,229,0.12)"));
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
        assert_eq!(Brand::default().css("http://x"), "");
    }

    #[test]
    fn fonts_and_a_theme_of_the_product() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("d.woff2"), b"wOF2").unwrap();
        std::fs::write(dir.path().join("d.ttf"), b"x").unwrap();
        let theme = "[theme]\nname = \"Atlas\"\n[theme.light]\nbackground = \"#ffffff\"\nforeground = \"#111111\"\nprimary = \"#0b5ed7\"\nprimary-foreground = \"#ffffff\"\nband = \"#0b5ed7\"\nband-foreground = \"#ffffff\"\n[theme.dark]\nbackground = \"#101418\"\nforeground = \"#f2f2f2\"\nprimary = \"#6ea8fe\"\nprimary-foreground = \"#101418\"\nband = \"#16202c\"\nband-foreground = \"#f2f2f2\"\n";
        let write = |t: &str| std::fs::write(dir.path().join("brand.toml"), t).unwrap();
        write(&format!("[fonts]\ndisplay = \"d.woff2\"\n{theme}"));
        let b = Brand::load(dir.path()).unwrap();
        let css = b.css("http://x/");
        assert!(
            css.contains(
                "@font-face{font-family:\"Product Display\";src:url(\"http://x/brand/font/display\")"
            ),
            "{css}"
        );
        assert!(!css.contains("Product Mono"));
        assert!(b.font_path("display").is_some() && b.font_path("mono").is_none());
        assert_eq!(b.theme.as_ref().unwrap().name, "Atlas");
        for bad in [
            "[fonts]\ndisplay = \"d.ttf\"".to_string(),
            "[fonts]\ndisplay = \"missing.woff2\"".to_string(),
            "[fonts]\nbody = \"d.woff2\"".to_string(),
            "[fonts]\ndisplay = \"../d.woff2\"".to_string(),
            // low contrast: grey text on white
            theme.replace("foreground = \"#111111\"", "foreground = \"#dddddd\""),
            // not a colour of the theme
            theme.replace("[theme.light]", "[theme.light]\nbackground-image = \"#ffffff\""),
        ] {
            write(&bad);
            assert!(Brand::load(dir.path()).is_err(), "{bad}");
        }
    }
}
