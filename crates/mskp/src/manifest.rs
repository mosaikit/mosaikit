//! Manifest v3 (`plugin.toml`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{is_identifier, is_safe_path, Error, Result, Version, VersionReq};

/// Version of the plugin API (logic ABI, SDK, UI package) supported by the kernel: what a plugin declares
/// with `[requires] api`.
pub const API_VERSION: u32 = 1;
/// Old name of [`API_VERSION`] (the manifest key `abi`).
pub const ABI_VERSION: u32 = API_VERSION;

/// Columns the host adds to every table of a plugin.
const RESERVED_FIELDS: &[&str] = &["resource_id", "tenant_id", "id", "owner", "my_level"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: String,
    /// Deprecated: use `[requires] api`. Kept for one major version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub abi: Option<u32>,
    /// Deprecated: use `[requires] mosaikit`. Kept for one major version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_kernel: Option<String>,
    #[serde(default)]
    pub description: String,
    /// Brochure of the plugin (optional): who made it, under which licence, where to read more, a longer
    /// text (paragraphs separated by a blank line) and pictures of it (files of `media/` in the package).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    /// address of a page about the plugin (`http://` or `https://`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homepage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    /// names of image files of `media/` (png, jpg, webp or svg), at most 8, shown as a gallery
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub screenshots: Vec<String>,
    /// `app` (pages of its own, in the sidebar), `service` (works behind the scenes) or `extension`
    /// (extends another plugin). Absent: `extension` with `[extends]`, `app` with `[ui]`, else `service`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<PluginKind>,
    /// Name of the icon in the set of the shell (Lucide, e.g. `notebook-pen`); the shell shows a
    /// default icon for names it does not know. `contribution.icon` stays for older hosts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// An illustrated icon: the name of an image of `media/` (png, webp, jpg or svg; the same names as `screenshots`).
    /// A layout may show it in place of the line icon (the shell publishes it for the layouts that ask for it); without
    /// one, or in a layout that does not use it, the line icon stays. Needs a host that knows the field (1.5 or later).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_image: Option<String>,
    /// Deprecated, optional: emoji icon and label for older hosts. Absent: the label is `name` and the icon a default.
    #[serde(default)]
    pub contribution: Contribution,
    #[serde(default)]
    pub resources: Vec<ResourceDecl>,
    #[serde(default)]
    pub ui: Option<UiDecl>,
    #[serde(default)]
    pub permissions: Permissions,
    #[serde(default)]
    pub kpi: Vec<KpiDecl>,
    #[serde(default)]
    pub requires: Requires,
    /// Jobs a person may put on a timetable (`[[schedules]]`): at most [`MAX_SCHEDULES`]. Each one names a
    /// run command (`permissions.run_commands`) and the service that is told to run it. Sensitive: the job
    /// runs later with the rights of the person who registered it. Needs `[requires] mosaikit = ">=1.0"`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub schedules: Vec<ScheduleDecl>,
    /// Tools the AI assistant and the MCP server may call for this plugin (`[[assistant_tools]]`): at most
    /// [`MAX_ASSISTANT_TOOLS`]. Each one points to a command of the plugin; the command runs with the rights of the person.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assistant_tools: Vec<AssistantToolDecl>,
    /// Domain context for the assistant (`[assistant] prompt`), at most [`MAX_ASSISTANT_PROMPT`] characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assistant: Option<AssistantDecl>,
    /// Permissions of the people in the plugin beyond the standard ones of the kernel (`use`,
    /// `create`, `delete`, `share`), given by the permission profiles of the tenant. The kernel
    /// sends the permissions of the caller to the logic (`ctx.perms`) and to the UI: the plugin
    /// enforces its own ones.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub user_permissions: Vec<UserPermission>,
    /// The plugin an extension extends (`kind = "extension"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extends: Option<Extends>,
    /// What an extension adds to the plugin it extends: fields and actions on its resources.
    #[serde(default, skip_serializing_if = "ExtensionDecl::is_empty")]
    pub extension: ExtensionDecl,
    /// Settings of the plugin at platform level, chosen by the Administrator (`[[config]]`); the
    /// logic reads them in `ctx.config`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub config: Vec<ConfigDecl>,
    /// The pages of the plugin work for people who are not signed in, read only (`public_read = true`): the
    /// platform opens to a visitor the reads of the plugin on what is published on the Home, and nothing else
    /// (no create, change, delete, share, command or schedule). The plugin must hide what it cannot do for a reader.
    /// Needs `[requires] mosaikit = ">=1.6"`: older hosts do not know the field and refuse the package.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub public_read: bool,
    /// Hooks of the review of publications (`[publication]`): the kernel asks the plugin before a request and
    /// again before an approval (`can_publish`), and asks what becomes public (`describe`).
    #[serde(default, skip_serializing_if = "PublicationDecl::is_empty")]
    pub publication: PublicationDecl,
    /// Fields the plugin adds to the metadata sheet of its items (`[[metadata]]`), for every kind or for one (`resource`).
    /// The sheet has a base profile every item has; these come after it, with their own checks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub metadata: Vec<MetadataDecl>,
    /// Commands the page of a public link may call (`[[public_commands]]`): read only, on the
    /// resource of the link, with no user. The Administrator sees them when the plugin is installed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub public_commands: Vec<PublicCommandDecl>,
    /// Kinds of things the plugin can list for other apps (`[[resource_provider]]`), outside the resources of the platform:
    /// layers of a map server, records of a registry. The logic answers the commands `resource.list`, `resource.describe`
    /// and `resource.open` (docs/devkit/manifest.md, "Resource providers"). The platform offers them in the picker.
    #[serde(default, rename = "resource_provider", skip_serializing_if = "Vec::is_empty")]
    pub resource_providers: Vec<ResourceProviderDecl>,
    /// What the plugin contributes to a point another plugin offers (`[[contributes]]`): a provider of
    /// data for a hub, a kind of widget for a dashboard. The platform lists them for the plugins that
    /// declare the point in `[permissions] contributions`; nothing else changes.
    #[serde(default)]
    pub contributes: Vec<ContributionDecl>,
    /// Rules of the tables of the plugin that go beyond the default (`[[tables]]`): who may write rows.
    #[serde(default)]
    pub tables: Vec<TableDecl>,
    /// Pages of this plugin that another plugin may show inside its own page (`[[embeds]]`), for a resource of this plugin.
    #[serde(default)]
    pub embeds: Vec<EmbedDecl>,
    /// Kinds of folder of the Files area the plugin knows (`[[folder_profiles]]`): when a person unpacks a zip
    /// into a folder that has one of the marker files, the kernel tells them the plugin can take it further.
    /// Only names at the root are looked at; no code runs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub folder_profiles: Vec<FolderProfileDecl>,
    /// Keys of outside services the plugin uses (`[[service_keys]]`): the keys pages of the platform,
    /// of the tenants and of the people list only the services the installed plugins declare. The
    /// logic reads the key in use for the caller (own, else the tenant's, else the platform's).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub service_keys: Vec<ServiceKeyDecl>,
    /// Texts in other languages (`[i18n.it]`, ...); the texts above are the English ones.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub i18n: BTreeMap<String, Translation>,
    /// Name a distribution gives the app in its sidebar, page title and search (`[[plugin_labels]]`): set by the
    /// kernel when it loads the plugin, never read from a manifest. It wins over every language.
    #[serde(skip)]
    pub display: Option<DisplayOverride>,
    /// `[search]`: a command of the logic the kernel calls with `{ "q": ... }` to add results to the
    /// search of the shell (titles and searchable fields are found without it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<SearchDecl>,
    /// The pages of an app in the navigation of the shell (`[[nav]]`): entries at the top and, under
    /// an entry, its children (two levels). Each layout draws the tree in its own way; opening an
    /// entry opens the app at its `place` (`msk.at` in the UI).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nav: Vec<NavDecl>,
    /// The language a language plugin brings (`kind = "language"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<LanguageDecl>,
}

/// `[language]` of a language plugin: the code and the name of the language in that language.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LanguageDecl {
    pub code: String,
    pub name: String,
}

/// A name of an image file of `media/` (no folders): letters, digits, `-`, `_`, `.` and an image extension.
pub fn is_media_name(n: &str) -> bool {
    let lower = n.to_ascii_lowercase();
    n.len() <= 80
        && !n.starts_with('.')
        && n.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        && ["png", "jpg", "jpeg", "webp", "svg"].iter().any(|e| lower.ends_with(&format!(".{e}")))
}

/// An entry of the navigation of an app (`[[nav]]`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct NavDecl {
    /// identifier, unique in the plugin
    pub id: String,
    pub label: String,
    /// name of an icon of the shell (Lucide)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// the place inside the app it opens (`msk.at`); absent: the id. An entry with children and no
    /// place is only a group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// the entry it is under (an entry at the top)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// shown only to whoever has this permission of the plugin (standard or `user_permissions`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission: Option<String>,
}

impl NavDecl {
    /// The place it opens, if any: its own, or the id for an entry without children.
    pub fn target(&self, has_children: bool) -> Option<String> {
        self.place.clone().or_else(|| (!has_children).then(|| self.id.clone()))
    }
}

/// `[search]` of a manifest.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SearchDecl {
    /// name of the command; it returns `{ "results": [{ "id": "<resource id>", "snippet": "..." }] }`
    pub command: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PluginKind {
    App,
    Service,
    Extension,
    /// how the shell arranges its slots (`layout/layout.toml`), with a style and images
    Layout,
    /// a language of the interface (`lang/host.json`, `lang/plugins/*.toml`): texts only, never code
    Language,
}

impl PluginKind {
    pub fn as_str(self) -> &'static str {
        match self {
            PluginKind::App => "app",
            PluginKind::Service => "service",
            PluginKind::Extension => "extension",
            PluginKind::Layout => "layout",
            PluginKind::Language => "language",
        }
    }
}

/// A kind of folder a plugin knows (`[[folder_profiles]]`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FolderProfileDecl {
    /// stable name of the kind (`tiles3d`), given back to the plugin in the place it is opened at
    pub id: String,
    /// what the person reads («3D Tiles dataset»), in English
    pub label: String,
    /// file names at the root of the folder, in any case: one of them is enough
    pub markers: Vec<String>,
}

/// Most `[[folder_profiles]]` of one plugin, and most markers of one.
pub const MAX_FOLDER_PROFILES: usize = 16;
pub const MAX_PROFILE_MARKERS: usize = 8;

/// `[extends]`: the plugin an extension extends, from a minimum version.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Extends {
    pub plugin: String,
    #[serde(default = "zero_version")]
    pub min_version: String,
}

fn zero_version() -> String {
    "0.0.0".into()
}

/// What an extension adds to the resources of the plugin it extends. The kernel keeps the values
/// of the fields (one set per item and extension) and checks them with the permissions of the item.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct ExtensionDecl {
    #[serde(default)]
    pub fields: Vec<ExtFieldDecl>,
    #[serde(default)]
    pub actions: Vec<ExtActionDecl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tabs: Vec<ExtTabDecl>,
}

impl ExtensionDecl {
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty() && self.actions.is_empty() && self.tabs.is_empty()
    }

    /// The fields of the extension on a resource of the extended plugin.
    pub fn fields_of(&self, resource: &str) -> Vec<FieldDecl> {
        self.fields.iter().filter(|f| f.resource == resource).map(ExtFieldDecl::field).collect()
    }
}

/// A field an extension adds to a resource (`[[extension.fields]]`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ExtFieldDecl {
    /// resource of the extended plugin
    pub resource: String,
    pub key: String,
    #[serde(default)]
    pub label: String,
    pub kind: FieldKind,
    #[serde(default)]
    pub multiline: bool,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub option_labels: BTreeMap<String, String>,
    /// kept by the kernel but not shown by `mountCrud` (e.g. data that only a tab of the extension uses)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

impl ExtFieldDecl {
    pub fn field(&self) -> FieldDecl {
        FieldDecl {
            key: self.key.clone(),
            label: self.label.clone(),
            kind: self.kind,
            required: false,
            multiline: self.multiline,
            options: self.options.clone(),
            hidden: self.hidden,
            option_labels: self.option_labels.clone(),
            // values of an extension live in the kernel, not in the search text of the base plugin
            search: Some(false),
            references: None,
            filter: false,
            group: None,
        }
    }
}

/// An action an extension adds to the items of a resource (`[[extension.actions]]`): it sets some
/// of its fields (`set`, where `$user` is the name of the person and `$today` the date) or runs a
/// command of its logic (`command`), which answers `{ "set": { ... } }`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ExtActionDecl {
    pub resource: String,
    pub key: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub set: BTreeMap<String, serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
}

/// A tab an extension adds to the detail of the items of a resource (`[[extension.tabs]]`): a page of
/// the UI of the extension, shown by the host in a sandboxed frame inside the detail of the item.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ExtTabDecl {
    pub resource: String,
    pub key: String,
    pub label: String,
    /// name of a Lucide icon, like the `icon` of the plugin
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// page of the UI of the extension (relative to its `[ui]` folder); default: the entry
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
}

/// A key of an outside service the plugin uses (`[[service_keys]]`). Several plugins may declare
/// the same service (`id`): they share its keys.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ServiceKeyDecl {
    /// identifier of the service (`openai`, `sms-gateway`...): lower case, digits and `-`
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub description: String,
    /// the value is an address (a self-hosted model, for example), shown whole instead of masked
    #[serde(default)]
    pub address: bool,
    /// where a key may be set: the platform, the tenants, the people (default: everywhere)
    #[serde(default = "all_key_scopes")]
    pub scopes: Vec<KeyScope>,
}

/// Where a key of an outside service may be set.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum KeyScope {
    Platform,
    Tenant,
    Personal,
}

fn all_key_scopes() -> Vec<KeyScope> {
    vec![KeyScope::Platform, KeyScope::Tenant, KeyScope::Personal]
}

/// `openai`, `sms-gateway`: lower case, digits and `-`, at most 40 characters.
pub fn is_service_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 40
        && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !s.starts_with('-')
        && !s.ends_with('-')
}

/// A setting of the plugin (`[[config]]`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ConfigDecl {
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub description: String,
    pub kind: ConfigKind,
    /// value when the Administrator has not chosen one (not for `secret`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<serde_json::Value>,
    /// values of a `choice`
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    /// The page of a public link may read this setting (`msk.publicConfig()`). Never for a `secret`
    /// (refused when the manifest is read). Default: false. Needs `[requires] mosaikit >= 1.0`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub public: bool,
    /// Whose setting it is: `platform` (default, the Administrator in Plugins > Configuration) or `tenant` (the Tenant
    /// Manager, in the settings of the tenant; each tenant has its own value). Needs `[requires] mosaikit >= 1.2`.
    #[serde(default, skip_serializing_if = "ConfigScope::is_platform")]
    pub scope: ConfigScope,
    /// With `scope = "tenant"`: the key of a `[[user_permissions]]` whose holders may change the setting besides the
    /// Tenant Managers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit: Option<String>,
}

/// Whose setting a `[[config]]` is.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ConfigScope {
    #[default]
    Platform,
    Tenant,
}

impl ConfigScope {
    fn is_platform(&self) -> bool {
        *self == ConfigScope::Platform
    }
}

/// A kind of thing an app lists for other apps (`[[resource_provider]]`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ResourceProviderDecl {
    /// the kind inside the plugin (`layer`): with the id of the plugin it makes the `provider` of a reference
    pub kind: String,
    /// what the picker shows (`Layers`)
    pub label: String,
    /// icon of the picker (a name of the icon set)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// A command of the logic that the page of a public link may call (`[[public_commands]]`). Sensitive:
/// anyone who holds the link can run it, read only, on the resource of the link. The Administrator
/// sees it when the plugin is installed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PublicCommandDecl {
    /// name of the command of the logic
    pub name: String,
    /// what it does for a visitor, shown to the Administrator at install
    #[serde(default)]
    pub description: String,
    /// largest size of the arguments, in bytes (default and ceiling: [`MAX_PUBLIC_ARG_BYTES`])
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_arg_bytes: Option<usize>,
    /// The command may WRITE, but only by inserting rows into the tables declared with `insert_for = "visitor"` (an
    /// answer to a form, a vote): never update, delete or any other table. Sensitive: shown in red to the Administrator;
    /// the calls of a visitor to a command that writes are limited more tightly. Needs `[requires] mosaikit = ">=1.0"`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub write: bool,
}

/// The name a distribution gives an official app (`[[plugin_labels]]` of its `distribution.toml`): one for every
/// language, and the ones it writes for a language of its own.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DisplayOverride {
    /// empty: the plugin keeps its own name
    pub label: String,
    /// page that replaces the share dialog for the resources of the plugin (see `UiDecl::share_page`)
    pub share_page: Option<String>,
    /// page shown as a section of the Tenant Manager's settings (see `UiDecl::settings_page`)
    pub settings_page: Option<String>,
    /// the app has no entry in the sidebar (it stays on in the tenant and reachable by other means, such as a button)
    pub hidden: bool,
    /// language code (`it`) to label
    pub i18n: BTreeMap<String, String>,
}

/// A contribution to a point (`[[contributes]]`): `point` names what it plugs into (reverse-DNS style,
/// for example `com.example.provider`), `id` names it inside the plugin, `data` is a small JSON object
/// the point defines (its shape is the business of the point, never executed).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ContributionDecl {
    pub point: String,
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub data: Option<serde_json::Value>,
}

/// A page of the plugin that another plugin may embed (`[[embeds]]`): a viewer of one of its resources. The page runs in a
/// frame of the page of the other plugin, on the origin of this plugin, with a **ticket** limited to the resource and to
/// the `commands` listed here (each must be one of `permissions.run_commands`): it reads the resource with the rights of
/// the person who looks, never with more. What the two pages tell each other over `postMessage` is the `contract`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EmbedDecl {
    pub name: String,
    /// the page of the UI (`.html`, relative to `ui/`)
    pub entry: String,
    /// the contract of the messages, for the plugins that agree on it (for example `geo-embed/1`)
    #[serde(default)]
    pub contract: String,
    /// the kind of resource the page shows; none: any resource of the plugin
    #[serde(default)]
    pub resource_kind: Option<String>,
    /// commands the page may call with its ticket
    #[serde(default)]
    pub commands: Vec<String>,
    /// the frame gets the origin of this plugin instead of an opaque one (`sandbox="allow-scripts allow-same-origin"`), for a
    /// page that frames an app whose `frame-ancestors` lists the origin of the plugin. Sensitive; never in a public link view
    #[serde(default)]
    pub same_origin: bool,
}

/// Most embeds of a plugin.
pub const MAX_EMBEDS: usize = 8;

/// What a table of the plugin lets a **reader** do (`[[tables]]`). By default only a person with the write
/// permission on the resource of a row may insert, change or delete it. `insert_for = "reader"` also lets a
/// person who can only read the resource write rows that are theirs: the insert needs `owner_column` to be the
/// caller, and the change or the delete only reaches rows whose `owner_column` is the caller. For presence,
/// comments, favourites and the like. A person never touches the row of another, and still needs to see the
/// resource. `insert_for = "visitor"` is the same and, besides, lets a visitor of a public link (no user) INSERT rows
/// for the item of the link through a public command declared with `write = true`: the rows of the visitor are never
/// changed or deleted by a visitor.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TableDecl {
    /// the table, without the schema
    pub name: String,
    /// `"reader"` or `"visitor"` (a reader, and a visitor of a public link that runs a public command with `write`);
    /// empty: only a writer of the resource writes (the default), which `write_actions` can widen
    #[serde(default)]
    pub insert_for: String,
    /// actions of a share (`[[resources]] actions`) whose holders may write the rows of the table although they only
    /// read the resource: a row is written by a writer of the resource, or by a person who holds one of these
    /// actions on it (`core.can_action`). The names are checked like the ones of `[[resources]] actions`
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub write_actions: Vec<String>,
    /// the `uuid not null` column that holds the person who wrote the row (default `user_id`)
    #[serde(default = "default_owner_column")]
    pub owner_column: String,
}

fn default_owner_column() -> String {
    "user_id".into()
}

fn is_ident(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 63
        && s.chars().next().is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Most contributions of a plugin, most points a plugin may list, and the size of `data`.
pub const MAX_CONTRIBUTES: usize = 16;
pub const MAX_CONTRIBUTION_DATA: usize = 4 * 1024;

fn is_point(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-' | '_'))
}

/// Ceiling and default of the arguments of a public command.
pub const MAX_PUBLIC_ARG_BYTES: usize = 16 * 1024;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ConfigKind {
    Text,
    Number,
    Bool,
    Choice,
    /// encrypted, never shown again after saving
    Secret,
}

impl ConfigDecl {
    /// The value checked against the kind (`None`: not valid).
    pub fn check(&self, v: &serde_json::Value) -> Option<serde_json::Value> {
        use serde_json::Value;
        match (self.kind, v) {
            (_, Value::Null) => Some(Value::Null),
            (ConfigKind::Text | ConfigKind::Secret, Value::String(s)) if s.len() <= 4000 => Some(v.clone()),
            (ConfigKind::Number, Value::Number(_)) => Some(v.clone()),
            (ConfigKind::Number, Value::String(s)) => {
                s.trim().parse::<f64>().ok().filter(|x| x.is_finite()).map(|x| serde_json::json!(x))
            }
            (ConfigKind::Bool, Value::Bool(_)) => Some(v.clone()),
            (ConfigKind::Choice, Value::String(s)) if self.options.contains(s) => Some(v.clone()),
            _ => None,
        }
    }
}

/// A permission of the people in the plugin (`[[user_permissions]]`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UserPermission {
    /// identifier (`export`, `approve`...): lower case, digits and `_`
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub description: String,
    /// given by the profiles that do not say otherwise (the "Standard" profile, for example)
    #[serde(default = "yes")]
    pub default: bool,
}

fn yes() -> bool {
    true
}

fn is_yes(b: &bool) -> bool {
    *b
}

/// The permissions the kernel gives to every plugin and enforces itself.
pub const STANDARD_PERMISSIONS: &[&str] = &["use", "create", "delete", "share"];

/// Texts of the manifest in another language. Every key is optional: what is missing stays in
/// English.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct Translation {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub details: Option<String>,
    /// `contribution.label`
    #[serde(default)]
    pub label: Option<String>,
    /// by name of the resource
    #[serde(default)]
    pub resources: BTreeMap<String, ResourceTranslation>,
    /// by name of the KPI view
    #[serde(default)]
    pub kpi: BTreeMap<String, KpiTranslation>,
    /// by key of the user permission
    #[serde(default)]
    pub permissions: BTreeMap<String, PermissionTranslation>,
    /// labels of the fields and actions of an extension, by key
    #[serde(default)]
    pub extension: ExtensionTranslation,
    /// by key of the setting
    #[serde(default)]
    pub config: BTreeMap<String, PermissionTranslation>,
    /// by id of the service of `[[service_keys]]`
    #[serde(default)]
    pub service_keys: BTreeMap<String, PermissionTranslation>,
    /// labels of the entries of the navigation, by id
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub nav: BTreeMap<String, String>,
    /// labels of the `[[folder_profiles]]`, by id
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub folder_profiles: BTreeMap<String, String>,
    /// labels of the fields of the metadata sheet (`[[metadata]]`), by key
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub metadata: BTreeMap<String, String>,
    /// labels of the values of the choice fields of the metadata sheet: key of the field -> value -> label
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub metadata_options: BTreeMap<String, BTreeMap<String, String>>,
    /// names of the `group` of the filters of the Home (of the fields of the resources and of the metadata sheet),
    /// by the name written in the manifest
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub filter_groups: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct ExtensionTranslation {
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    #[serde(default)]
    pub actions: BTreeMap<String, String>,
    #[serde(default)]
    pub tabs: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct PermissionTranslation {
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct ResourceTranslation {
    #[serde(default)]
    pub label: Option<String>,
    /// labels of the fields, by key
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    /// labels of the values of the choice fields: key of the field -> value -> label
    #[serde(default)]
    pub options: BTreeMap<String, BTreeMap<String, String>>,
    /// labels of the links, by key
    #[serde(default)]
    pub links: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct KpiTranslation {
    #[serde(default)]
    pub label: Option<String>,
    /// labels of the columns of the view
    #[serde(default)]
    pub columns: BTreeMap<String, String>,
}

/// Requirements of the plugin towards the installation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct Requires {
    /// Versions of Mosaikit the plugin works with, as a range (`">=1.2, <2"`); absent: any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mosaikit: Option<String>,
    /// Version of the plugin API the plugin was built for (an integer); absent: the current one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api: Option<u32>,
    /// "postgres" if the plugin uses PostgreSQL functions (e.g. PostGIS); empty = any
    #[serde(default)]
    pub database: Option<String>,
    /// PostgreSQL extensions that must be installed in the database (e.g. postgis)
    #[serde(default)]
    pub extensions: Vec<String>,
}

/// Why a plugin does not fit this installation (shown to the Administrator, translated by the interface).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Incompatible {
    /// the version of Mosaikit is outside the range the plugin declares
    Mosaikit { range: String, kernel: String },
    /// the plugin was built for another version of the plugin API
    Api { wanted: u32, supported: u32 },
}

impl std::fmt::Display for Incompatible {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Incompatible::Mosaikit { range, kernel } => {
                write!(f, "the plugin works with Mosaikit {range} (this is {kernel})")
            }
            Incompatible::Api { wanted, supported } => {
                write!(f, "the plugin uses plugin API {wanted} (this Mosaikit supports {supported})")
            }
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Contribution {
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub label: String,
}

/// `[publication]`: the plugin takes part in the review of publications on the Home. The kernel sends the
/// message `{ kind: "hook", hook: "can_publish" | "describe_publication", resource, id }` to its logic
/// (the same channel as the data hooks) and expects `{ ok, issues: [text] }` and `{ becomes_public: [text] }`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct PublicationDecl {
    /// the logic answers `can_publish` (rules of its own metadata profile)
    #[serde(default)]
    pub can_publish: bool,
    /// the logic answers `describe_publication` (what a reviewer sees will be exposed)
    #[serde(default)]
    pub describe: bool,
    /// the logic answers `public_changed` when an item of the plugin is published, withdrawn or its public sheet changes
    #[serde(default)]
    pub on_change: bool,
}

impl PublicationDecl {
    pub fn is_empty(&self) -> bool {
        !self.can_publish && !self.describe && !self.on_change
    }
}

/// Fields a plugin adds to the metadata sheet (`[[metadata]]`): the kinds of a field are the ones of a resource
/// (text, number, bool, date, choice, tags, bbox); a `required` one has to be filled before the item is published.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MetadataDecl {
    /// the kind of item (a `[[resources]]` name) the fields are for; none: every item of the plugin
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    pub fields: Vec<FieldDecl>,
}

/// How a name is compared to see whether two fields are the same: letters and digits, lower case, `license` as `licence`.
fn same_name(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase().replace("license", "licence")
}

/// The names the base profile of the metadata sheet is known by (as `same_name` gives them) and the key of the field: a
/// plugin that wants one of these uses the base field. Names of the same thing in other words (`contact`, `responsible
/// party`, `reference date`) are in the guide of the plugins.
const METADATA_BASE_NAMES: &[(&str, &str)] = &[
    ("description", "description"),
    ("abstract", "description"),
    ("keywords", "keywords"),
    ("tags", "keywords"),
    ("licence", "licence"),
    ("contactname", "contact_name"),
    ("contactemail", "contact_email"),
    ("contactwebpage", "contact_url"),
    ("created", "created"),
    ("updated", "updated"),
    ("language", "language"),
    ("area", "bbox"),
    ("boundingbox", "bbox"),
    ("extent", "bbox"),
];

/// Keys of the base profile of the metadata sheet: a plugin cannot reuse them.
pub const METADATA_BASE_KEYS: &[&str] = &[
    "description",
    "keywords",
    "licence",
    "contact_name",
    "contact_email",
    "contact_url",
    "created",
    "updated",
    "language",
    "bbox",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ResourceDecl {
    pub name: String,
    #[serde(default)]
    pub label: String,
    /// Field used as the title of the resource (default: the first text field).
    #[serde(default)]
    pub title_field: Option<String>,
    /// Date field that is the due date of an item: the kernel copies it, and the Home of a person lists
    /// what is due soon (`kind = "date"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_field: Option<String>,
    /// Bool field that says an item is done: a done item is no longer due (`kind = "bool"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_field: Option<String>,
    /// Actions a share of this resource type can carry besides read / write / manage (`download`, `run`...):
    /// lower case names, set per person or group on the share. Manage implies all of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<String>,
    /// A visitor may read items of this type (default: yes, when the plugin says `public_read`). Set `false` for
    /// types that must never be public (credentials, connections): they cannot be published and a visitor never
    /// sees them. Needs `[requires] mosaikit = ">=1.7"`.
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub public_read: bool,
    /// Items of this type may be listed on the Home (default: yes). Set `false` for types that are read through
    /// another item but are not a catalog entry of their own: they never appear on the Home and cannot be published.
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub listable: bool,
    /// Links of the plugin in the details panel of an item (`[[resources.links]]`), under «Edit metadata»: they open
    /// the item in a page of the plugin, for example the sheet of metadata the plugin keeps itself.
    /// Needs `[requires] mosaikit = ">=1.9"`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<ResourceLink>,
    #[serde(default)]
    pub fields: Vec<FieldDecl>,
}

/// `[[resources.links]]`: a link in the details panel of an item of the resource.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ResourceLink {
    /// lower case name, unique in the resource (the key of its translation)
    pub key: String,
    pub label: String,
    /// the place of the page of the plugin (what `msk.open(plugin, place)` takes); `{id}` is replaced by the id of the item
    pub route: String,
    /// a command of the plugin that is called with `{ id }` and answers `true` when the link is to be shown (absent: always)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
    /// the link that opens the item itself (the map, the dashboard…): the details panel of the Home shows it first, as «Open»,
    /// to everybody who can read the item. At most one per resource.
    #[serde(default, skip_serializing_if = "is_false")]
    pub open: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// A place of the page of a plugin: letters, digits and `/ _ - . = & ? % :`, at most 200 characters.
pub fn is_place(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 200
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"/_-.=&?%:".contains(&b))
}

impl ResourceDecl {
    /// The item may be published on the Home.
    pub fn publishable(&self) -> bool {
        self.public_read && self.listable
    }

    pub fn title_key(&self) -> Option<&str> {
        self.title_field
            .as_deref()
            .or_else(|| self.fields.iter().find(|f| f.kind == FieldKind::Text).map(|f| f.key.as_str()))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FieldDecl {
    pub key: String,
    #[serde(default)]
    pub label: String,
    pub kind: FieldKind,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub multiline: bool,
    #[serde(default)]
    pub options: Vec<String>,
    /// Computed field (e.g. by a hook): not shown in forms.
    #[serde(default)]
    pub hidden: bool,
    /// Labels of the values of a choice field (value -> label), shown instead of the value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub option_labels: BTreeMap<String, String>,
    /// Found by the search of the shell. Absent: yes for the visible text fields, no otherwise
    /// (`search = false` keeps a text field out, e.g. codes or private notes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<bool>,
    /// A relation: the text field holds the id of an item of this resource of the same plugin (`kind = "text"`).
    /// The kernel refuses a value that is not the id of an item the person can read; an item that goes to the
    /// trash and comes back keeps the relation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub references: Option<String>,
    /// Offered as a filter of this app on the Home once the app is chosen: the values in use with their count for a
    /// choice, a yes/no field and tags (with a search box); a from-to range for a number and a date; the box of the
    /// map (intersects) for a `bbox`. Not for a text field.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub filter: bool,
    /// The panel of the Home the filter of this field belongs to (filters with the same group sit in one collapsible
    /// panel). Only with `filter`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

impl FieldDecl {
    /// Whether the search of the shell looks into this field.
    pub fn searchable(&self) -> bool {
        self.search.unwrap_or(self.kind == FieldKind::Text && !self.hidden)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FieldKind {
    Text,
    Number,
    Bool,
    Date,
    Choice,
    /// Several words (a list of strings; stored as a JSON list in a `text` column).
    Tags,
    /// A box on the map: `[west, south, east, north]` (stored as a JSON list in a `text` column).
    Bbox,
}

impl FieldKind {
    pub fn sql_type(self) -> &'static str {
        match self {
            FieldKind::Text | FieldKind::Choice | FieldKind::Tags | FieldKind::Bbox => "text",
            FieldKind::Number => "double precision",
            FieldKind::Bool => "boolean",
            FieldKind::Date => "date",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct UiDecl {
    /// Page of the UI, relative to `ui/` (default `index.html`).
    #[serde(default = "default_entry")]
    pub entry: String,
    /// Viewer for the public links, relative to `ui/`.
    #[serde(default)]
    pub public_view: Option<String>,
    /// Page of the plugin (`<place>`) or of another one (`<plugin id>/<place>`) that replaces the share dialog of the
    /// shell for the resources of this plugin: the Share button opens it with `?resource=<id>` after the place. A
    /// distribution may set it for an official app (`[[plugin_labels]] share_page`). The kernel dialog and the grants
    /// API stay: the page uses them (`msk.pickPrincipals`, `PUT /resources/{id}/grants`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share_page: Option<String>,
    /// Page of the plugin (`<place>`) that the shell shows as a section of the Tenant Manager's settings, in a frame
    /// with the same API as the other pages. Shown only to who may edit (Tenant Managers, and the holders of
    /// `settings_edit` where the page is reached). Needs `[requires] mosaikit >= 1.2`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings_page: Option<String>,
    /// Key of a `[[user_permissions]]` that lets its holders use the settings of the tenant of this plugin
    /// (`settings_page` and the `scope = "tenant"` settings) besides the Tenant Managers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings_edit: Option<String>,
}

fn default_entry() -> String {
    "index.html".into()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct Permissions {
    /// Resources on which the plugin receives the WASM hooks.
    #[serde(default)]
    pub hooks: Vec<String>,
    /// File and folder API with content on disk.
    #[serde(default)]
    pub files: bool,
    /// Folder content uploaded from a zip (e.g. static sites).
    #[serde(default)]
    pub content: bool,
    /// Origins reachable by `http.fetch` and by the UI (`connect-src`).
    #[serde(default)]
    pub network: Vec<String>,
    /// Origins the UI may embed in an iframe.
    #[serde(default)]
    pub frame_src: Vec<String>,
    /// The UI may embed any web site in a frame (`frame-src https: http:`) and ask the host to look at
    /// a page (frame allowed? title, picture): `msk.web.probe`. The host fetches it, only from public
    /// addresses.
    #[serde(default)]
    pub web: bool,
    /// Plugins whose commands the logic may call (`plugin.call`), with the current
    /// user: the called plugin applies its own rules.
    #[serde(default)]
    pub calls: Vec<String>,
    /// The logic may send notifications (host operation `notify`) to the person who calls it or to the
    /// people who see one of its items.
    #[serde(default)]
    pub notify: bool,
    /// Plugins whose notifications to the caller this plugin may mark as read (`ctx.notify_done`,
    /// `msk.notifications.markRead` with `plugin`): its own are always allowed. For a plugin whose page
    /// finishes what another one asked ("publication requested" answered in the catalog).
    #[serde(default)]
    pub notify_done: Vec<String>,
    /// The logic may read the Files area with the permissions of the caller (host operations
    /// `files.list`, `files.describe`, `files.read`). Sensitive: the Administrator sees it when the
    /// plugin is installed. Default: false. Not `files`, which is the file API of a plugin that owns
    /// files.
    #[serde(default)]
    pub files_read: bool,
    /// The UI of the plugin may work in the Files area of another plugin (`source` on the files calls) with
    /// the permissions of the caller: list, create folders, upload, unpack a zip, and ask for an address to
    /// show a file or a folder (`files_read` is enough for what only reads). Sensitive: the Administrator
    /// sees it when the plugin is installed. Default: false.
    #[serde(default)]
    pub files_write: bool,
    /// Plugins whose resources the logic may list with the permissions of the caller (host operation
    /// `resources.list`: id, kind, title and little else, for a picker). Sensitive: the Administrator
    /// sees the list when the plugin is installed. Default: none. Needs `[requires] mosaikit = ">=1.0"`.
    #[serde(default)]
    pub resources_read: Vec<String>,
    /// Points whose contributions the logic may list (`contributions.list`) and whose contributors it may
    /// call with `plugin.call`, as if they were in `calls`. Sensitive: the Administrator sees the list.
    /// Default: none. Needs `[requires] mosaikit = ">=1.0"`.
    #[serde(default)]
    pub contributions: Vec<String>,
    /// Plugins whose pages (`[[embeds]]`) this plugin may show in a frame of its own page (`embed.url`): the CSP of its
    /// pages lets in the origins of those plugins. Sensitive. Default: none. Needs `[requires] mosaikit = ">=1.0"`.
    #[serde(default)]
    pub embeds: Vec<String>,
    /// The UI may compile code at run time: its CSP gets `'unsafe-eval'` and `'wasm-unsafe-eval'` in
    /// `script-src` and `worker-src` (e.g. an engine that runs scripts or WebAssembly of its own).
    /// Sensitive: the Administrator sees it when the plugin is installed. Default: false.
    #[serde(default)]
    pub script_eval: bool,
    /// Commands of the logic that a **run ticket** may call (`permissions.run_commands`): a service of a
    /// distribution runs a process in the background and calls them on behalf of the person who started
    /// it. Sensitive: the command runs with the rights of that person (limited to the resources of the
    /// ticket when it has any), so it must read only what its arguments name and return only what the
    /// person may see. The Administrator sees them when the plugin is installed. Needs
    /// `[requires] mosaikit = ">=1.0"`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub run_commands: Vec<String>,
    /// Plugins that a run ticket of this plugin may also call (`permissions.run_targets`): a process of this plugin that
    /// needs a command of another one in the middle of the run, as the person who started it. Only the target's own
    /// `run_commands` can be reached, and the person must use the target. Sensitive: the Administrator sees the list when
    /// the plugin is installed. At most 16 plugin ids, not the plugin itself, only with `run_commands`. Needs
    /// `[requires] mosaikit = ">=1.0"`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub run_targets: Vec<String>,
    /// The plugin may search the people and groups of the tenant it runs in (`ctx.directory().search` in
    /// the logic, `msk.directory.search` in the UI): id, username and name only, active members only, and
    /// only for a caller who is a Tenant Manager or holds the `share` permission of the plugin. Sensitive:
    /// the Administrator sees it when the plugin is installed. Default: false. Needs
    /// `[requires] mosaikit = ">=1.0"`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub directory: bool,
    /// The plugin may use real-time channels (`msk.realtime` in the UI): ephemeral messages and presence between the
    /// people who may see one of its resources, with the access rule of the resource (read to listen, write to send).
    /// Nothing is stored by the kernel. Sensitive: the Administrator sees it when the plugin is installed. Default:
    /// false. Needs `[requires] mosaikit = ">=1.0"`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub realtime: bool,
    /// The frame of the plugin UI may pass the camera, the microphone and the screen to a page it embeds (`permissions.frame_src`):
    /// a plugin that shows a meeting service. The shell adds `camera; microphone; display-capture` to the `allow` of the frame, and
    /// the browser still asks the person. Sensitive: the Administrator sees it when the plugin is installed. Default: false. Needs
    /// `[requires] mosaikit = ">=1.0"`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub media: bool,
}

/// Most commands a plugin may declare in `permissions.run_commands`.
pub const MAX_RUN_COMMANDS: usize = 32;

/// Most `[[schedules]]` a plugin may declare.
pub const MAX_SCHEDULES: usize = 8;
/// Smallest interval between two runs of a schedule, in minutes (the kernel floor: a manifest may raise it).
pub const MIN_SCHEDULE_INTERVAL_MINUTES: u32 = 5;
/// Defaults and ceilings of the numbers of a `[[schedules]]` entry.
pub const DEFAULT_SCHEDULE_INTERVAL_MINUTES: u32 = 15;
pub const DEFAULT_SCHEDULE_RUNTIME_MINUTES: u32 = 15;
pub const MAX_SCHEDULE_RUNTIME_MINUTES: u32 = 60;
pub const DEFAULT_SCHEDULES_PER_TENANT: u32 = 10;
pub const MAX_SCHEDULES_PER_TENANT: u32 = 50;

/// A job a person may schedule (`[[schedules]]`): see docs/architecture.md, "Schedules".
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ScheduleDecl {
    /// identifier, unique in the plugin
    pub name: String,
    /// a command of `permissions.run_commands`
    pub command: String,
    /// address of the service endpoint that is told to run the job: its origin must be in
    /// `permissions.network`
    pub target: String,
    /// `id` of a `[[service_keys]]` entry: sent as a bearer key to the target
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_key: Option<String>,
    /// least minutes between two runs (default 15; the kernel floor is 5 and wins)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_interval_minutes: Option<u32>,
    /// longest run in minutes (default 15, at most 60)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_runtime_minutes: Option<u32>,
    /// schedules of this name a tenant may have (default 10, at most 50)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_per_tenant: Option<u32>,
    /// a schedule must name the resources it is limited to
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub resources_required: bool,
    /// plugins of `permissions.run_targets` that the run of this schedule may also call, with all their `run_commands`
    /// (default: none)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<String>,
}

impl ScheduleDecl {
    /// The interval floor of this schedule: the declared one, never below the kernel floor.
    pub fn min_interval(&self) -> u32 {
        self.min_interval_minutes
            .unwrap_or(DEFAULT_SCHEDULE_INTERVAL_MINUTES)
            .max(MIN_SCHEDULE_INTERVAL_MINUTES)
    }
    pub fn max_runtime(&self) -> u32 {
        self.max_runtime_minutes.unwrap_or(DEFAULT_SCHEDULE_RUNTIME_MINUTES)
    }
    pub fn per_tenant(&self) -> u32 {
        self.max_per_tenant.unwrap_or(DEFAULT_SCHEDULES_PER_TENANT)
    }
}

/// Most assistant tools of a plugin, longest description and prompt, in characters.
pub const MAX_ASSISTANT_TOOLS: usize = 16;
pub const MAX_ASSISTANT_DESCRIPTION: usize = 600;
pub const MAX_ASSISTANT_PROMPT: usize = 2000;

/// A tool of the AI assistant (`[[assistant_tools]]`): see docs/architecture.md, "AI assistant".
/// The texts are for the model, so they are English and are not translated.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AssistantToolDecl {
    /// identifier, unique in the plugin; the tool is offered as `<plugin short name>__<name>`
    pub name: String,
    /// what the tool does and when to use it
    pub description: String,
    /// a command of the plugin logic that the tool calls with the arguments of the model (or `resource` and `action`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// a resource of the plugin that the tool lists, creates or updates (with `action`): the generic CRUD of the kernel, no
    /// code in the plugin
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<AssistantAction>,
    /// JSON Schema (an object) of the arguments. Absent: `{}` for a command, derived from the fields of the resource
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_schema: Option<serde_json::Value>,
    /// the tool changes data: the assistant proposes it and the person confirms; an MCP token reads only
    /// unless the person turned writes on for it. `create` and `update` always write.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub write: bool,
}

impl AssistantToolDecl {
    /// Whether the tool changes data: declared, or by its action.
    pub fn is_write(&self) -> bool {
        self.write || matches!(self.action, Some(AssistantAction::Create | AssistantAction::Update))
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AssistantAction {
    List,
    Create,
    Update,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct AssistantDecl {
    /// what the assistant needs to know about the domain of the plugin
    #[serde(default)]
    pub prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct KpiDecl {
    pub view: String,
    pub label: String,
    /// Labels of the columns of the view (default: the names of the columns).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub columns: BTreeMap<String, String>,
}

impl Manifest {
    pub fn from_toml(s: &str) -> Result<Manifest> {
        let mut m: Manifest = toml::from_str(s).map_err(|e| Error::Manifest(e.to_string()))?;
        // `[contribution]` is optional: the name labels the plugin where older hosts showed the label
        if m.contribution.label.trim().is_empty() {
            m.contribution.label = m.name.clone();
        }
        if m.contribution.icon.trim().is_empty() {
            m.contribution.icon = "🧩".into();
        }
        m.validate()?;
        Ok(m)
    }

    pub fn version(&self) -> Version {
        Version::parse(&self.version).unwrap_or(Version(0, 0, 0))
    }

    /// Name of the PostgreSQL schema of the plugin.
    pub fn schema_name(&self) -> String {
        schema_name(&self.id)
    }

    pub fn resource(&self, name: &str) -> Option<&ResourceDecl> {
        self.resources.iter().find(|r| r.name == name)
    }

    /// The kind declared, or the one that follows from `[extends]` and `[ui]`.
    pub fn effective_kind(&self) -> PluginKind {
        self.kind.unwrap_or(if self.extends.is_some() {
            PluginKind::Extension
        } else if self.ui.is_some() {
            PluginKind::App
        } else {
            PluginKind::Service
        })
    }

    /// The range of Mosaikit versions the plugin accepts: `[requires] mosaikit`, else the deprecated
    /// `min_kernel` as a lower bound, else any.
    pub fn mosaikit_range(&self) -> VersionReq {
        if let Some(r) = self.requires.mosaikit.as_deref().and_then(VersionReq::parse) {
            return r;
        }
        match self.min_kernel.as_deref().and_then(Version::parse) {
            Some(v) => VersionReq::at_least(v),
            None => VersionReq::parse("*").expect("any"),
        }
    }

    /// The plugin API the plugin was built for: `[requires] api`, else the deprecated `abi`, else the
    /// current one.
    pub fn api(&self) -> u32 {
        self.requires.api.or(self.abi).unwrap_or(API_VERSION)
    }

    /// Checks the plugin against a version of Mosaikit and the plugin API of this build.
    pub fn check_compatible(&self, kernel: Version) -> std::result::Result<(), Incompatible> {
        if self.api() != API_VERSION {
            return Err(Incompatible::Api { wanted: self.api(), supported: API_VERSION });
        }
        let range = self.mosaikit_range();
        if !range.matches(kernel) {
            return Err(Incompatible::Mosaikit { range: range.to_string(), kernel: kernel.to_string() });
        }
        Ok(())
    }

    /// Deprecated manifest keys in use (the kernel logs them as warnings in development).
    pub fn deprecations(&self) -> Vec<String> {
        let mut v = Vec::new();
        if self.abi.is_some() {
            v.push("`abi` is deprecated: use `[requires] api`".to_string());
        }
        if self.min_kernel.is_some() {
            v.push("`min_kernel` is deprecated: use `[requires] mosaikit = \">=1.2, <2\"`".to_string());
        }
        v
    }

    pub fn validate(&self) -> Result<()> {
        let bad = |m: String| Err(Error::Manifest(m));
        if !is_plugin_id(&self.id) {
            return bad(format!("invalid id '{}' (e.g. com.company.name)", self.id));
        }
        if self.name.trim().is_empty() {
            return bad("name required".into());
        }
        if Version::parse(&self.version).is_none() {
            return bad(format!("version '{}' is not MAJOR.MINOR.PATCH", self.version));
        }
        if let Some(m) = &self.min_kernel {
            if Version::parse(m).is_none() {
                return bad(format!("min_kernel '{m}' is not MAJOR.MINOR.PATCH"));
            }
        }
        if let Some(r) = &self.requires.mosaikit {
            if VersionReq::parse(r).is_none() {
                return bad(format!("requires.mosaikit '{r}' is not a version range (e.g. \">=1.2, <2\")"));
            }
        }
        // an API this kernel does not know is not a manifest error: the kernel refuses the plugin with its
        // own message (`check_compatible`), so the Administrator sees why in Plugins
        if self.api() == 0 {
            return bad("requires.api must be 1 or more".into());
        }
        if self.contribution.label.trim().is_empty() || self.contribution.icon.trim().is_empty() {
            return bad("contribution.icon and contribution.label required".into());
        }
        if let Err(m) = self.validate_brochure() {
            return bad(m);
        }
        for m in &self.metadata {
            if let Some(r) = &m.resource {
                if !self.resources.iter().any(|x| &x.name == r) {
                    return bad(format!("[[metadata]] names an unknown resource '{r}'"));
                }
            }
            if m.fields.is_empty() || m.fields.len() > 30 {
                return bad("a [[metadata]] has 1 to 30 fields".to_string());
            }
            let mut keys = std::collections::HashSet::new();
            let mut labels = std::collections::HashSet::new();
            for f in &m.fields {
                if !is_identifier(&f.key) || METADATA_BASE_KEYS.contains(&f.key.as_str()) {
                    return bad(format!("metadata field '{}' invalid or part of the base profile", f.key));
                }
                if !keys.insert(f.key.as_str()) {
                    return bad(format!("duplicate metadata field '{}'", f.key));
                }
                if f.kind == FieldKind::Choice && f.options.is_empty() {
                    return bad(format!("the choice metadata field '{}' has no options", f.key));
                }
                // a field that says what a field of the base profile says is the same field: use that one (a second
                // one would be a second filter of the same name on the Home, acting on other values)
                let name = same_name(if f.label.is_empty() { &f.key } else { &f.label });
                if let Some(base) = METADATA_BASE_NAMES.iter().find(|(n, _)| *n == name) {
                    return bad(format!(
                        "the metadata field '{}' repeats the base field '{}': use the base field",
                        f.key, base.1
                    ));
                }
                if !labels.insert(name) {
                    return bad(format!("two metadata fields are named alike ('{}')", f.key));
                }
                if f.references.is_some() {
                    return bad(format!("the metadata field '{}' cannot have `references`", f.key));
                }
                if f.filter && f.kind == FieldKind::Text {
                    return bad(format!(
                        "the metadata field '{}' with `filter` cannot be a text field (a choice, yes/no, number, date, tags or bbox field can)",
                        f.key
                    ));
                }
                if f.group.as_ref().is_some_and(|g| g.trim().is_empty() || g.len() > 60) {
                    return bad(format!(
                        "the `group` of the metadata field '{}' must be a name of 1 to 60 characters",
                        f.key
                    ));
                }
                if f.group.is_some() && !f.filter {
                    return bad(format!("the metadata field '{}' has a `group` but no `filter`", f.key));
                }
            }
        }
        let mut names = std::collections::HashSet::new();
        for r in &self.resources {
            if !is_identifier(&r.name) || r.name.starts_with("kpi_") {
                return bad(format!("invalid resource name '{}'", r.name));
            }
            if !names.insert(r.name.as_str()) {
                return bad(format!("duplicate resource '{}'", r.name));
            }
            // a resource without fields only names a kind the kernel keeps itself (the files of the Files app) so that
            // its shares can carry actions
            if r.fields.is_empty() && r.actions.is_empty() {
                return bad(format!("the resource '{}' has no fields", r.name));
            }
            let mut keys = std::collections::HashSet::new();
            for f in &r.fields {
                if !is_identifier(&f.key) || RESERVED_FIELDS.contains(&f.key.as_str()) {
                    return bad(format!("field '{}.{}' invalid or reserved", r.name, f.key));
                }
                if !keys.insert(f.key.as_str()) {
                    return bad(format!("duplicate field '{}.{}'", r.name, f.key));
                }
                if f.kind == FieldKind::Choice && f.options.is_empty() {
                    return bad(format!("the choice field '{}.{}' has no options", r.name, f.key));
                }
            }
            let mut seen_actions = std::collections::BTreeSet::new();
            for a in &r.actions {
                let well_formed = a.chars().next().is_some_and(|c| c.is_ascii_lowercase())
                    && a.len() <= 32
                    && a.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                    && !["see", "read", "write", "manage"].contains(&a.as_str());
                if !well_formed {
                    return bad(format!(
                        "action '{a}' of '{}': lower case letters, digits and _ (not see/read/write/manage)",
                        r.name
                    ));
                }
                if !seen_actions.insert(a.as_str()) {
                    return bad(format!("duplicate action '{a}' in '{}'", r.name));
                }
            }
            if let Some(t) = &r.title_field {
                if !r.fields.iter().any(|f| &f.key == t) {
                    return bad(format!("title_field '{t}' does not exist in '{}'", r.name));
                }
            }
            for (what, key, kind) in
                [("due_field", &r.due_field, FieldKind::Date), ("done_field", &r.done_field, FieldKind::Bool)]
            {
                if let Some(key) = key {
                    if !r.fields.iter().any(|f| &f.key == key && f.kind == kind) {
                        return bad(format!(
                            "{what} '{key}' must be a {} field of '{}'",
                            if kind == FieldKind::Date { "date" } else { "bool" },
                            r.name
                        ));
                    }
                }
            }
        }
        for r in &self.resources {
            for f in &r.fields {
                if f.filter && f.kind == FieldKind::Text {
                    return bad(format!(
                        "the field '{}.{}' with `filter` cannot be a text field (a choice, yes/no, number, date, tags or bbox field can)",
                        r.name, f.key
                    ));
                }
                if f.group.as_ref().is_some_and(|g| g.trim().is_empty() || g.len() > 60) {
                    return bad(format!(
                        "the `group` of '{}.{}' must be a name of 1 to 60 characters",
                        r.name, f.key
                    ));
                }
                if f.group.is_some() && !f.filter {
                    return bad(format!("the field '{}.{}' has a `group` but no `filter`", r.name, f.key));
                }
                if let Some(to) = &f.references {
                    if f.kind != FieldKind::Text {
                        return bad(format!(
                            "the field '{}.{}' with `references` must be a text field",
                            r.name, f.key
                        ));
                    }
                    if !self.resource(to).is_some_and(|t| !t.fields.is_empty()) {
                        return bad(format!(
                            "the field '{}.{}' references '{to}', which is not a resource of this plugin with fields",
                            r.name, f.key
                        ));
                    }
                }
            }
        }
        for h in &self.permissions.hooks {
            if self.resource(h).is_none() {
                return bad(format!("hook on a resource that does not exist '{h}'"));
            }
        }
        for o in self.permissions.network.iter().chain(&self.permissions.frame_src) {
            if !is_origin(o) {
                return bad(format!("invalid origin '{o}' (e.g. https://example.com)"));
            }
        }
        for c in &self.permissions.calls {
            if !is_plugin_id(c) || c == &self.id {
                return bad(format!("permissions.calls: invalid id '{c}'"));
            }
        }
        if self.permissions.notify_done.len() > 8 {
            return bad("permissions.notify_done: at most 8 plugins".into());
        }
        for c in &self.permissions.notify_done {
            if !is_plugin_id(c) || c == &self.id {
                return bad(format!("permissions.notify_done: invalid id '{c}'"));
            }
        }
        if self.permissions.resources_read.len() > 16 {
            return bad("permissions.resources_read: at most 16 plugins".into());
        }
        for c in &self.permissions.resources_read {
            if !is_plugin_id(c) || c == &self.id {
                return bad(format!("permissions.resources_read: invalid id '{c}'"));
            }
        }
        if self.permissions.run_commands.len() > MAX_RUN_COMMANDS {
            return bad(format!("permissions.run_commands: at most {MAX_RUN_COMMANDS} commands"));
        }
        let mut seen = std::collections::HashSet::new();
        for c in &self.permissions.run_commands {
            if !is_identifier(c) || !seen.insert(c.as_str()) {
                return bad(format!("permissions.run_commands: '{c}' invalid or duplicate"));
            }
        }
        self.validate_schedules().map_err(Error::Manifest)?;
        self.validate_assistant().map_err(Error::Manifest)?;
        if let Some(db) = &self.requires.database {
            if db != "postgres" {
                return bad(format!("requires.database '{db}' invalid (only \"postgres\")"));
            }
        }
        for e in &self.requires.extensions {
            if !is_identifier(e) {
                return bad(format!("requires.extensions: invalid name '{e}'"));
            }
            if self.requires.database.is_none() {
                return bad("requires.extensions needs requires.database = \"postgres\"".into());
            }
        }
        if let Some(ui) = &self.ui {
            if !is_safe_path(&ui.entry) || ui.public_view.as_deref().is_some_and(|p| !is_safe_path(p)) {
                return bad("invalid ui paths".into());
            }
        }
        for k in &self.kpi {
            if !k.view.starts_with("kpi_") || !is_identifier(&k.view) {
                return bad(format!("KPI view '{}' must be called kpi_*", k.view));
            }
        }
        for r in &self.resources {
            for f in &r.fields {
                if f.option_labels.keys().any(|v| !f.options.contains(v)) {
                    return bad(format!(
                        "option_labels of '{}.{}' name a value that is not an option",
                        r.name, f.key
                    ));
                }
            }
        }
        let mut perms = std::collections::HashSet::new();
        for p in &self.user_permissions {
            if !is_identifier(&p.key) || STANDARD_PERMISSIONS.contains(&p.key.as_str()) {
                return bad(format!("user permission '{}' invalid or standard", p.key));
            }
            if !perms.insert(p.key.as_str()) {
                return bad(format!("duplicate user permission '{}'", p.key));
            }
            if p.label.trim().is_empty() {
                return bad(format!("the user permission '{}' has no label", p.key));
            }
        }
        if let Some(sd) = &self.search {
            if !is_identifier(&sd.command) {
                return bad(format!("search.command: invalid name '{}'", sd.command));
            }
        }
        self.validate_kind().map_err(Error::Manifest)?;
        self.validate_nav().map_err(Error::Manifest)?;
        self.validate_config().map_err(Error::Manifest)?;
        self.validate_public_commands().map_err(Error::Manifest)?;
        self.validate_resource_providers().map_err(Error::Manifest)?;
        self.validate_contributions().map_err(Error::Manifest)?;
        self.validate_tables().map_err(Error::Manifest)?;
        self.validate_embeds().map_err(Error::Manifest)?;
        self.validate_resource_links().map_err(Error::Manifest)?;
        self.validate_service_keys().map_err(Error::Manifest)?;
        self.validate_folder_profiles()?;
        for (lang, tr) in &self.i18n {
            self.validate_translation(lang, tr).map_err(|m| Error::Manifest(format!("i18n.{lang}: {m}")))?;
        }
        Ok(())
    }

    /// `[[nav]]`: only an app has pages; ids unique, two levels, places and permissions that exist.
    /// The label of a folder profile in every language the manifest translates it into (`[i18n.<lang>.folder_profiles]`).
    pub fn folder_profile_labels(&self, id: &str) -> BTreeMap<String, String> {
        self.i18n
            .iter()
            .filter_map(|(lang, tr)| tr.folder_profiles.get(id).map(|l| (lang.clone(), l.clone())))
            .collect()
    }

    fn validate_folder_profiles(&self) -> Result<()> {
        let bad = |m: String| Err(Error::Manifest(format!("folder_profiles: {m}")));
        if self.folder_profiles.len() > MAX_FOLDER_PROFILES {
            return bad(format!("at most {MAX_FOLDER_PROFILES}"));
        }
        let mut seen = std::collections::HashSet::new();
        for p in &self.folder_profiles {
            if !is_identifier(&p.id) || !seen.insert(p.id.as_str()) {
                return bad(format!("invalid or repeated id '{}'", p.id));
            }
            if p.label.trim().is_empty() || p.label.chars().count() > 80 {
                return bad(format!("'{}': a label of 1 to 80 characters is required", p.id));
            }
            if p.markers.is_empty() || p.markers.len() > MAX_PROFILE_MARKERS {
                return bad(format!("'{}': 1 to {MAX_PROFILE_MARKERS} markers are required", p.id));
            }
            for m in &p.markers {
                let ok = !m.is_empty()
                    && m.len() <= 255
                    && m.trim() == m
                    && m != "."
                    && m != ".."
                    && !m.chars().any(|c| c == '/' || c == '\\' || c.is_control());
                if !ok {
                    return bad(format!("'{}': '{m}' is not a file name", p.id));
                }
            }
        }
        Ok(())
    }

    fn validate_brochure(&self) -> std::result::Result<(), String> {
        let long = |v: &Option<String>, max: usize| v.as_ref().is_some_and(|s| s.chars().count() > max);
        if long(&self.author, 120) || long(&self.license, 80) || long(&self.details, 4000) {
            return Err("author (120), license (80) or details (4000 characters) too long".into());
        }
        if let Some(h) = &self.homepage {
            if !(h.starts_with("https://") || h.starts_with("http://"))
                || h.len() > 300
                || h.chars().any(char::is_whitespace)
            {
                return Err("homepage must be an http:// or https:// address".into());
            }
        }
        if let Some(n) = &self.icon_image {
            if !is_media_name(n) {
                return Err(format!("icon_image '{n}': a file name of letters, digits, - _ . with the extension png, jpg, jpeg, webp or svg"));
            }
        }
        if self.screenshots.len() > 8 {
            return Err("at most 8 screenshots".into());
        }
        for n in &self.screenshots {
            if !is_media_name(n) {
                return Err(format!("screenshot '{n}': a file name of letters, digits, - _ . with the extension png, jpg, jpeg, webp or svg"));
            }
        }
        Ok(())
    }

    fn validate_nav(&self) -> std::result::Result<(), String> {
        if self.nav.is_empty() {
            return Ok(());
        }
        if self.effective_kind() != PluginKind::App {
            return Err("[[nav]] is only for kind = \"app\"".into());
        }
        if self.nav.len() > 40 {
            return Err("at most 40 [[nav]] entries".into());
        }
        let mut ids = std::collections::HashSet::new();
        for n in &self.nav {
            if !is_identifier(&n.id) {
                return Err(format!("nav: invalid id '{}'", n.id));
            }
            if !ids.insert(n.id.as_str()) {
                return Err(format!("nav: duplicate id '{}'", n.id));
            }
            if n.label.trim().is_empty() || n.label.chars().count() > 60 {
                return Err(format!("nav '{}': a label of 1 to 60 characters", n.id));
            }
            if let Some(icon) = &n.icon {
                if icon.is_empty()
                    || icon.len() > 48
                    || !icon.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                {
                    return Err(format!("nav '{}': icon '{icon}' is not the name of an icon", n.id));
                }
            }
            if let Some(p) = &n.place {
                if p.is_empty()
                    || p.len() > 64
                    || !p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                {
                    return Err(format!("nav '{}': place '{p}' (letters, digits, - and _)", n.id));
                }
            }
            if let Some(perm) = &n.permission {
                if !STANDARD_PERMISSIONS.contains(&perm.as_str())
                    && !self.user_permissions.iter().any(|u| &u.key == perm)
                {
                    return Err(format!("nav '{}': permission '{perm}' is not declared", n.id));
                }
            }
        }
        for n in &self.nav {
            if let Some(parent) = &n.parent {
                match self.nav.iter().find(|p| &p.id == parent) {
                    None => return Err(format!("nav '{}': parent '{parent}' does not exist", n.id)),
                    Some(p) if p.parent.is_some() => {
                        return Err(format!("nav '{}': two levels at most ('{parent}' has a parent)", n.id));
                    }
                    Some(_) => {}
                }
            }
        }
        Ok(())
    }

    fn validate_kind(&self) -> std::result::Result<(), String> {
        if let Some(icon) = &self.icon {
            let ok = !icon.is_empty()
                && icon.len() <= 48
                && icon.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
            if !ok {
                return Err(format!("icon '{icon}': the name of an icon (lower case, digits and -)"));
            }
        }
        if self.effective_kind() == PluginKind::Layout
            && (!self.resources.is_empty()
                || self.ui.is_some()
                || !self.kpi.is_empty()
                || self.search.is_some())
        {
            return Err("a layout has no resources, [ui], KPIs or [search]: only layout/ files".into());
        }
        let language = self.effective_kind() == PluginKind::Language;
        match (&self.language, language) {
            (Some(_), false) => return Err("[language] is only for kind = \"language\"".into()),
            (None, true) => return Err("a language plugin needs [language] (code, name)".into()),
            (Some(l), true) => {
                crate::language::check_code(&l.code)?;
                if l.name.trim().is_empty() || l.name.chars().count() > 60 {
                    return Err("language.name: the name of the language, at most 60 characters".into());
                }
                if !self.resources.is_empty()
                    || self.ui.is_some()
                    || !self.kpi.is_empty()
                    || self.search.is_some()
                    || !self.nav.is_empty()
                    || !self.extension.is_empty()
                {
                    return Err("a language has no resources, [ui], KPIs, [search], [[nav]] or [extension]: only lang/ files".into());
                }
            }
            (None, false) => {}
        }
        let extension = self.effective_kind() == PluginKind::Extension;
        match (&self.extends, extension) {
            (Some(_), false) => return Err("[extends] is only for kind = \"extension\"".into()),
            (None, true) => return Err("an extension needs [extends] with the plugin it extends".into()),
            (Some(e), true) => {
                if !is_plugin_id(&e.plugin) || e.plugin == self.id {
                    return Err(format!("extends.plugin: invalid id '{}'", e.plugin));
                }
                if Version::parse(&e.min_version).is_none() {
                    return Err(format!("extends.min_version '{}' is not MAJOR.MINOR.PATCH", e.min_version));
                }
            }
            (None, false) => {}
        }
        if !extension && !self.extension.is_empty() {
            return Err("[extension] is only for kind = \"extension\"".into());
        }
        let mut keys = std::collections::HashSet::new();
        for f in &self.extension.fields {
            if !is_identifier(&f.resource)
                || !is_identifier(&f.key)
                || RESERVED_FIELDS.contains(&f.key.as_str())
            {
                return Err(format!("extension field '{}.{}' invalid or reserved", f.resource, f.key));
            }
            if !keys.insert(f.key.as_str()) {
                return Err(format!("duplicate extension field '{}'", f.key));
            }
            if f.kind == FieldKind::Choice && f.options.is_empty() {
                return Err(format!("the choice field '{}' has no options", f.key));
            }
            if f.option_labels.keys().any(|v| !f.options.contains(v)) {
                return Err(format!("option_labels of '{}' name a value that is not an option", f.key));
            }
        }
        let mut actions = std::collections::HashSet::new();
        for a in &self.extension.actions {
            if !is_identifier(&a.resource) || !is_identifier(&a.key) {
                return Err(format!("extension action '{}.{}' invalid", a.resource, a.key));
            }
            if !actions.insert(a.key.as_str()) {
                return Err(format!("duplicate extension action '{}'", a.key));
            }
            if a.label.trim().is_empty() {
                return Err(format!("the extension action '{}' has no label", a.key));
            }
            match (&a.command, a.set.is_empty()) {
                (Some(_), false) | (None, true) => {
                    return Err(format!("the extension action '{}' needs either set or command", a.key))
                }
                (Some(c), true) => {
                    let ok = !c.is_empty()
                        && c.len() <= 64
                        && c.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b));
                    if !ok {
                        return Err(format!("the extension action '{}': invalid command '{c}'", a.key));
                    }
                }
                (None, false) => {
                    for (k, v) in &a.set {
                        let Some(f) =
                            self.extension.fields.iter().find(|f| &f.key == k && f.resource == a.resource)
                        else {
                            return Err(format!(
                                "the extension action '{}' sets '{k}', not a field of {}",
                                a.key, a.resource
                            ));
                        };
                        let ok = match v {
                            serde_json::Value::String(_) | serde_json::Value::Null => true,
                            serde_json::Value::Bool(_) => f.kind == FieldKind::Bool,
                            serde_json::Value::Number(_) => f.kind == FieldKind::Number,
                            _ => false,
                        };
                        if !ok {
                            return Err(format!(
                                "the extension action '{}': value of '{k}' of the wrong type",
                                a.key
                            ));
                        }
                    }
                }
            }
        }
        let mut tabs = std::collections::HashSet::new();
        for t in &self.extension.tabs {
            if !is_identifier(&t.resource) || !is_identifier(&t.key) {
                return Err(format!("extension tab '{}.{}' invalid", t.resource, t.key));
            }
            if !tabs.insert((t.resource.as_str(), t.key.as_str())) {
                return Err(format!("duplicate extension tab '{}'", t.key));
            }
            if t.label.trim().is_empty() || t.label.chars().count() > 40 {
                return Err(format!("the extension tab '{}' needs a label (at most 40 characters)", t.key));
            }
            if let Some(icon) = &t.icon {
                let ok = !icon.is_empty()
                    && icon.len() <= 48
                    && icon.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
                if !ok {
                    return Err(format!("the extension tab '{}': invalid icon '{icon}'", t.key));
                }
            }
            if self.ui.is_none() {
                return Err(format!(
                    "the extension tab '{}' needs [ui]: the tab is a page of the extension",
                    t.key
                ));
            }
            if let Some(page) = &t.page {
                if !is_safe_path(page) || !page.ends_with(".html") {
                    return Err(format!(
                        "the extension tab '{}': page '{page}' is not an .html file of the UI",
                        t.key
                    ));
                }
            }
        }
        Ok(())
    }

    fn validate_assistant(&self) -> std::result::Result<(), String> {
        if self.assistant_tools.len() > MAX_ASSISTANT_TOOLS {
            return Err(format!("assistant_tools: at most {MAX_ASSISTANT_TOOLS} entries"));
        }
        let mut names = std::collections::HashSet::new();
        for t in &self.assistant_tools {
            let n = &t.name;
            if !is_identifier(n) || !names.insert(n.as_str()) {
                return Err(format!("assistant_tools: name '{n}' invalid or duplicate"));
            }
            match (&t.command, &t.resource, t.action) {
                (Some(c), None, None) if is_identifier(c) => {}
                (Some(c), None, None) => {
                    return Err(format!("assistant_tools '{n}': command '{c}' is not an identifier"));
                }
                (None, Some(r), Some(_)) => {
                    if !self.resources.iter().any(|d| &d.name == r) {
                        return Err(format!(
                            "assistant_tools '{n}': the resource '{r}' is not declared by the plugin"
                        ));
                    }
                }
                _ => {
                    return Err(format!(
                        "assistant_tools '{n}': give either a command, or a resource with an action (list, create, update)"
                    ));
                }
            }
            let d = t.description.trim();
            if d.is_empty() || d.chars().count() > MAX_ASSISTANT_DESCRIPTION {
                return Err(format!(
                    "assistant_tools '{n}': description required, at most {MAX_ASSISTANT_DESCRIPTION} characters"
                ));
            }
            if let Some(s) = &t.input_schema {
                if s.get("type").and_then(|v| v.as_str()) != Some("object") {
                    return Err(format!(
                        "assistant_tools '{n}': input_schema must be an object schema (type = \"object\")"
                    ));
                }
                if s.to_string().len() > 8192 {
                    return Err(format!("assistant_tools '{n}': input_schema is larger than 8 KiB"));
                }
            }
        }
        if let Some(a) = &self.assistant {
            if a.prompt.chars().count() > MAX_ASSISTANT_PROMPT {
                return Err(format!("assistant.prompt: at most {MAX_ASSISTANT_PROMPT} characters"));
            }
        }
        Ok(())
    }

    fn validate_schedules(&self) -> std::result::Result<(), String> {
        if self.schedules.len() > MAX_SCHEDULES {
            return Err(format!("schedules: at most {MAX_SCHEDULES} entries"));
        }
        let mut names = std::collections::HashSet::new();
        for s in &self.schedules {
            let n = &s.name;
            if !is_identifier(n) || !names.insert(n.as_str()) {
                return Err(format!("schedules: name '{n}' invalid or duplicate"));
            }
            if !self.permissions.run_commands.contains(&s.command) {
                return Err(format!(
                    "schedules '{n}': the command '{}' is not in permissions.run_commands",
                    s.command
                ));
            }
            if let Some(t) = s.targets.iter().find(|t| !self.permissions.run_targets.contains(t)) {
                return Err(format!("schedules '{n}': the target '{t}' is not in permissions.run_targets"));
            }
            let origin = s.target.split('/').take(3).collect::<Vec<_>>().join("/");
            let clean =
                !s.target.chars().any(|c| c.is_whitespace() || c.is_control()) && !origin.contains('@');
            let path_ok = origin == s.target || s.target[origin.len()..].starts_with('/');
            if !is_origin(&origin) || !clean || !path_ok {
                return Err(format!(
                    "schedules '{n}': target must be an http(s) address, e.g. https://svc:8080/run"
                ));
            }
            if !self.permissions.network.contains(&origin) {
                return Err(format!(
                    "schedules '{n}': the origin '{origin}' of the target is not in permissions.network"
                ));
            }
            if let Some(key) = &s.service_key {
                if !self.service_keys.iter().any(|k| &k.id == key) {
                    return Err(format!("schedules '{n}': service_key '{key}' is not in [[service_keys]]"));
                }
            }
            let ranges = [
                ("min_interval_minutes", s.min_interval_minutes, 1, 1440 * 31),
                ("max_runtime_minutes", s.max_runtime_minutes, 1, MAX_SCHEDULE_RUNTIME_MINUTES),
                ("max_per_tenant", s.max_per_tenant, 1, MAX_SCHEDULES_PER_TENANT),
            ];
            for (what, v, lo, hi) in ranges {
                if v.is_some_and(|v| v < lo || v > hi) {
                    return Err(format!("schedules '{n}': {what} must be {lo} to {hi}"));
                }
            }
        }
        Ok(())
    }

    fn validate_service_keys(&self) -> std::result::Result<(), String> {
        let mut ids = std::collections::HashSet::new();
        for s in &self.service_keys {
            if !is_service_id(&s.id) || !ids.insert(s.id.as_str()) {
                return Err(format!("service key '{}' invalid or duplicate", s.id));
            }
            if s.label.trim().is_empty() {
                return Err(format!("the service key '{}' has no label", s.id));
            }
            let repeated = s.scopes.iter().enumerate().any(|(i, x)| s.scopes[..i].contains(x));
            if s.scopes.is_empty() || repeated {
                return Err(format!("the scopes of the service key '{}' are empty or repeated", s.id));
            }
        }
        Ok(())
    }

    fn validate_config(&self) -> std::result::Result<(), String> {
        let mut keys = std::collections::HashSet::new();
        for c in &self.config {
            if !is_identifier(&c.key) || !keys.insert(c.key.as_str()) {
                return Err(format!("config '{}' invalid or duplicate", c.key));
            }
            if c.label.trim().is_empty() {
                return Err(format!("the config '{}' has no label", c.key));
            }
            if c.kind == ConfigKind::Choice && c.options.is_empty() {
                return Err(format!("the choice config '{}' has no options", c.key));
            }
            if c.public && c.kind == ConfigKind::Secret {
                return Err(format!("the secret config '{}' cannot be public", c.key));
            }
            if c.scope == ConfigScope::Tenant && c.public {
                return Err(format!("the tenant config '{}' cannot be public", c.key));
            }
            if let Some(e) = &c.edit {
                if c.scope != ConfigScope::Tenant {
                    return Err(format!("the config '{}' has `edit` but is not `scope = \"tenant\"`", c.key));
                }
                if !self.user_permissions.iter().any(|p| &p.key == e) {
                    return Err(format!(
                        "the config '{}' names the permission '{e}', which is not declared",
                        c.key
                    ));
                }
            }
            if let Some(d) = &c.default {
                if c.kind == ConfigKind::Secret || c.check(d).is_none() {
                    return Err(format!("the default of the config '{}' does not fit its kind", c.key));
                }
            }
        }
        if let Some(ui) = &self.ui {
            if let Some(pg) = &ui.settings_page {
                if pg.trim().is_empty() || pg.len() > 200 || pg.chars().any(char::is_control) {
                    return Err("ui.settings_page is not a valid place".into());
                }
            }
            if let Some(e) = &ui.settings_edit {
                if !self.user_permissions.iter().any(|p| &p.key == e) {
                    return Err(format!(
                        "ui.settings_edit names the permission '{e}', which is not declared"
                    ));
                }
            }
        }
        Ok(())
    }

    fn validate_embeds(&self) -> std::result::Result<(), String> {
        if self.embeds.len() > MAX_EMBEDS {
            return Err(format!("[[embeds]]: at most {MAX_EMBEDS}"));
        }
        let mut seen = std::collections::HashSet::new();
        for e in &self.embeds {
            if !is_point(&e.name) || !seen.insert(e.name.clone()) {
                return Err(format!("[[embeds]]: invalid or repeated name '{}'", e.name));
            }
            if !e.entry.ends_with(".html") || !crate::is_safe_path(&e.entry) {
                return Err(format!("[[embeds]] {}: entry must be an .html page of the UI", e.name));
            }
            if e.contract.len() > 32 || e.contract.chars().any(char::is_control) {
                return Err(format!("[[embeds]] {}: contract is at most 32 characters", e.name));
            }
            if e.commands.is_empty() || e.commands.len() > 16 {
                return Err(format!("[[embeds]] {}: name 1 to 16 commands", e.name));
            }
            for c in &e.commands {
                if !self.permissions.run_commands.contains(c) {
                    return Err(format!("[[embeds]] {}: '{c}' is not in permissions.run_commands", e.name));
                }
            }
        }
        if self.permissions.embeds.len() > 16
            || self.permissions.embeds.iter().any(|p| !is_plugin_id(p) || p == &self.id)
        {
            return Err("permissions.embeds: at most 16 plugin ids, not the plugin itself".into());
        }
        let targets = &self.permissions.run_targets;
        let mut seen = std::collections::HashSet::new();
        if targets.len() > 16
            || targets.iter().any(|p| !is_plugin_id(p) || p == &self.id || !seen.insert(p.as_str()))
        {
            return Err(
                "permissions.run_targets: at most 16 distinct plugin ids, not the plugin itself".into()
            );
        }
        if !targets.is_empty() && self.permissions.run_commands.is_empty() {
            return Err("permissions.run_targets needs permissions.run_commands".into());
        }
        Ok(())
    }

    fn validate_tables(&self) -> std::result::Result<(), String> {
        if self.tables.len() > 64 {
            return Err("[[tables]]: at most 64".into());
        }
        let mut seen = std::collections::HashSet::new();
        for t in &self.tables {
            if !is_ident(&t.name) || !is_ident(&t.owner_column) {
                return Err(format!(
                    "[[tables]]: invalid table or column ('{}', '{}')",
                    t.name, t.owner_column
                ));
            }
            if !matches!(t.insert_for.as_str(), "" | "reader" | "visitor") {
                return Err(format!("[[tables]] {}: insert_for must be \"reader\" or \"visitor\"", t.name));
            }
            for a in &t.write_actions {
                let well_formed = a.chars().next().is_some_and(|c| c.is_ascii_lowercase())
                    && a.len() <= 32
                    && a.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                    && !["see", "read", "write", "manage"].contains(&a.as_str());
                if !well_formed {
                    return Err(format!(
                        "[[tables]] {}: write_actions '{a}' is not a valid action name",
                        t.name
                    ));
                }
            }
            if t.write_actions.len() > 8 {
                return Err(format!("[[tables]] {}: write_actions has at most 8 names", t.name));
            }
            if !seen.insert(t.name.clone()) {
                return Err(format!("[[tables]]: '{}' is declared twice", t.name));
            }
        }
        Ok(())
    }

    fn validate_contributions(&self) -> std::result::Result<(), String> {
        if self.contributes.len() > MAX_CONTRIBUTES {
            return Err(format!("[[contributes]]: at most {MAX_CONTRIBUTES}"));
        }
        let mut seen = std::collections::HashSet::new();
        for c in &self.contributes {
            if !is_point(&c.point) || !is_point(&c.id) {
                return Err(format!("[[contributes]]: invalid point or id ('{}', '{}')", c.point, c.id));
            }
            if !seen.insert((c.point.clone(), c.id.clone())) {
                return Err(format!("[[contributes]]: '{}' of '{}' is declared twice", c.id, c.point));
            }
            if c.label.chars().count() > 120 || c.label.chars().any(char::is_control) {
                return Err("[[contributes]]: label is at most 120 characters, no control characters".into());
            }
            if let Some(d) = &c.data {
                if !d.is_object()
                    || serde_json::to_vec(d).map(|b| b.len()).unwrap_or(usize::MAX) > MAX_CONTRIBUTION_DATA
                {
                    return Err(format!(
                        "[[contributes]]: data must be an object of at most {MAX_CONTRIBUTION_DATA} bytes"
                    ));
                }
            }
        }
        if self.permissions.contributions.len() > MAX_CONTRIBUTES
            || !self.permissions.contributions.iter().all(|p| is_point(p))
        {
            return Err(format!("permissions.contributions: at most {MAX_CONTRIBUTES} valid points"));
        }
        Ok(())
    }

    fn validate_resource_providers(&self) -> std::result::Result<(), String> {
        let mut kinds = std::collections::HashSet::new();
        for p in &self.resource_providers {
            if !is_identifier(&p.kind) || !kinds.insert(p.kind.as_str()) {
                return Err(format!("resource provider '{}' invalid or duplicate", p.kind));
            }
            if p.label.trim().is_empty() || p.label.chars().count() > 60 {
                return Err(format!(
                    "the resource provider '{}' needs a label (60 characters at most)",
                    p.kind
                ));
            }
        }
        if self.resource_providers.len() > 16 {
            return Err("at most 16 resource providers".into());
        }
        Ok(())
    }

    fn validate_public_commands(&self) -> std::result::Result<(), String> {
        let mut names = std::collections::HashSet::new();
        for c in &self.public_commands {
            if !is_identifier(&c.name) || !names.insert(c.name.as_str()) {
                return Err(format!("public command '{}' invalid or duplicate", c.name));
            }
            if c.description.trim().is_empty() {
                return Err(format!("the public command '{}' has no description", c.name));
            }
            if c.max_arg_bytes.is_some_and(|n| n == 0 || n > MAX_PUBLIC_ARG_BYTES) {
                return Err(format!(
                    "public command '{}': max_arg_bytes must be between 1 and {MAX_PUBLIC_ARG_BYTES}",
                    c.name
                ));
            }
            if c.write && !self.tables.iter().any(|t| t.insert_for == "visitor") {
                return Err(format!(
                    "public command '{}': write = true needs a table with insert_for = \"visitor\" in [[tables]]",
                    c.name
                ));
            }
        }
        Ok(())
    }

    /// `[[resources.links]]`: keys unique in the resource, a label, a place of the plugin, a command name as the condition.
    fn validate_resource_links(&self) -> std::result::Result<(), String> {
        for r in &self.resources {
            let mut keys = std::collections::HashSet::new();
            for l in &r.links {
                let at = format!("link '{}.{}'", r.name, l.key);
                if !is_identifier(&l.key) || !keys.insert(l.key.as_str()) {
                    return Err(format!("{at}: invalid or duplicate key"));
                }
                if l.label.trim().is_empty() || l.label.chars().count() > 80 {
                    return Err(format!("{at}: a label of at most 80 characters is needed"));
                }
                if !is_place(&l.route.replace("{id}", "x")) {
                    return Err(format!("{at}: route must be a place of the plugin (letters, digits and / _ - . = & ? % :, at most 200), with {{id}} for the item"));
                }
                if l.condition.as_deref().is_some_and(|c| !is_identifier(c)) {
                    return Err(format!("{at}: condition is the name of a command"));
                }
            }
            if r.links.iter().filter(|l| l.open).count() > 1 {
                return Err(format!("resource '{}': at most one link opens the item (open = true)", r.name));
            }
        }
        Ok(())
    }

    fn validate_translation(&self, lang: &str, tr: &Translation) -> std::result::Result<(), String> {
        if !is_lang(lang) || lang == "en" {
            return Err("invalid language (two or three lower-case letters, not en)".into());
        }
        let texts = [&tr.name, &tr.description, &tr.label].into_iter().flatten();
        let mut all: Vec<&String> = texts.collect();
        for (name, rt) in &tr.resources {
            let Some(r) = self.resource(name) else {
                return Err(format!("resource '{name}' does not exist"));
            };
            all.extend(rt.label.iter());
            for (key, label) in &rt.links {
                if !r.links.iter().any(|l| &l.key == key) {
                    return Err(format!("link '{name}.{key}' does not exist"));
                }
                all.push(label);
            }
            for (key, label) in &rt.fields {
                if !r.fields.iter().any(|f| &f.key == key) {
                    return Err(format!("field '{name}.{key}' does not exist"));
                }
                all.push(label);
            }
            for (key, labels) in &rt.options {
                let Some(f) = r.fields.iter().find(|f| &f.key == key && f.kind == FieldKind::Choice) else {
                    return Err(format!("'{name}.{key}' is not a choice field"));
                };
                if let Some(v) = labels.keys().find(|v| !f.options.contains(v)) {
                    return Err(format!("'{v}' is not an option of '{name}.{key}'"));
                }
                all.extend(labels.values());
            }
        }
        for (view, kt) in &tr.kpi {
            if !self.kpi.iter().any(|k| &k.view == view) {
                return Err(format!("KPI view '{view}' is not declared"));
            }
            all.extend(kt.label.iter());
            all.extend(kt.columns.values());
        }
        for (key, pt) in &tr.permissions {
            if !self.user_permissions.iter().any(|p| &p.key == key) {
                return Err(format!("user permission '{key}' is not declared"));
            }
            all.extend(pt.label.iter());
            all.extend(pt.description.iter());
        }
        for (key, label) in &tr.extension.fields {
            if !self.extension.fields.iter().any(|f| &f.key == key) {
                return Err(format!("extension field '{key}' is not declared"));
            }
            all.push(label);
        }
        for (key, label) in &tr.extension.actions {
            if !self.extension.actions.iter().any(|a| &a.key == key) {
                return Err(format!("extension action '{key}' is not declared"));
            }
            all.push(label);
        }
        for (key, label) in &tr.extension.tabs {
            if !self.extension.tabs.iter().any(|t| &t.key == key) {
                return Err(format!("extension tab '{key}' is not declared"));
            }
            all.push(label);
        }
        for (id, label) in &tr.folder_profiles {
            if !self.folder_profiles.iter().any(|p| &p.id == id) {
                return Err(format!("folder profile '{id}' is not declared"));
            }
            if label.trim().is_empty() || label.chars().count() > 80 {
                return Err(format!("folder profile '{id}': a label of 1 to 80 characters is required"));
            }
        }
        for (id, label) in &tr.nav {
            if !self.nav.iter().any(|n| &n.id == id) {
                return Err(format!("nav entry '{id}' is not declared"));
            }
            all.push(label);
        }
        for (key, ct) in &tr.config {
            if !self.config.iter().any(|c| &c.key == key) {
                return Err(format!("config '{key}' is not declared"));
            }
            all.extend(ct.label.iter());
            all.extend(ct.description.iter());
        }
        for (id, st) in &tr.service_keys {
            if !self.service_keys.iter().any(|s| &s.id == id) {
                return Err(format!("service key '{id}' is not declared"));
            }
            all.extend(st.label.iter());
            all.extend(st.description.iter());
        }
        if all.iter().any(|t| t.chars().count() > 300) {
            return Err("text longer than 300 characters".into());
        }
        Ok(())
    }

    /// The manifest with the texts of `lang` (e.g. `it`, `it-IT`) where it has them; English for
    /// the rest and for the languages it does not have.
    pub fn localized(&self, lang: &str) -> Manifest {
        let mut m = self.localized_texts(lang);
        if let Some(d) = self.display.as_ref().filter(|d| !d.label.is_empty()) {
            let base = lang.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase();
            let label = d.i18n.get(&base).unwrap_or(&d.label);
            m.name = label.clone();
            m.contribution.label = label.clone();
        }
        m
    }

    fn localized_texts(&self, lang: &str) -> Manifest {
        let mut m = self.clone();
        let base = lang.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase();
        // the texts of the manifest itself, else the ones the plugin brings in `lang/`, else the ones a language plugin brings for it
        let Some(tr) = self
            .i18n
            .get(&base)
            .cloned()
            .or_else(|| crate::language::own_texts_for(&base, &self.id))
            .or_else(|| crate::language::texts_for(&base, &self.id))
        else {
            return m;
        };
        let tr = &tr;
        let set = |target: &mut String, v: &Option<String>| {
            if let Some(v) = v {
                *target = v.clone();
            }
        };
        set(&mut m.name, &tr.name);
        set(&mut m.description, &tr.description);
        if let Some(d) = &tr.details {
            m.details = Some(d.clone());
        }
        set(&mut m.contribution.label, &tr.label);
        for r in &mut m.resources {
            let Some(rt) = tr.resources.get(&r.name) else {
                continue;
            };
            set(&mut r.label, &rt.label);
            for l in &mut r.links {
                if let Some(label) = rt.links.get(&l.key) {
                    l.label = label.clone();
                }
            }
            for f in &mut r.fields {
                if let Some(label) = rt.fields.get(&f.key) {
                    f.label = label.clone();
                }
                if let Some(labels) = rt.options.get(&f.key) {
                    f.option_labels.extend(labels.iter().map(|(k, v)| (k.clone(), v.clone())));
                }
            }
        }
        for r in &mut m.resources {
            for f in &mut r.fields {
                if let Some(g) = f.group.as_ref().and_then(|g| tr.filter_groups.get(g)) {
                    f.group = Some(g.clone());
                }
            }
        }
        for md in &mut m.metadata {
            for f in &mut md.fields {
                if let Some(label) = tr.metadata.get(&f.key) {
                    f.label = label.clone();
                }
                if let Some(labels) = tr.metadata_options.get(&f.key) {
                    f.option_labels.extend(labels.iter().map(|(k, v)| (k.clone(), v.clone())));
                }
                if let Some(g) = f.group.as_ref().and_then(|g| tr.filter_groups.get(g)) {
                    f.group = Some(g.clone());
                }
            }
        }
        for k in &mut m.kpi {
            let Some(kt) = tr.kpi.get(&k.view) else {
                continue;
            };
            set(&mut k.label, &kt.label);
            k.columns.extend(kt.columns.iter().map(|(c, v)| (c.clone(), v.clone())));
        }
        for p in &mut m.user_permissions {
            let Some(pt) = tr.permissions.get(&p.key) else {
                continue;
            };
            set(&mut p.label, &pt.label);
            set(&mut p.description, &pt.description);
        }
        for f in &mut m.extension.fields {
            if let Some(label) = tr.extension.fields.get(&f.key) {
                f.label = label.clone();
            }
        }
        for a in &mut m.extension.actions {
            if let Some(label) = tr.extension.actions.get(&a.key) {
                a.label = label.clone();
            }
        }
        for t in &mut m.extension.tabs {
            if let Some(label) = tr.extension.tabs.get(&t.key) {
                t.label = label.clone();
            }
        }
        for p in &mut m.folder_profiles {
            if let Some(label) = tr.folder_profiles.get(&p.id) {
                p.label = label.clone();
            }
        }
        for n in &mut m.nav {
            if let Some(label) = tr.nav.get(&n.id) {
                n.label = label.clone();
            }
        }
        for c in &mut m.config {
            let Some(ct) = tr.config.get(&c.key) else {
                continue;
            };
            set(&mut c.label, &ct.label);
            set(&mut c.description, &ct.description);
        }
        for s in &mut m.service_keys {
            let Some(st) = tr.service_keys.get(&s.id) else {
                continue;
            };
            set(&mut s.label, &st.label);
            set(&mut s.description, &st.description);
        }
        m
    }
}

/// Language code of a translation: two or three lower-case letters (`it`, `fr`, `fur`).
fn is_lang(s: &str) -> bool {
    (2..=3).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase())
}

/// `com.company.name`: at least two segments, lower case, digits and `-`.
pub fn is_plugin_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('.').collect();
    id.len() <= 64
        && parts.len() >= 2
        && parts.iter().all(|p| {
            !p.is_empty()
                && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
                && !p.starts_with('-')
        })
}

/// PostgreSQL schema of a plugin: `plg_` + sanitized id (max 63 characters).
pub fn schema_name(id: &str) -> String {
    let s: String = id.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    let mut name = format!("plg_{s}");
    name.truncate(63);
    name
}

fn is_origin(o: &str) -> bool {
    let rest = o.strip_prefix("https://").or_else(|| o.strip_prefix("http://"));
    match rest {
        Some(host) => {
            !host.is_empty()
                && !host.contains('/')
                && host.chars().all(|c| c.is_ascii_alphanumeric() || ".-:[]".contains(c))
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_read_defaults_to_false_and_must_be_a_bool() {
        let base = "id = \"com.x.p\"
name = \"P\"
version = \"0.1.0\"
[contribution]
icon = \"x\"
label = \"P\"
";
        assert!(!Manifest::from_toml(base).unwrap().permissions.files_read);
        let on = format!(
            "{base}[permissions]
files_read = true
"
        );
        assert!(Manifest::from_toml(&on).unwrap().permissions.files_read);
        let bad = format!(
            "{base}[permissions]
files_read = \"read\"
"
        );
        assert!(Manifest::from_toml(&bad).is_err());
    }

    #[test]
    fn a_reference_names_a_resource_of_the_plugin_and_sits_on_a_text_field() {
        let base = "id = \"com.x.p\"
name = \"P\"
version = \"0.1.0\"
[contribution]
icon = \"x\"
label = \"P\"
[[resources]]
name = \"a\"
fields = [{ key = \"t\", kind = \"text\" }]
[[resources]]
name = \"b\"
";
        let ok = format!("{base}fields = [{{ key = \"a\", kind = \"text\", references = \"a\" }}]\n");
        let m = Manifest::from_toml(&ok).unwrap();
        assert_eq!(m.resources[1].fields[0].references.as_deref(), Some("a"));
        for bad in [
            "{ key = \"a\", kind = \"text\", references = \"nope\" }",
            "{ key = \"a\", kind = \"number\", references = \"a\" }",
        ] {
            assert!(Manifest::from_toml(&format!("{base}fields = [{bad}]\n")).is_err(), "{bad}");
        }
    }

    #[test]
    fn folder_profiles_are_checked() {
        let base = "id = \"com.x.p\"
name = \"P\"
version = \"0.1.0\"
[contribution]
icon = \"x\"
label = \"P\"
";
        let ok = format!("{base}[[folder_profiles]]\nid = \"tiles3d\"\nlabel = \"3D Tiles dataset\"\nmarkers = [\"tileset.json\"]\n");
        let m = Manifest::from_toml(&ok).unwrap();
        assert_eq!(m.folder_profiles[0].markers, ["tileset.json"]);
        assert!(Manifest::from_toml(base).unwrap().folder_profiles.is_empty());
        for bad in [
            "id = \"Bad Id\"\nlabel = \"x\"\nmarkers = [\"a\"]",
            "id = \"a\"\nlabel = \"\"\nmarkers = [\"a\"]",
            "id = \"a\"\nlabel = \"x\"\nmarkers = []",
            "id = \"a\"\nlabel = \"x\"\nmarkers = [\"a/b\"]",
            "id = \"a\"\nlabel = \"x\"\nmarkers = [\"..\"]",
            "id = \"a\"\nlabel = \"x\"\nmarkers = [\"a\"]\nextra = 1",
        ] {
            assert!(Manifest::from_toml(&format!("{base}[[folder_profiles]]\n{bad}\n")).is_err(), "{bad}");
        }
        // translated labels: only for a declared profile, and the localized manifest carries them
        let it = format!("{ok}[i18n.it.folder_profiles]\ntiles3d = \"Dataset 3D Tiles\"\n");
        let m = Manifest::from_toml(&it).unwrap();
        assert_eq!(m.localized("it").folder_profiles[0].label, "Dataset 3D Tiles");
        assert_eq!(m.localized("en").folder_profiles[0].label, "3D Tiles dataset");
        assert_eq!(m.folder_profile_labels("tiles3d")["it"], "Dataset 3D Tiles");
        assert!(Manifest::from_toml(&format!("{ok}[i18n.it.folder_profiles]\nother = \"x\"\n")).is_err());
        let twice = format!("{ok}[[folder_profiles]]\nid = \"tiles3d\"\nlabel = \"y\"\nmarkers = [\"b\"]\n");
        assert!(Manifest::from_toml(&twice).is_err());
    }

    #[test]
    fn files_write_defaults_to_false_and_must_be_a_bool() {
        let base = "id = \"com.x.p\"
name = \"P\"
version = \"0.1.0\"
[contribution]
icon = \"x\"
label = \"P\"
";
        assert!(!Manifest::from_toml(base).unwrap().permissions.files_write);
        let on = format!("{base}[permissions]\nfiles_write = true\n");
        assert!(Manifest::from_toml(&on).unwrap().permissions.files_write);
        let bad = format!("{base}[permissions]\nfiles_write = \"yes\"\n");
        assert!(Manifest::from_toml(&bad).is_err());
    }

    #[test]
    fn script_eval_defaults_to_false_and_must_be_a_bool() {
        let base = "id = \"com.x.p\"
name = \"P\"
version = \"0.1.0\"
[contribution]
icon = \"x\"
label = \"P\"
";
        assert!(!Manifest::from_toml(base).unwrap().permissions.script_eval);
        let on = format!(
            "{base}[permissions]
script_eval = true
"
        );
        assert!(Manifest::from_toml(&on).unwrap().permissions.script_eval);
        let bad = format!(
            "{base}[permissions]
script_eval = \"yes\"
"
        );
        assert!(Manifest::from_toml(&bad).is_err());
    }

    const NOTES: &str = r#"
        id = "com.mosaikit.notes"
        name = "Notes"
        version = "0.3.0"
        [contribution]
        icon = "📝"
        label = "Notes"
        [[resources]]
        name = "notes"
        fields = [
          { key = "title", label = "Title", kind = "text", required = true },
          { key = "tag", label = "Tag", kind = "choice", options = ["a", "b"] },
        ]
        [permissions]
        hooks = ["notes"]
        frame_src = ["https://web.geolibre.app"]
        [[kpi]]
        view = "kpi_notes_by_tag"
        label = "Notes by tag"
    "#;

    #[test]
    fn brochure_is_optional_and_checked() {
        let m = Manifest::from_toml(NOTES).unwrap();
        assert!(m.author.is_none() && m.screenshots.is_empty());
        // fields of the top level go before the first table: put them after `version`
        let top = |extra: &str| {
            Manifest::from_toml(&NOTES.replacen(
                "[contribution]",
                &format!(
                    "{extra}
[contribution]"
                ),
                1,
            ))
        };
        let ok = top("author = \"Mosaikit\"
license = \"MIT\"
homepage = \"https://example.org/notes\"
screenshots = [\"one.png\", \"two-2.webp\"]
details = \"First paragraph.\"")
        .unwrap();
        assert_eq!(ok.license.as_deref(), Some("MIT"));
        assert_eq!(ok.screenshots.len(), 2);
        assert_eq!(top("icon_image = \"icon.webp\"").unwrap().icon_image.as_deref(), Some("icon.webp"));
        assert!(top("icon_image = \"../icon.png\"").is_err());
        assert!(top("icon_image = \"icon.exe\"").is_err());
        assert!(top("homepage = \"ftp://example.org\"").is_err());
        assert!(top("screenshots = [\"../x.png\"]").is_err());
        assert!(top("screenshots = [\"x.exe\"]").is_err());
        assert!(top("screenshots = [\"1.png\",\"2.png\",\"3.png\",\"4.png\",\"5.png\",\"6.png\",\"7.png\",\"8.png\",\"9.png\"]").is_err());
    }

    #[test]
    fn parse_valid() {
        let m = Manifest::from_toml(NOTES).unwrap();
        assert_eq!(m.schema_name(), "plg_com_mosaikit_notes");
        assert_eq!(m.resources[0].title_key(), Some("title"));
        assert_eq!(m.api(), API_VERSION);
        assert!(m.deprecations().is_empty());
    }

    #[test]
    fn contribution_is_optional() {
        let toml = "id = \"com.example.bare\"
name = \"Bare\"
version = \"1.0.0\"
kind = \"service\"
";
        let m = Manifest::from_toml(toml).unwrap();
        assert_eq!(m.contribution.label, "Bare");
        assert!(!m.contribution.icon.is_empty());
        let m = Manifest::from_toml(&format!(
            "{toml}[contribution]
label = \"Mine\"
"
        ))
        .unwrap();
        assert_eq!(m.contribution.label, "Mine");
    }

    #[test]
    fn requires_range_and_api() {
        let with = |req: &str| Manifest::from_toml(&format!("{NOTES}\n[requires]\n{req}\n")).unwrap();
        let m = with("mosaikit = \">=1.2, <2\"\napi = 1");
        assert!(m.check_compatible(Version(1, 2, 0)).is_ok());
        assert!(m.check_compatible(Version(1, 9, 3)).is_ok());
        assert_eq!(
            m.check_compatible(Version(1, 1, 0)),
            Err(Incompatible::Mosaikit { range: ">=1.2, <2".into(), kernel: "1.1.0".into() })
        );
        assert!(m.check_compatible(Version(2, 0, 0)).is_err());
        // another API is refused by the kernel, not by the parser
        assert_eq!(
            with("api = 2").check_compatible(Version(1, 2, 0)),
            Err(Incompatible::Api { wanted: 2, supported: API_VERSION })
        );
        assert!(Manifest::from_toml(&format!("{NOTES}\n[requires]\nmosaikit = \"soon\"\n")).is_err());
        assert!(Manifest::from_toml(&format!("{NOTES}\n[requires]\napi = 0\n")).is_err());
    }

    #[test]
    fn deprecated_keys_still_work() {
        let m = Manifest::from_toml(&format!("abi = 1\nmin_kernel = \"1.3.0\"\n{NOTES}")).unwrap();
        assert_eq!(m.deprecations().len(), 2);
        assert!(m.check_compatible(Version(1, 3, 0)).is_ok());
        assert!(m.check_compatible(Version(1, 2, 9)).is_err());
        // `[requires]` wins over the old keys
        let both = format!("min_kernel = \"1.3.0\"\n{NOTES}\n[requires]\nmosaikit = \">=1.0\"\n");
        assert!(Manifest::from_toml(&both).unwrap().check_compatible(Version(1, 0, 0)).is_ok());
    }

    #[test]
    fn validation_errors() {
        let bad_id = NOTES.replace(r#"id = "com.mosaikit.notes""#, r#"id = "notes""#);
        assert!(Manifest::from_toml(&bad_id).is_err());
        let bad_version = NOTES.replace(r#"version = "0.3.0""#, r#"version = "1.0""#);
        assert!(Manifest::from_toml(&bad_version).is_err());
        let reserved = NOTES.replace(r#"key = "tag""#, r#"key = "tenant_id""#);
        assert!(Manifest::from_toml(&reserved).is_err());
        let bad_origin = NOTES.replace("https://web.geolibre.app", "javascript:alert(1)");
        assert!(Manifest::from_toml(&bad_origin).is_err());
        let bad_kpi = NOTES.replace("kpi_notes_by_tag", "notes_by_tag");
        assert!(Manifest::from_toml(&bad_kpi).is_err());
        let unknown = format!("{NOTES}\nunknown = 1");
        assert!(Manifest::from_toml(&unknown).is_err());
    }

    const ITALIAN: &str = r#"
        [i18n.it]
        name = "Note"
        label = "Note"
        [i18n.it.resources.notes]
        label = "Note"
        fields = { title = "Titolo" }
        options.tag = { a = "prima" }
        [i18n.it.kpi.kpi_notes_by_tag]
        label = "Note per tag"
        columns = { n = "numero" }
    "#;

    #[test]
    fn translations() {
        let m = Manifest::from_toml(&format!("{NOTES}{ITALIAN}")).unwrap();
        let it = m.localized("it-IT");
        assert_eq!((it.name.as_str(), it.contribution.label.as_str()), ("Note", "Note"));
        assert_eq!(it.resources[0].label, "Note");
        assert_eq!(it.resources[0].fields[0].label, "Titolo");
        // what the translation does not have stays in English
        assert_eq!(it.resources[0].fields[1].label, "Tag");
        assert_eq!(it.resources[0].fields[1].option_labels.get("a").map(String::as_str), Some("prima"));
        assert_eq!(it.kpi[0].label, "Note per tag");
        assert_eq!(it.kpi[0].columns.get("n").map(String::as_str), Some("numero"));
        // English, and the languages without a translation
        assert_eq!(m.localized("en").contribution.label, "Notes");
        assert_eq!(m.localized("fr"), m);
        // the translations survive the round trip through JSON (the manifest stored by the kernel)
        let json = serde_json::to_string(&m).unwrap();
        assert_eq!(serde_json::from_str::<Manifest>(&json).unwrap(), m);
    }

    const LINKS: &str = r#"
        [[resources.links]]
        key = "profile"
        label = "Complete the profile"
        route = "item/{id}/profile"
        condition = "needs_profile"
    "#;

    #[test]
    fn links_in_the_details_panel() {
        let m = Manifest::from_toml(&format!("{NOTES}{LINKS}")).unwrap();
        let l = &m.resources[0].links[0];
        assert_eq!(
            (l.key.as_str(), l.route.as_str(), l.condition.as_deref()),
            ("profile", "item/{id}/profile", Some("needs_profile"))
        );
        // translated like the fields
        let it = format!(
            "{NOTES}{LINKS}\n[i18n.it.resources.notes]\nlinks = {{ profile = \"Completa il profilo\" }}\n"
        );
        assert_eq!(
            Manifest::from_toml(&it).unwrap().localized("it").resources[0].links[0].label,
            "Completa il profilo"
        );
        assert_eq!(m.localized("it").resources[0].links[0].label, "Complete the profile");
        // survives the JSON round trip
        assert_eq!(serde_json::from_str::<Manifest>(&serde_json::to_string(&m).unwrap()).unwrap(), m);
        // one link opens the item itself, no more
        let open = format!("{LINKS}\n        open = true\n");
        assert!(Manifest::from_toml(&format!("{NOTES}{open}")).unwrap().resources[0].links[0].open);
        let two = format!("{NOTES}{open}\n[[resources.links]]\nkey = \"other\"\nlabel = \"Other\"\nroute = \"x/{{id}}\"\nopen = true\n");
        assert!(Manifest::from_toml(&two).is_err(), "two links cannot both open the item");
        for bad in [
            LINKS.replace("\"profile\"", "\"Profile\""),
            LINKS.replace("item/{id}/profile", "javascript:alert(1)"),
            LINKS.replace("item/{id}/profile", "../a b"),
            LINKS.replace("Complete the profile", ""),
            LINKS.replace("needs_profile", "Needs Profile"),
            format!("{LINKS}{LINKS}"),
        ] {
            assert!(Manifest::from_toml(&format!("{NOTES}{bad}")).is_err(), "{bad}");
        }
        let unknown = format!("{NOTES}{LINKS}\n[i18n.it.resources.notes]\nlinks = {{ other = \"x\" }}\n");
        assert!(Manifest::from_toml(&unknown).is_err());
    }

    #[test]
    fn metadata_fields_do_not_repeat_the_base_profile() {
        let md = |fields: &str| format!("{NOTES}\n[[metadata]]\nfields = [{fields}]\n");
        let ok = md(
            r#"{ key = "theme", label = "INSPIRE theme", kind = "choice", options = ["a"], filter = true }"#,
        );
        assert!(Manifest::from_toml(&ok).is_ok());
        for bad in [
            r#"{ key = "rndt_licence", label = "License", kind = "tags" }"#,
            r#"{ key = "abstract_text", label = "Abstract", kind = "text" }"#,
            r#"{ key = "extent", kind = "bbox" }"#,
            r#"{ key = "a", label = "Theme", kind = "tags" }, { key = "b", label = "theme", kind = "tags" }"#,
        ] {
            assert!(Manifest::from_toml(&md(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn translation_errors() {
        for bad in [
            ITALIAN.replace("[i18n.it]", "[i18n.IT]"),
            ITALIAN.replace("[i18n.it]", "[i18n.en]"),
            ITALIAN.replace("title = \"Titolo\"", "missing = \"Titolo\""),
            ITALIAN.replace("a = \"prima\"", "z = \"prima\""),
            ITALIAN.replace("options.tag", "options.title"),
            ITALIAN.replace("i18n.it.kpi.kpi_notes_by_tag", "i18n.it.kpi.kpi_other"),
            ITALIAN.replace("i18n.it.resources.notes", "i18n.it.resources.other"),
            format!("{ITALIAN}\nunknown = 1"),
        ] {
            assert!(Manifest::from_toml(&format!("{NOTES}{bad}")).is_err(), "{bad}");
        }
        let labels = NOTES
            .replace(r#"options = ["a", "b"] }"#, r#"options = ["a", "b"], option_labels = { c = "C" } }"#);
        assert!(Manifest::from_toml(&labels).is_err());
    }

    #[test]
    fn user_permissions() {
        let perms = r#"
            [[user_permissions]]
            key = "export"
            label = "Export"
            description = "PDF of what they can see"
            [[user_permissions]]
            key = "approve"
            label = "Approve"
            default = false
            [i18n.it.permissions.export]
            label = "Esportare"
        "#;
        let m = Manifest::from_toml(&format!("{NOTES}{perms}")).unwrap();
        assert_eq!(m.user_permissions.len(), 2);
        assert!(m.user_permissions[0].default && !m.user_permissions[1].default);
        let it = m.localized("it");
        assert_eq!(it.user_permissions[0].label, "Esportare");
        assert_eq!(it.user_permissions[0].description, "PDF of what they can see");
        for bad in [
            perms.replace("key = \"export\"", "key = \"use\""),
            perms.replace("key = \"approve\"", "key = \"export\""),
            perms.replace("key = \"export\"", "key = \"Export!\""),
            perms.replace("permissions.export]", "permissions.other]"),
        ] {
            assert!(Manifest::from_toml(&format!("{NOTES}{bad}")).is_err(), "{bad}");
        }
    }

    const REVIEW: &str = r#"
        id = "com.mosaikit.note-review"
        name = "Note review"
        version = "0.1.0"
        icon = "badge-check"
        [contribution]
        icon = "✔"
        label = "Note review"
        [extends]
        plugin = "com.mosaikit.notes"
        min_version = "0.4.0"
        [[extension.fields]]
        resource = "notes"
        key = "reviewed"
        label = "Reviewed"
        kind = "bool"
        [[extension.fields]]
        resource = "notes"
        key = "reviewer"
        label = "Reviewed by"
        kind = "text"
        [[extension.actions]]
        resource = "notes"
        key = "mark_reviewed"
        label = "Mark as reviewed"
        set = { reviewed = true, reviewer = "$user" }
        [[config]]
        key = "endpoint"
        label = "Address"
        kind = "text"
        default = "https://example.com"
        [[config]]
        key = "token"
        label = "Token"
        kind = "secret"
        [i18n.it]
        name = "Revisione delle note"
        extension = { fields = { reviewed = "Revisionata" }, actions = { mark_reviewed = "Segna come revisionata" } }
        config = { token = { label = "Chiave" } }
    "#;

    #[test]
    fn kinds_and_extensions() {
        let notes = Manifest::from_toml(NOTES).unwrap();
        assert_eq!(notes.effective_kind(), PluginKind::Service, "no [ui]: a service");
        let app = Manifest::from_toml(&format!("kind = \"app\"\n{NOTES}")).unwrap();
        assert_eq!(app.effective_kind(), PluginKind::App);
        let r = Manifest::from_toml(REVIEW).unwrap();
        assert_eq!(r.effective_kind(), PluginKind::Extension, "[extends] makes it an extension");
        assert_eq!(r.icon.as_deref(), Some("badge-check"));
        assert_eq!(r.extension.fields_of("notes").len(), 2);
        assert!(r.extension.fields_of("other").is_empty());
        let it = r.localized("it");
        assert_eq!(it.extension.fields[0].label, "Revisionata");
        assert_eq!(it.extension.fields[1].label, "Reviewed by");
        assert_eq!(it.extension.actions[0].label, "Segna come revisionata");
        assert_eq!(it.config[1].label, "Chiave");
        let json = serde_json::to_string(&r).unwrap();
        assert_eq!(serde_json::from_str::<Manifest>(&json).unwrap(), r);
        let plain = serde_json::to_string(&notes).unwrap();
        assert!(
            !plain.contains("\"extension\"") && !plain.contains("\"extends\""),
            "nothing new when absent"
        );
        for bad in [
            REVIEW.replace("icon = \"badge-check\"", "icon = \"Badge Check\""),
            REVIEW.replace("plugin = \"com.mosaikit.notes\"", "plugin = \"com.mosaikit.note-review\""),
            REVIEW.replace("min_version = \"0.4.0\"", "min_version = \"4\""),
            REVIEW.replace(
                "[extends]\n        plugin = \"com.mosaikit.notes\"\n        min_version = \"0.4.0\"",
                "",
            ),
            REVIEW.replace("set = { reviewed = true, reviewer = \"$user\" }", "set = { missing = true }"),
            REVIEW.replace("set = { reviewed = true, reviewer = \"$user\" }", "set = { reviewed = 3 }"),
            REVIEW.replace(
                "set = { reviewed = true, reviewer = \"$user\" }",
                "set = { reviewed = true }\n        command = \"x\"",
            ),
            REVIEW.replace("key = \"reviewer\"", "key = \"reviewed\""),
            REVIEW.replace("key = \"reviewer\"", "key = \"owner\""),
            REVIEW.replace("kind = \"secret\"", "kind = \"secret\"\n        default = \"x\""),
            REVIEW.replace("default = \"https://example.com\"", "default = 3"),
            REVIEW.replace("actions = { mark_reviewed", "actions = { other"),
            format!("kind = \"app\"\n{REVIEW}"),
        ] {
            assert!(Manifest::from_toml(&bad).is_err(), "{bad}");
        }
        // [extension] without being an extension
        let stray =
            format!("{NOTES}\n[[extension.fields]]\nresource = \"notes\"\nkey = \"x\"\nkind = \"text\"\n");
        assert!(Manifest::from_toml(&stray).is_err());
    }

    #[test]
    fn extension_tabs_and_hidden_fields() {
        let tabs = r#"
            [ui]
            entry = "index.html"
            [[extension.tabs]]
            resource = "notes"
            key = "review"
            label = "Review"
            icon = "clipboard-check"
            page = "tab.html"
            [[extension.fields]]
            resource = "notes"
            key = "history"
            label = "History"
            kind = "text"
            hidden = true
        "#;
        let src = REVIEW.replace("[i18n.it]", &format!("{tabs}\n[i18n.it]")).replace(
            "actions = { mark_reviewed = \"Segna come revisionata\" } }",
            "actions = { mark_reviewed = \"Segna come revisionata\" }, tabs = { review = \"Revisione\" } }",
        );
        let m = Manifest::from_toml(&src).unwrap();
        assert_eq!(m.extension.tabs.len(), 1);
        assert_eq!(m.extension.tabs[0].page.as_deref(), Some("tab.html"));
        assert_eq!(m.localized("it").extension.tabs[0].label, "Revisione");
        let fields = m.extension.fields_of("notes");
        assert!(fields.iter().find(|f| f.key == "history").unwrap().hidden, "a hidden field stays hidden");
        assert!(!fields.iter().find(|f| f.key == "reviewed").unwrap().hidden);
        let json = serde_json::to_string(&m).unwrap();
        assert_eq!(serde_json::from_str::<Manifest>(&json).unwrap(), m);
        // an extension with only a tab is not empty
        assert!(!ExtensionDecl { tabs: m.extension.tabs.clone(), ..Default::default() }.is_empty());
        for bad in [
            src.replace("key = \"review\"", "key = \"Review!\""),
            src.replace("label = \"Review\"", "label = \"\""),
            src.replace("icon = \"clipboard-check\"", "icon = \"Clipboard\""),
            src.replace("page = \"tab.html\"", "page = \"../notes/index.html\""),
            src.replace("page = \"tab.html\"", "page = \"tab.js\""),
            src.replace("[ui]\n            entry = \"index.html\"", ""),
            src.replace("tabs = { review", "tabs = { other"),
            src.replace(
                "page = \"tab.html\"",
                "page = \"tab.html\"\n[[extension.tabs]]\nresource = \"notes\"\nkey = \"review\"\nlabel = \"Again\"",
            ),
        ] {
            assert!(Manifest::from_toml(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn service_keys() {
        let keys = r#"
            [[service_keys]]
            id = "translator"
            label = "Translation service"
            description = "Translation of the notes"
            scopes = ["platform", "tenant"]
            [[service_keys]]
            id = "local-model"
            label = "Self-hosted model"
            address = true
            [i18n.it]
            service_keys = { translator = { label = "Servizio di traduzione" } }
        "#;
        let m = Manifest::from_toml(&format!("{NOTES}{keys}")).unwrap();
        assert_eq!(m.service_keys.len(), 2);
        assert_eq!(m.service_keys[0].scopes, vec![KeyScope::Platform, KeyScope::Tenant]);
        assert_eq!(m.service_keys[1].scopes.len(), 3, "everywhere by default");
        assert!(m.service_keys[1].address);
        let it = m.localized("it");
        assert_eq!(it.service_keys[0].label, "Servizio di traduzione");
        assert_eq!(
            it.service_keys[0].description, "Translation of the notes",
            "English where not translated"
        );
        let plain = serde_json::to_string(&Manifest::from_toml(NOTES).unwrap()).unwrap();
        assert!(!plain.contains("service_keys"), "nothing new when absent");
        for bad in [
            "[[service_keys]]
id = \"Bad Id\"
label = \"x\"
",
            "[[service_keys]]
id = \"a\"
label = \" \"
",
            "[[service_keys]]
id = \"a\"
label = \"x\"
[[service_keys]]
id = \"a\"
label = \"y\"
",
            "[[service_keys]]
id = \"a\"
label = \"x\"
scopes = []
",
            "[[service_keys]]
id = \"a\"
label = \"x\"
scopes = [\"tenant\", \"tenant\"]
",
            "[[service_keys]]
id = \"a\"
label = \"x\"
[i18n.it]
service_keys = { b = { label = \"y\" } }
",
        ] {
            assert!(Manifest::from_toml(&format!("{NOTES}{bad}")).is_err(), "{bad}");
        }
    }

    #[test]
    fn config_values() {
        let r = Manifest::from_toml(REVIEW).unwrap();
        let text = &r.config[0];
        assert_eq!(text.check(&serde_json::json!("x")), Some(serde_json::json!("x")));
        assert_eq!(text.check(&serde_json::json!(3)), None);
        let num = ConfigDecl { kind: ConfigKind::Number, ..text.clone() };
        assert_eq!(num.check(&serde_json::json!("2.5")), Some(serde_json::json!(2.5)));
        let choice = ConfigDecl { kind: ConfigKind::Choice, options: vec!["a".into()], ..text.clone() };
        assert_eq!(choice.check(&serde_json::json!("b")), None);
    }

    #[test]
    fn run_commands() {
        let with = |list: &str| {
            NOTES.replacen(
                "hooks = [\"notes\"]",
                &format!(
                    "hooks = [\"notes\"]
 run_commands = {list}"
                ),
                1,
            )
        };
        let m = Manifest::from_toml(&with("[\"node_run\", \"node_check\"]")).unwrap();
        assert_eq!(m.permissions.run_commands, ["node_run", "node_check"]);
        assert_eq!(serde_json::from_str::<Manifest>(&serde_json::to_string(&m).unwrap()).unwrap(), m);
        // nothing new in the JSON of a plugin that does not use them
        let plain = serde_json::to_string(&Manifest::from_toml(NOTES).unwrap()).unwrap();
        assert!(!plain.contains("run_commands"), "{plain}");
        for bad in ["[\"Bad Name\"]", "[\"a\", \"a\"]", "[\"\"]"] {
            let e = Manifest::from_toml(&with(bad)).unwrap_err().to_string();
            assert!(e.contains("run_commands"), "{bad}: {e}");
        }
    }

    #[test]
    fn assistant_tools() {
        let with = |extra: &str| {
            format!(
                "{NOTES}
{extra}"
            )
        };
        let ok = with(
            "[[assistant_tools]]
name = \"find\"
description = \"Finds notes\"
command = \"search\"
input_schema = { type = \"object\", properties = { q = { type = \"string\" } }, required = [\"q\"] }

[[assistant_tools]]
name = \"create\"
description = \"Creates a note\"
command = \"create_note\"
write = true

[assistant]
prompt = \"Notes are markdown.\"
",
        );
        let m = Manifest::from_toml(&ok).unwrap();
        assert_eq!(m.assistant_tools.len(), 2);
        assert!(!m.assistant_tools[0].write && m.assistant_tools[1].write);
        assert_eq!(m.assistant_tools[0].input_schema.as_ref().unwrap()["required"][0], "q");
        assert!(m.assistant_tools[1].input_schema.is_none());
        for (bad, what) in [
            (
                "name = \"Bad Name\"
description = \"x\"
command = \"c\"",
                "name",
            ),
            (
                "name = \"a\"
description = \"\"
command = \"c\"",
                "description",
            ),
            (
                "name = \"a\"
description = \"x\"
command = \"C!\"",
                "command",
            ),
            (
                "name = \"a\"
description = \"x\"
command = \"c\"
input_schema = { type = \"string\" }",
                "input_schema",
            ),
            (
                "name = \"a\"
description = \"x\"
command = \"c\"
extra = 1",
                "extra",
            ),
        ] {
            let e = Manifest::from_toml(&with(&format!(
                "[[assistant_tools]]
{bad}"
            )))
            .unwrap_err()
            .to_string();
            assert!(e.contains(what), "{bad}: {e}");
        }
        // a resource tool: the resource must exist, the action is needed, create and update always write
        let res = with("[[assistant_tools]]\nname = \"all\"\ndescription = \"Lists\"\nresource = \"notes\"\naction = \"list\"\n[[assistant_tools]]\nname = \"add\"\ndescription = \"Adds\"\nresource = \"notes\"\naction = \"create\"");
        let m = Manifest::from_toml(&res).unwrap();
        assert!(!m.assistant_tools[0].is_write() && m.assistant_tools[1].is_write());
        for bad in [
            "resource = \"nope\"\naction = \"list\"",
            "resource = \"notes\"",
            "action = \"list\"",
            "command = \"c\"\nresource = \"notes\"\naction = \"list\"",
            "resource = \"notes\"\naction = \"delete\"",
        ] {
            let e = Manifest::from_toml(&with(&format!(
                "[[assistant_tools]]\nname = \"a\"\ndescription = \"x\"\n{bad}"
            )));
            assert!(e.is_err(), "{bad}");
        }
        let dup = with(
            "[[assistant_tools]]
name = \"a\"
description = \"x\"
command = \"c\"
[[assistant_tools]]
name = \"a\"
description = \"y\"
command = \"d\"",
        );
        assert!(Manifest::from_toml(&dup).unwrap_err().to_string().contains("duplicate"));
    }

    #[test]
    fn schedules() {
        let with = |extra: &str| {
            let m = NOTES.replacen(
                "hooks = [\"notes\"]",
                "hooks = [\"notes\"]
 run_commands = [\"node_run\"]
 network = [\"https://svc:8080\"]",
                1,
            );
            format!(
                "{m}
[[service_keys]]
id = \"svc\"
label = \"Svc\"

[[schedules]]
name = \"nightly\"
command = \"node_run\"
target = \"https://svc:8080/run\"
{extra}"
            )
        };
        let m = Manifest::from_toml(&with(
            "service_key = \"svc\"
min_interval_minutes = 1
",
        ))
        .unwrap();
        assert_eq!(m.schedules.len(), 1);
        // the kernel floor wins over a smaller declared interval
        assert_eq!(m.schedules[0].min_interval(), 5);
        assert_eq!(m.schedules[0].per_tenant(), 10);
        assert_eq!(serde_json::from_str::<Manifest>(&serde_json::to_string(&m).unwrap()).unwrap(), m);
        let plain = serde_json::to_string(&Manifest::from_toml(NOTES).unwrap()).unwrap();
        assert!(!plain.contains("schedules"), "{plain}");
        for bad in [
            "service_key = \"nope\"
",
            "max_runtime_minutes = 61
",
            "max_per_tenant = 51
",
            "max_per_tenant = 0
",
            "color = 1
",
        ] {
            assert!(Manifest::from_toml(&with(bad)).is_err(), "{bad}");
        }
        let e =
            |from: &str, to: &str| Manifest::from_toml(&with("").replace(from, to)).unwrap_err().to_string();
        assert!(e("command = \"node_run\"", "command = \"other\"").contains("run_commands"));
        assert!(e("https://svc:8080/run", "https://other:8080/run").contains("permissions.network"));
        assert!(e("https://svc:8080/run", "ftp://svc:8080/run").contains("target"));
        assert!(e("https://svc:8080/run", "https://u@svc:8080/run").contains("target"));
        assert!(e("name = \"nightly\"", "name = \"Bad Name\"").contains("name"));
        let dup = format!(
            "{}
[[schedules]]
name = \"nightly\"
command = \"node_run\"
target = \"https://svc:8080\"
",
            with("")
        );
        assert!(Manifest::from_toml(&dup).unwrap_err().to_string().contains("duplicate"));
    }

    #[test]
    fn realtime_permission() {
        let with = |v: &str| {
            NOTES.replacen(
                "hooks = [\"notes\"]",
                &format!(
                    "hooks = [\"notes\"]
 realtime = {v}"
                ),
                1,
            )
        };
        assert!(Manifest::from_toml(&with("true")).unwrap().permissions.realtime);
        assert!(!Manifest::from_toml(&with("false")).unwrap().permissions.realtime);
        assert!(!Manifest::from_toml(NOTES).unwrap().permissions.realtime);
        assert!(Manifest::from_toml(&with("\"yes\"")).is_err());
        let on = Manifest::from_toml(&with("true")).unwrap();
        assert_eq!(serde_json::from_str::<Manifest>(&serde_json::to_string(&on).unwrap()).unwrap(), on);
        let plain = serde_json::to_string(&Manifest::from_toml(NOTES).unwrap()).unwrap();
        assert!(!plain.contains("realtime"), "{plain}");
    }

    #[test]
    fn media_permission() {
        let with = |v: &str| {
            NOTES.replacen(
                "hooks = [\"notes\"]",
                &format!(
                    "hooks = [\"notes\"]
 media = {v}"
                ),
                1,
            )
        };
        assert!(Manifest::from_toml(&with("true")).unwrap().permissions.media);
        assert!(!Manifest::from_toml(&with("false")).unwrap().permissions.media);
        assert!(!Manifest::from_toml(NOTES).unwrap().permissions.media);
        assert!(Manifest::from_toml(&with("\"yes\"")).is_err());
        let on = Manifest::from_toml(&with("true")).unwrap();
        assert_eq!(serde_json::from_str::<Manifest>(&serde_json::to_string(&on).unwrap()).unwrap(), on);
        let plain = serde_json::to_string(&Manifest::from_toml(NOTES).unwrap()).unwrap();
        assert!(!plain.contains("media"), "{plain}");
    }

    #[test]
    fn directory_permission() {
        let with = |v: &str| {
            NOTES.replacen(
                "hooks = [\"notes\"]",
                &format!(
                    "hooks = [\"notes\"]
 directory = {v}"
                ),
                1,
            )
        };
        assert!(Manifest::from_toml(&with("true")).unwrap().permissions.directory);
        assert!(!Manifest::from_toml(&with("false")).unwrap().permissions.directory);
        assert!(!Manifest::from_toml(NOTES).unwrap().permissions.directory);
        assert!(Manifest::from_toml(&with("\"yes\"")).is_err());
        let on = Manifest::from_toml(&with("true")).unwrap();
        assert_eq!(serde_json::from_str::<Manifest>(&serde_json::to_string(&on).unwrap()).unwrap(), on);
        let plain = serde_json::to_string(&Manifest::from_toml(NOTES).unwrap()).unwrap();
        assert!(!plain.contains("directory"), "{plain}");
    }

    #[test]
    fn a_public_command_that_writes_needs_a_visitor_table() {
        let ok = format!(
            "{NOTES}
[[tables]]
name = \"answers\"
insert_for = \"visitor\"
[[public_commands]]
name = \"answer\"
description = \"adds an answer\"
write = true
"
        );
        let m = Manifest::from_toml(&ok).unwrap();
        assert!(m.public_commands[0].write);
        assert_eq!(m.tables[0].insert_for, "visitor");
        assert_eq!(serde_json::from_str::<Manifest>(&serde_json::to_string(&m).unwrap()).unwrap(), m);
        // a command that does not write says nothing about it in the JSON
        let read = format!("{NOTES}\n[[public_commands]]\nname = \"r\"\ndescription = \"reads\"\n");
        assert!(!serde_json::to_string(&Manifest::from_toml(&read).unwrap()).unwrap().contains("\"write\""));
        // `write` without a table for visitors is refused, and so is any other value of insert_for
        let alone =
            format!("{NOTES}\n[[public_commands]]\nname = \"w\"\ndescription = \"x\"\nwrite = true\n");
        assert!(Manifest::from_toml(&alone).unwrap_err().to_string().contains("insert_for = \"visitor\""));
        let reader_only = format!("{NOTES}\n[[tables]]\nname = \"t\"\ninsert_for = \"reader\"\n[[public_commands]]\nname = \"w\"\ndescription = \"x\"\nwrite = true\n");
        assert!(Manifest::from_toml(&reader_only).is_err());
        let other = format!("{NOTES}\n[[tables]]\nname = \"t\"\ninsert_for = \"everybody\"\n");
        assert!(Manifest::from_toml(&other).unwrap_err().to_string().contains("reader"));
    }

    #[test]
    fn settings_of_the_tenant() {
        let cfg = |extra: &str| {
            format!(
                "{NOTES}
{extra}"
            )
        };
        let ok = cfg("[[user_permissions]]
key = \"curate\"
label = \"C\"
[[config]]
key = \"title\"
label = \"T\"
kind = \"text\"
scope = \"tenant\"
edit = \"curate\"
[[config]]
key = \"feed\"
label = \"F\"
kind = \"secret\"
scope = \"tenant\"
[[config]]
key = \"lvl\"
label = \"L\"
kind = \"text\"
[ui]
settings_page = \"settings\"
settings_edit = \"curate\"
");
        let m = Manifest::from_toml(&ok).unwrap();
        assert_eq!(m.config[0].scope, ConfigScope::Tenant);
        assert_eq!(m.config[2].scope, ConfigScope::Platform);
        assert_eq!(m.ui.as_ref().unwrap().settings_page.as_deref(), Some("settings"));
        // the platform scope says nothing in the JSON; the tenant one does
        let json = serde_json::to_string(&m).unwrap();
        assert_eq!(json.matches("\"scope\":\"tenant\"").count(), 2);
        assert!(!json.contains("\"platform\""));
        assert_eq!(serde_json::from_str::<Manifest>(&json).unwrap(), m);
        // `edit` needs the tenant scope and a declared permission; a tenant setting is never public
        let platform = cfg("[[user_permissions]]
key = \"curate\"
label = \"C\"
[[config]]
key = \"a\"
label = \"A\"
kind = \"text\"
edit = \"curate\"
");
        assert!(Manifest::from_toml(&platform).is_err());
        let unknown = cfg("[[config]]
key = \"a\"
label = \"A\"
kind = \"text\"
scope = \"tenant\"
edit = \"nope\"
");
        assert!(Manifest::from_toml(&unknown).is_err());
        let public = cfg("[[config]]
key = \"a\"
label = \"A\"
kind = \"text\"
scope = \"tenant\"
public = true
");
        assert!(Manifest::from_toml(&public).is_err());
        let page = cfg("[ui]
settings_edit = \"nope\"
");
        assert!(Manifest::from_toml(&page).is_err());
    }

    #[test]
    fn public_settings_and_commands() {
        let ok = format!(
            "{NOTES}
[[config]]
key = \"endpoint\"
label = \"A\"
kind = \"text\"
public = true
             [[public_commands]]
name = \"tile_ticket\"
description = \"A ticket\"
max_arg_bytes = 1024
"
        );
        let m = Manifest::from_toml(&ok).unwrap();
        assert!(m.config[0].public);
        assert_eq!(m.public_commands[0].name, "tile_ticket");
        // nothing new in the JSON of a plugin that does not use them
        let plain = serde_json::to_string(&Manifest::from_toml(NOTES).unwrap()).unwrap();
        assert!(!plain.contains("public"), "{plain}");
        assert_eq!(serde_json::from_str::<Manifest>(&serde_json::to_string(&m).unwrap()).unwrap(), m);
        for (bad, why) in [
            (
                "[[config]]
key = \"t\"
label = \"T\"
kind = \"secret\"
public = true
",
                "cannot be public",
            ),
            (
                "[[public_commands]]
name = \"Bad Name\"
description = \"x\"
",
                "invalid or duplicate",
            ),
            (
                "[[public_commands]]
name = \"a\"
description = \"x\"
[[public_commands]]
name = \"a\"
description = \"x\"
",
                "duplicate",
            ),
            (
                "[[public_commands]]
name = \"a\"
",
                "no description",
            ),
            (
                "[[public_commands]]
name = \"a\"
description = \"x\"
max_arg_bytes = 99999999
",
                "max_arg_bytes",
            ),
            (
                "[[public_commands]]
name = \"a\"
description = \"x\"
secret = true
",
                "unknown field",
            ),
        ] {
            let e = Manifest::from_toml(&format!(
                "{NOTES}
{bad}"
            ))
            .unwrap_err()
            .to_string();
            assert!(e.contains(why), "{bad}: {e}");
        }
    }

    #[test]
    fn plugin_id() {
        assert!(is_plugin_id("com.mosaikit.static-site"));
        assert!(!is_plugin_id("Com.X"));
        assert!(!is_plugin_id("single"));
        assert!(!is_plugin_id("a..b"));
    }

    const NAV: &str = r#"
        [ui]
        [[nav]]
        id = "all"
        label = "All notes"
        icon = "notebook"
        [[nav]]
        id = "mine"
        label = "Mine"
        place = "mine"
        [[nav]]
        id = "tags"
        label = "By tag"
        [[nav]]
        id = "tag_a"
        label = "Tag A"
        parent = "tags"
        permission = "use"
        [i18n.it]
        [i18n.it.nav]
        all = "Tutte le note"
    "#;

    #[test]
    fn navigation_tree() {
        let m = Manifest::from_toml(&format!("{NOTES}{NAV}")).unwrap();
        assert_eq!(m.nav.len(), 4);
        let tags = m.nav.iter().find(|n| n.id == "tags").unwrap();
        assert_eq!(tags.target(true), None, "a group without a place opens nothing");
        assert_eq!(m.nav[0].target(false).as_deref(), Some("all"), "a leaf opens its id");
        assert_eq!(m.localized("it").nav[0].label, "Tutte le note");
        for bad in [
            NAV.replace("parent = \"tags\"", "parent = \"missing\""),
            NAV.replace("id = \"mine\"", "id = \"all\""),
            NAV.replace("place = \"mine\"", "place = \"a/b\""),
            NAV.replace("permission = \"use\"", "permission = \"fly\""),
            NAV.replace("icon = \"notebook\"", "icon = \"Not An Icon\""),
            NAV.replace("all = \"Tutte le note\"", "nope = \"x\""),
            NAV.replace("[ui]", ""),
            format!(
                "{NAV}[[nav]]
id = \"deep\"
label = \"Deep\"
parent = \"tag_a\"
"
            ),
        ] {
            assert!(Manifest::from_toml(&format!("{NOTES}{bad}")).is_err(), "accepted: {bad}");
        }
    }

    #[test]
    fn a_layout_has_only_layout_files() {
        let layout = r#"
            id = "com.example.layout-wide"
            name = "Wide"
            version = "1.0.0"
            kind = "layout"
            [contribution]
            icon = "L"
            label = "Wide"
        "#;
        let m = Manifest::from_toml(layout).unwrap();
        assert_eq!(m.effective_kind(), PluginKind::Layout);
        assert!(
            Manifest::from_toml(&format!(
                "{layout}[ui]
"
            ))
            .is_err(),
            "no [ui]"
        );
        assert!(Manifest::from_toml(&format!(
            "{layout}[[resources]]
name = \"x\"
fields = [{{ key = \"a\", label = \"A\", kind = \"text\" }}]
"
        ))
        .is_err());
    }

    #[test]
    fn contributions_are_checked() {
        let with = |extra: &str| {
            format!(
                "{NOTES}
{extra}"
            )
        };
        let ok = Manifest::from_toml(&with(
            "[[contributes]]
point = \"a.b\"
id = \"x\"
label = \"X\"
data = { k = 1 }
",
        ))
        .unwrap();
        assert_eq!((ok.contributes[0].point.as_str(), ok.contributes[0].id.as_str()), ("a.b", "x"));
        for bad in [
            "[[contributes]]
point = \"A B\"
id = \"x\"
",
            "[[contributes]]
point = \"a\"
id = \"x\"
[[contributes]]
point = \"a\"
id = \"x\"
",
            "[[contributes]]
point = \"a\"
id = \"x\"
data = [1]
",
            "[[contributes]]
point = \"a\"
id = \"x\"
extra = 1
",
        ] {
            assert!(Manifest::from_toml(&with(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn run_targets_are_checked() {
        let with = |commands: &str, targets: &str| {
            NOTES.replacen(
                "hooks = [\"notes\"]",
                &format!(
                    "hooks = [\"notes\"]
 run_commands = {commands}
 run_targets = {targets}"
                ),
                1,
            )
        };
        let m = Manifest::from_toml(&with("[\"node_run\"]", "[\"com.example.widgets\"]")).unwrap();
        assert_eq!(m.permissions.run_targets, ["com.example.widgets"]);
        // without them the key is not written back
        let plain = toml::to_string(&Manifest::from_toml(NOTES).unwrap()).unwrap();
        assert!(!plain.contains("run_targets"), "{plain}");
        for (c, t) in [
            ("[]", "[\"com.example.widgets\"]"),
            ("[\"node_run\"]", "[\"Not An Id\"]"),
            ("[\"node_run\"]", "[\"com.example.widgets\", \"com.example.widgets\"]"),
            ("[\"node_run\"]", "[\"com.mosaikit.notes\"]"),
        ] {
            let e = Manifest::from_toml(&with(c, t)).unwrap_err().to_string();
            assert!(e.contains("run_targets"), "{c} {t}: {e}");
        }
        let many: Vec<String> = (0..17).map(|i| format!("\"com.t.p{i}\"")).collect();
        assert!(Manifest::from_toml(&with("[\"node_run\"]", &format!("[{}]", many.join(",")))).is_err());
    }

    #[test]
    fn same_origin_of_an_embed_is_off_unless_declared() {
        let with = |extra: &str| {
            Manifest::from_toml(&format!(
                "id = \"com.x.maps\"
name = \"M\"
version = \"0.1.0\"
[contribution]
icon = \"x\"
label = \"M\"
[permissions]
run_commands = [\"layers\"]
[[embeds]]
name = \"map\"
entry = \"embed.html\"
commands = [\"layers\"]
{extra}"
            ))
        };
        assert!(!with("").unwrap().embeds[0].same_origin, "default: opaque");
        assert!(with("same_origin = true").unwrap().embeds[0].same_origin);
        assert!(!with("same_origin = false").unwrap().embeds[0].same_origin);
        assert!(with("same_origin = \"yes\"").is_err(), "a boolean, nothing else");
    }

    #[test]
    fn embeds_are_checked() {
        let with = |extra: &str| {
            format!(
                "{}
{extra}",
                NOTES.replacen(
                    "[permissions]",
                    "[permissions]
run_commands = [\"layers\"]",
                    1
                )
            )
        };
        let ok = "[[embeds]]
name = \"map\"
entry = \"embed.html\"
contract = \"geo-embed/1\"
commands = [\"layers\"]
";
        let m = Manifest::from_toml(&with(ok)).unwrap();
        assert_eq!((m.embeds[0].name.as_str(), m.embeds[0].entry.as_str()), ("map", "embed.html"));
        for bad in [
            "[[embeds]]
name = \"map\"
entry = \"embed.js\"
commands = [\"layers\"]
",
            "[[embeds]]
name = \"map\"
entry = \"../x.html\"
commands = [\"layers\"]
",
            "[[embeds]]
name = \"map\"
entry = \"e.html\"
commands = []
",
            "[[embeds]]
name = \"map\"
entry = \"e.html\"
commands = [\"other\"]
",
            "[[embeds]]
name = \"map\"
entry = \"e.html\"
commands = [\"layers\"]
[[embeds]]
name = \"map\"
entry = \"f.html\"
commands = [\"layers\"]
",
        ] {
            assert!(Manifest::from_toml(&with(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_resource_type_may_keep_itself_off_the_home() {
        let with = |extra: &str| {
            Manifest::from_toml(&format!(
                "id = \"com.x.vault\"
name = \"V\"
version = \"0.1.0\"
public_read = true
[contribution]
icon = \"x\"
label = \"V\"
[[resources]]
name = \"note\"
fields = [{{ key = \"title\", label = \"Title\", kind = \"text\" }}]
[[resources]]
name = \"secret\"
{extra}
fields = [{{ key = \"title\", label = \"Title\", kind = \"text\" }}]"
            ))
            .unwrap()
        };
        let m = with("");
        assert!(m.resources.iter().all(|r| r.public_read && r.listable && r.publishable()), "default: yes");
        let m = with("public_read = false");
        assert!(m.resources[0].publishable());
        assert!(!m.resources[1].publishable(), "a type that is not public_read is not published");
        let m = with("listable = false");
        assert!(
            m.resources[1].public_read && !m.resources[1].publishable(),
            "nor a type that is not listable"
        );
    }
}
