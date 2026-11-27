//! What the official plugins are called and how the default sidebar groups them: the data of the product wizard.
//!
//! It mirrors `[[nav_groups]]` of the `distribution.toml` of the platform and the plugins of `mosaikit-plugins`.
//! A plugin that is not here can still be named by its full id.

/// One group of the sidebar: id, label, icon, the short names of its plugins.
pub struct Group {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
    pub apps: &'static [&'static str],
}

pub const GROUPS: &[Group] = &[
    Group {
        id: "information",
        label: "Information",
        icon: "book-open",
        apps: &["files", "notes", "snippets", "bookmarks", "whiteboard", "static-site"],
    },
    Group {
        id: "work",
        label: "Work",
        icon: "briefcase",
        apps: &["tasks", "projects", "calendar", "dashboard", "maps"],
    },
    Group {
        id: "communication",
        label: "Com",
        icon: "message-square",
        apps: &["chat", "meet", "announcements"],
    },
    Group {
        id: "people",
        label: "People",
        icon: "users",
        apps: &["contacts", "approvals", "forms", "surveys", "polls"],
    },
];

/// Languages the shell has built in besides English.
pub const BUILT_IN_LANGUAGES: &[&str] = &["it"];
/// Languages that come as language plugins (`com.mosaikit.lang-<code>`).
pub const LANGUAGE_PACKS: &[&str] = &["ar", "es", "fr", "nl", "pt", "ru", "zh"];

const PREFIX: &str = "com.mosaikit.";

/// The id of an official plugin from its short name (`notes`), or the id itself when it is one already.
pub fn plugin_id(name: &str) -> String {
    if name.contains('.') {
        name.to_string()
    } else {
        format!("{PREFIX}{name}")
    }
}

/// Every official app of the catalog, by short name.
pub fn all_apps() -> Vec<&'static str> {
    GROUPS.iter().flat_map(|g| g.apps.iter().copied()).collect()
}

/// Is this short name (or id) an app of the catalog?
pub fn is_app(name: &str) -> bool {
    let short = name.strip_prefix(PREFIX).unwrap_or(name);
    all_apps().contains(&short)
}

/// Is this a language the product can enable (built in or a language plugin)?
pub fn is_language(code: &str) -> bool {
    code == "en" || BUILT_IN_LANGUAGES.contains(&code) || LANGUAGE_PACKS.contains(&code)
}

/// The plugin a language needs, if any.
pub fn language_plugin(code: &str) -> Option<String> {
    LANGUAGE_PACKS.contains(&code).then(|| format!("{PREFIX}lang-{code}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn short_names_and_ids() {
        assert_eq!(plugin_id("notes"), "com.mosaikit.notes");
        assert_eq!(plugin_id("com.acme.x"), "com.acme.x");
        assert!(is_app("notes") && is_app("com.mosaikit.notes") && !is_app("nope"));
        assert!(is_language("it") && is_language("fr") && is_language("en") && !is_language("tlh"));
        assert_eq!(language_plugin("fr").as_deref(), Some("com.mosaikit.lang-fr"));
        assert_eq!(language_plugin("it"), None, "Italian is built in");
    }

    /// The catalog is a copy of the sidebar groups of the platform: when the platform changes them, this fails.
    #[test]
    fn the_catalog_is_the_default_sidebar_of_the_platform() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let Ok(text) = std::fs::read_to_string(root.join("distribution.toml")) else { return };
        let v: toml::Value = toml::from_str(&text).unwrap();
        let groups = v["nav_groups"].as_array().unwrap();
        assert_eq!(groups.len(), GROUPS.len());
        for (g, mine) in groups.iter().zip(GROUPS) {
            assert_eq!(g["id"].as_str(), Some(mine.id));
            assert_eq!(g["label"].as_str(), Some(mine.label));
            assert_eq!(g["icon"].as_str(), Some(mine.icon));
            let theirs: Vec<&str> =
                g["plugins"].as_array().unwrap().iter().filter_map(|p| p.as_str()).collect();
            let ours: Vec<String> = mine.apps.iter().map(|a| plugin_id(a)).collect();
            assert_eq!(theirs, ours, "group {}", mine.id);
        }
    }

    /// Every app is a plugin of `mosaikit-plugins` with that id, and so is every language pack (when the sibling is there).
    #[test]
    fn the_names_are_plugins_of_mosaikit_plugins() {
        let plugins = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../mosaikit-plugins");
        if !plugins.is_dir() {
            return;
        }
        let id_of = |dir: &str| -> Option<String> {
            let t = std::fs::read_to_string(plugins.join(dir).join("plugin.toml")).ok()?;
            toml::from_str::<toml::Value>(&t).ok()?["id"].as_str().map(str::to_string)
        };
        for a in all_apps() {
            assert_eq!(id_of(a).as_deref(), Some(plugin_id(a).as_str()), "app {a}");
        }
        for l in LANGUAGE_PACKS {
            assert_eq!(id_of(&format!("lang-{l}")), language_plugin(l), "language {l}");
        }
    }
}
