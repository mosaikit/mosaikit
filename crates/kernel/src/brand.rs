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
    /// The map of the shell (where an area is drawn): the source of the tiles. Default OpenStreetMap; a product with its
    /// own tile server sets `[map] tiles`, `attribution` and `max_zoom`. The address of the tiles is allowed in the
    /// content-security policy of the shell (images).
    #[serde(default)]
    pub map: Option<BrandMap>,
    /// Default pages of the product for a tenant that composed none: `login` (sign-in page) and `home`, each a file
    /// `pages/<name>.json` of the brand folder with the `{ options, blocks }` of the pages of a tenant (checked when
    /// the brand is loaded). A file `pages/<name>.<lang>.json` is the page for that language. A page the tenant
    /// publishes replaces the default.
    #[serde(default)]
    pub pages: BTreeMap<String, String>,
    /// The default pages, cleaned: page -> language (`""` for every language) -> `{ options, blocks }`.
    #[serde(skip)]
    pub page_defaults: BTreeMap<String, BTreeMap<String, serde_json::Value>>,
    #[serde(skip)]
    pub dir: Option<PathBuf>,
}

/// `[map]` of `brand.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BrandMap {
    /// address of the tiles with `{z}`, `{x}`, `{y}` (and `{s}` for a subdomain, `{r}` for the retina suffix)
    pub tiles: String,
    /// the credit that is shown on the map (plain text; the licence of the tiles asks for it)
    #[serde(default)]
    pub attribution: String,
    /// the deepest zoom of the tiles (default 18)
    #[serde(default = "d_max_zoom")]
    pub max_zoom: u8,
}

fn d_max_zoom() -> u8 {
    18
}

const OSM_TILES: &str = "https://tile.openstreetmap.org/{z}/{x}/{y}.png";

impl BrandMap {
    fn osm() -> BrandMap {
        BrandMap {
            tiles: OSM_TILES.into(), attribution: "© OpenStreetMap contributors".into(), max_zoom: 18
        }
    }

    fn validate(&self) -> Result<()> {
        let t = &self.tiles;
        if t.len() > 300 || !["{z}", "{x}", "{y}"].iter().all(|p| t.contains(p)) {
            return Err(Error::bad(
                "brand.toml: [map] tiles needs {z}, {x} and {y} (300 characters at most)",
            ));
        }
        let probe = t
            .replace("{s}", "a")
            .replace("{r}", "")
            .replace("{z}", "0")
            .replace("{x}", "0")
            .replace("{y}", "0");
        let u =
            url::Url::parse(&probe).map_err(|_| Error::bad("brand.toml: [map] tiles is not an address"))?;
        if !matches!(u.scheme(), "http" | "https") || u.host_str().is_none() {
            return Err(Error::bad("brand.toml: [map] tiles must be an http or https address"));
        }
        if self.attribution.chars().count() > 200 || !(1..=22).contains(&self.max_zoom) {
            return Err(Error::bad(
                "brand.toml: [map] attribution has 200 characters at most, max_zoom is 1 to 22",
            ));
        }
        Ok(())
    }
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

/// The default pages of `[pages]`: the file of each page and its `<name>.<lang>.json` variants, cleaned as the pages of a tenant.
fn load_pages(
    dir: &Path,
    pages: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, BTreeMap<String, serde_json::Value>>> {
    let mut out = BTreeMap::new();
    for (page, file) in pages {
        let stem = file.strip_prefix("pages/").and_then(|f| f.strip_suffix(".json"));
        let ok = matches!(page.as_str(), "login" | "home")
            && stem.is_some_and(|n| !n.contains('/') && !n.contains('.') && safe_file(n))
            && dir.join(file).is_file();
        if !ok {
            return Err(Error::bad(format!(
                "brand.toml: [pages] {page} = \"{file}\": the page is login or home and the file is pages/<name>.json of {}",
                dir.display()
            )));
        }
        let stem = stem.unwrap_or_default();
        let mut langs = BTreeMap::new();
        let read = |path: &Path| -> Result<serde_json::Value> {
            let text = std::fs::read_to_string(path)
                .map_err(|e| Error::bad(format!("brand.toml: {}: {e}", path.display())))?;
            let v: serde_json::Value = serde_json::from_str(&text)
                .map_err(|e| Error::bad(format!("brand.toml: {}: {e}", path.display())))?;
            crate::tenant_pages::clean(page, &v)
                .map_err(|e| Error::bad(format!("brand.toml: {}: {}", path.display(), e.message)))
        };
        langs.insert(String::new(), read(&dir.join(file))?);
        if let Ok(entries) = std::fs::read_dir(dir.join("pages")) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                let Some(lang) = name.strip_prefix(&format!("{stem}.")).and_then(|r| r.strip_suffix(".json"))
                else {
                    continue;
                };
                if !lang.is_empty()
                    && lang.len() <= 8
                    && lang.bytes().all(|c| c.is_ascii_lowercase() || c == b'-')
                {
                    langs.insert(lang.to_string(), read(&e.path())?);
                }
            }
        }
        out.insert(page.clone(), langs);
    }
    Ok(out)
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
        if let Some(m) = &b.map {
            m.validate()?;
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
        b.page_defaults = load_pages(dir, &b.pages)?;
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

    /// The tiles of the map (the product's, or OpenStreetMap).
    pub fn map(&self) -> BrandMap {
        self.map.clone().unwrap_or_else(BrandMap::osm)
    }

    /// What the content-security policy must allow to load the tiles: the origin of the tile server (`{s}.` becomes
    /// `*.`).
    pub fn tile_origin(&self) -> String {
        let t = self.map().tiles;
        let rest = t.split_once("://").map(|(s, r)| (s.to_string(), r.to_string())).unwrap_or_default();
        let host = rest.1.split('/').next().unwrap_or_default().replace("{s}.", "*.");
        format!("{}://{host}", rest.0)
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
            "map": self.map(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_pages_are_loaded_cleaned_and_checked() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("pages")).unwrap();
        let page =
            r#"{"options":{"background":"soft"},"blocks":[{"type":"heading","text":"Welcome","level":1}]}"#;
        std::fs::write(dir.path().join("pages/home.json"), page).unwrap();
        std::fs::write(dir.path().join("pages/home.it.json"), page.replace("Welcome", "Benvenuti")).unwrap();
        std::fs::write(dir.path().join("brand.toml"), "[pages]\nhome = \"pages/home.json\"\n").unwrap();
        let b = Brand::load(dir.path()).unwrap();
        let home = &b.page_defaults["home"];
        assert_eq!(home[""]["blocks"][0]["text"], "Welcome");
        assert_eq!(home[""]["blocks"][0]["align"], "left", "the page is cleaned");
        assert_eq!(home["it"]["blocks"][0]["text"], "Benvenuti");
        assert!(!b.page_defaults.contains_key("login"));

        for (toml, file) in [
            ("[pages]\nhome = \"../x.json\"\n", None),
            ("[pages]\nhome = \"pages/missing.json\"\n", None),
            ("[pages]\nother = \"pages/home.json\"\n", None),
            ("[pages]\nhome = \"pages/home.json\"\n", Some(r#"{"blocks":[{"type":"script"}]}"#)),
            ("[pages]\nhome = \"pages/home.json\"\n", Some("not json")),
        ] {
            if let Some(f) = file {
                std::fs::write(dir.path().join("pages/home.json"), f).unwrap();
            }
            std::fs::write(dir.path().join("brand.toml"), toml).unwrap();
            assert!(Brand::load(dir.path()).is_err(), "{toml}");
        }
    }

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
    fn the_map_of_the_product_has_its_own_tiles() {
        let dir = tempfile::tempdir().unwrap();
        let write = |t: &str| std::fs::write(dir.path().join("brand.toml"), t).unwrap();
        // none: OpenStreetMap
        write("name = \"A\"");
        let b = Brand::load(dir.path()).unwrap();
        assert_eq!(b.map().tiles, "https://tile.openstreetmap.org/{z}/{x}/{y}.png");
        assert_eq!(b.tile_origin(), "https://tile.openstreetmap.org");
        assert_eq!(b.public()["map"]["max_zoom"], 18);
        // the product's own, with a subdomain
        write("[map]\ntiles = \"https://{s}.tiles.example.org/base/{z}/{x}/{y}.png\"\nattribution = \"Example\"\nmax_zoom = 16");
        let b = Brand::load(dir.path()).unwrap();
        assert_eq!(b.tile_origin(), "https://*.tiles.example.org");
        assert_eq!(
            (b.public()["map"]["attribution"].clone(), b.public()["map"]["max_zoom"].clone()),
            (serde_json::json!("Example"), serde_json::json!(16))
        );
        for bad in [
            "[map]\ntiles = \"https://t.example.org/{z}/{x}.png\"",
            "[map]\ntiles = \"ftp://t.example.org/{z}/{x}/{y}.png\"",
            "[map]\ntiles = \"https://t.example.org/{z}/{x}/{y}.png\"\nmax_zoom = 40",
            "[map]\ntiles = \"https://t.example.org/{z}/{x}/{y}.png\"\nother = 1",
        ] {
            write(bad);
            assert!(Brand::load(dir.path()).is_err(), "{bad}");
        }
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
