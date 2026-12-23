//! Kernel Mosaikit: domain-agnostic.
//!
//! It knows tenants, users, resources, permissions, public links, KPIs and plugins; every
//! domain lives in the plugins. Access to the data of the plugins always goes through a
//! transaction with the role of the plugin and the context of the user (RLS).
//! See `docs/architecture.md`.

pub mod access;
pub mod acl;
pub mod actions;
pub mod assistant;
pub mod blobs;
pub mod brand;
pub mod catalog;
pub mod comments;
pub mod config;
pub mod content;
pub mod cron;
pub mod crud;
pub mod devprofile;
pub mod embedded;
pub mod embeds;
mod error;
pub mod events;
pub mod feed;
pub mod files;
mod host;
pub mod identity;
pub mod kpi;
pub mod links;
pub mod log;
pub mod mail;
pub mod metadata;
pub mod navgroups;
pub mod notify;
pub mod oidc;
pub mod ops;
pub mod overview;
pub mod paging;
pub mod personal;
pub mod plugin_directory;
pub mod pluginlabels;
pub mod plugins;
pub mod product;
pub mod profiles;
pub mod providers;
pub mod public_home;
pub mod publication_review;
pub mod quotas;
pub mod realtime;
pub mod resource_list;
pub mod run_tickets;
pub mod schedule_worker;
pub mod schedules;
pub mod search;
pub mod secret;
pub mod seed;
pub mod svg;
pub mod tenancy;
pub mod tenant_pages;
pub mod testing;
pub mod totp;
pub mod transfer;
pub mod trash;
pub mod uploads;
mod util;
pub mod visibility;
pub mod webfetch;

use std::sync::Arc;

use mosaikit_db::{Ctx, Db};
use serde::Serialize;
use tokio::sync::{broadcast, Semaphore};
use uuid::Uuid;

pub use config::Config;
pub use error::{Error, Kind, Result};

pub const KERNEL_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Authenticated user (from the session).
#[derive(Debug, Clone, Serialize)]
pub struct SessionUser {
    pub user_id: Uuid,
    pub username: String,
    pub display_name: String,
    pub home_tenant_id: Uuid,
    pub home_tenant_slug: String,
    pub is_system_admin: bool,
    #[serde(skip)]
    pub csrf: String,
    #[serde(skip)]
    pub token_hash: Vec<u8>,
}

/// Role in a tenant. The third role, Administrator, belongs to the system
/// (`SessionUser::is_system_admin`) and does not depend on the tenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Tenant Manager: members, groups, settings, KPIs and reassignment of the resources of the tenant
    TenantManager,
    /// User: their own resources and the ones shared with them
    User,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::TenantManager => "tenant_manager",
            Role::User => "user",
        }
    }
    pub fn parse(s: &str) -> Result<Role> {
        match s {
            "tenant_manager" => Ok(Role::TenantManager),
            "user" => Ok(Role::User),
            _ => Err(Error::bad(format!("invalid role: {s} (tenant_manager or user)"))),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Role::TenantManager => "Tenant Manager",
            Role::User => "User",
        }
    }
}

/// Policy of a tenant.
#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq)]
pub struct TenantSettings {
    #[serde(default = "yes")]
    pub public_links_enabled: bool,
    /// maximum lifetime of public links in days (0 = permanent links, no limit; the default)
    #[serde(default = "d_link_days")]
    pub public_link_max_days: u32,
    #[serde(default = "yes")]
    pub managers_see_titles: bool,
    /// The page of a public link may run the public commands of its plugin (`[[public_commands]]`).
    /// Off by default: an anonymous visitor can make the plugin spend an outside paid key.
    #[serde(default)]
    pub public_commands_enabled: bool,
    /// People who are not signed in may open the Home and the items published on it, read only (§ public
    /// access). Off by default: off, published items stay marked but nobody outside their owners' shares sees them.
    #[serde(default)]
    pub public_access_enabled: bool,
    /// Only the Tenant Managers may publish on the Home (otherwise anyone with the manage level on the item).
    #[serde(default)]
    pub public_publish_managers_only: bool,
    /// Publishing on the Home needs the decision of a reviewer (a Tenant Manager or a person or group that holds
    /// the permission to review publications). Off by default.
    #[serde(default)]
    pub publication_review_required: bool,
    /// Per kind (`plugin_id/kind`) override of `publication_review_required`: `true` asks for review, `false`
    /// publishes directly.
    #[serde(default)]
    pub publication_review_kinds: std::collections::BTreeMap<String, bool>,
    /// The author of a request may decide it too (off by default: four eyes).
    #[serde(default)]
    pub publication_review_self: bool,
    /// The organization is listed on the sign-in page and in the tenant picker when the product lists only the
    /// tenants that chose it (`[brand] tenant_directory = "opt_in"`).
    #[serde(default)]
    pub directory_listed: bool,
    /// Self registration on the sign-in page: `off` (default), `request` (a Tenant Manager approves each request) or `open`
    /// (the person confirms the email address and is in). Both need the platform to send email.
    #[serde(default = "d_registration")]
    pub registration: String,
    /// With registration on: only addresses of these domains may ask (empty: any).
    #[serde(default)]
    pub registration_domains: Vec<String>,
}

fn d_registration() -> String {
    "off".into()
}

fn yes() -> bool {
    true
}
fn d_link_days() -> u32 {
    0
}

impl Default for TenantSettings {
    fn default() -> TenantSettings {
        serde_json::from_str("{}").expect("default settings")
    }
}

/// Active tenant of the request, with the role of the user.
#[derive(Debug, Clone, Serialize)]
pub struct TenantCtx {
    pub tenant_id: Uuid,
    pub slug: String,
    pub name: String,
    pub role: Role,
    pub settings: TenantSettings,
    /// set when the person is limited to one app or one resource (Settings › Navigation, `tenancy::shellscope`)
    pub scope: Option<tenancy::shellscope::ShellScope>,
}

/// Who runs an operation in the active tenant.
#[derive(Debug, Clone)]
pub struct Caller {
    pub user: SessionUser,
    pub tenant: TenantCtx,
    /// set when the call is made on behalf of a run ticket (see [`run_tickets`]), never by a session
    pub run: Option<RunCall>,
    /// A person who is not signed in, in a tenant that allows public access (`tenancy::anonymous`): the user is
    /// a placeholder (the nil id) and the database context has no user, so it reads only what is published.
    pub anon: bool,
}

/// What a run ticket adds to the caller of a command: the run it belongs to and the resources it is
/// limited to. The database enforces the resources (`Ctx::scope`).
#[derive(Debug, Clone)]
pub struct RunCall {
    pub ticket: Uuid,
    pub run_ref: String,
    pub resources: Option<Vec<Uuid>>,
    /// the schedule (`core.schedules`) that minted the ticket, with its name: the command can tell
    /// a scheduled run (`ctx.on_behalf.schedule`)
    pub scheduled_by: Option<Uuid>,
    pub schedule_name: Option<String>,
}

impl Caller {
    pub fn ctx(&self) -> Ctx {
        let mut c = Ctx::user(self.user.user_id, self.tenant.tenant_id);
        if self.anon {
            c.user = None;
        }
        c.scope = self.run.as_ref().and_then(|r| r.resources.clone());
        // a person limited to a resource reaches nothing outside it (and what is inside it)
        if let Some(rid) = self.tenant.scope.as_ref().and_then(|s| s.resource) {
            c.scope = Some(match c.scope.take() {
                Some(run) => run.into_iter().filter(|r| *r == rid).collect(),
                None => vec![rid],
            });
        }
        c
    }
    pub fn is_manager(&self) -> bool {
        self.tenant.role == Role::TenantManager
    }
    pub fn require_manager(&self) -> Result<()> {
        if self.is_manager() {
            Ok(())
        } else {
            Err(Error::forbidden("operation reserved to the Tenant Manager"))
        }
    }
}

/// Notifications for the UI in development mode (hot reload).
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DevEvent {
    PluginChanged {
        id: String,
        what: String,
    },
    /// `migration_changed`: the error is a changed migration (the developer profile offers to run them again)
    PluginError {
        id: String,
        error: String,
        migration_changed: bool,
    },
}

pub struct Kernel {
    pub cfg: Config,
    pub db: Db,
    pub plugins: plugins::Plugins,
    pub engine: Arc<mosaikit_runtime::Engine>,
    pub blobs: blobs::Blobs,
    /// brand of the product (name, logo, colours)
    pub brand: brand::Brand,
    /// groups of the navigation declared by the distribution (validated; may be empty)
    pub nav_groups: Vec<navgroups::NavGroup>,
    /// what the distribution sets beyond the brand: defaults, locked settings, first start, extensions
    pub product: product::ProductPolicy,
    pub(crate) trusted: mosaikit_mskp::TrustedKeys,
    pub(crate) limiter: identity::LoginLimiter,
    pub(crate) argon: Arc<Semaphore>,
    pub http: reqwest::Client,
    pub dev_events: broadcast::Sender<DevEvent>,
    /// live events of the notifications, for the open sessions (`/api/me/stream`)
    pub live: broadcast::Sender<notify::Live>,
    /// real-time channels of the plugins (`realtime`, docs/realtime-design.md)
    pub rt: realtime::Hub,
    /// notifications sent by the plugins in the last minute, per person and plugin
    pub(crate) notify_rate:
        std::sync::Mutex<std::collections::HashMap<(Uuid, String), Vec<std::time::Instant>>>,
    /// secret for signed cookies (unlocking password-protected links)
    pub(crate) cookie_secret: Vec<u8>,
    /// encryption of the keys of outside services
    pub(crate) secrets: secret::SecretBox,
    /// discovery documents and keys of the identity providers (OIDC)
    pub(crate) oidc: oidc::Cache,
    /// metrics, maintenance mode, backups and the state of the background work
    pub ops: ops::Ops,
    embedded: tokio::sync::Mutex<Option<embedded::EmbeddedPg>>,
    /// reference to itself (calls between plugins from the WASM logic)
    me: std::sync::OnceLock<std::sync::Weak<Kernel>>,
}

impl Kernel {
    /// Full start: database (or embedded PostgreSQL), bootstrap, plugins.
    pub async fn start(cfg: Config) -> Result<Arc<Kernel>> {
        Kernel::start_with_progress(cfg, &|_| {}).await
    }

    /// Like `start`, reporting the phases of the start (e.g. to the desktop splash window).
    pub async fn start_with_progress(
        mut cfg: Config,
        progress: &(dyn Fn(&str) + Send + Sync),
    ) -> Result<Arc<Kernel>> {
        cfg.derive()?;
        // the policy of the product first: a base outside its range, or a wrong entry, stops the start
        // before anything is opened
        let product = product::ProductPolicy::load(&cfg)?;
        std::fs::create_dir_all(&cfg.data_dir)?;
        let mut embedded = None;
        let max = cfg.database.max_connections.max(2);
        progress("Preparing the database");
        let db = if cfg.backend() == config::Backend::Sqlite {
            let file = cfg.sqlite_file();
            tracing::info!("database SQLite: {}", file.display());
            Db::open_sqlite(&file, max).await?
        } else {
            let url = if cfg.database.embedded {
                progress("Starting PostgreSQL");
                let pg = embedded::EmbeddedPg::start(&cfg).await?;
                progress("Preparing the database");
                let url = pg.url.clone();
                embedded = Some(pg);
                url
            } else {
                cfg.database.url.clone().ok_or_else(|| Error::bad("database.url mancante"))?
            };
            Db::connect(&url, max).await?
        };
        mosaikit_db::query(
            "insert into core.secrets (name, value) values ('cookie', $1) on conflict do nothing",
        )
        .bind(rand::random::<[u8; 32]>().to_vec())
        .execute(&db)
        .await?;
        let cookie_secret: Vec<u8> =
            mosaikit_db::query_scalar("select value from core.secrets where name = 'cookie'")
                .fetch_one(&db)
                .await?;
        let missing =
            product::missing_extensions(&db, cfg.backend() == config::Backend::Postgres, &product.extensions)
                .await?;
        if !missing.is_empty() {
            return Err(Error::bad(product::missing_message(&missing)).with_code("product_extensions"));
        }
        if product.name.is_some() || product.about.licence.is_some() {
            tracing::info!(
                "{} {} on Mosaikit {}{}",
                product.name.as_deref().unwrap_or("product"),
                product.version.as_deref().unwrap_or(""),
                product::BASE_VERSION,
                product.about.licence.as_deref().map(|l| format!(" (licence: {l})")).unwrap_or_default()
            );
        }
        let secrets = secret::SecretBox::load(&cfg)?;
        let brand = match &cfg.brand {
            Some(dir) => brand::Brand::load(dir)?,
            None => brand::Brand::default(),
        };
        let nav_groups = seed::nav_groups(&cfg);
        let plugin_labels = seed::plugin_labels(&cfg);
        let trusted = mosaikit_mskp::TrustedKeys::from_b64(&cfg.trusted_keys)?;
        let (dev_events, _) = broadcast::channel(64);
        let (live, _) = broadcast::channel(256);
        let kernel = Arc::new(Kernel {
            blobs: blobs::Blobs::new(cfg.data_dir.join("blobs")),
            brand,
            nav_groups,
            product,
            plugins: plugins::Plugins::with_labels(plugin_labels.clone()),
            engine: Arc::new(mosaikit_runtime::Engine::new(mosaikit_runtime::Limits::default())),
            trusted,
            limiter: identity::LoginLimiter::default(),
            argon: Arc::new(Semaphore::new(4)),
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(20))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .map_err(|e| Error::internal(e.to_string()))?,
            dev_events,
            live,
            rt: realtime::Hub::default(),
            notify_rate: std::sync::Mutex::new(std::collections::HashMap::new()),
            cookie_secret,
            secrets,
            oidc: oidc::Cache::default(),
            ops: ops::Ops::default(),
            embedded: tokio::sync::Mutex::new(embedded),
            me: std::sync::OnceLock::new(),
            cfg,
            db,
        });
        let _ = kernel.me.set(Arc::downgrade(&kernel));
        identity::bootstrap(&kernel).await?;
        progress("Loading the plugins");
        plugins::load_installed(&kernel).await?;
        if kernel.cfg.dev.enabled {
            plugins::dev::load_all(&kernel).await;
            plugins::dev::watch(kernel.clone());
        }
        if kernel.cfg.preinstall {
            progress("Installing the plugins");
            plugins::registry::preinstall(&kernel).await?;
        }
        if kernel.cfg.developer_profile {
            Box::pin(devprofile::seed(&kernel)).await?;
            devprofile::announce(&kernel);
        }
        seed::apply(&kernel).await?;
        for g in &kernel.nav_groups {
            for p in g.plugins.iter().filter(|p| kernel.plugins.get(p).is_none()) {
                tracing::warn!(
                    "nav_groups: plugin {p} of the group \"{}\" is not installed, it is not shown",
                    g.id
                );
            }
        }
        blobs::gc(&kernel).await;
        if !kernel.cfg.no_background {
            mail::spawn_worker(&kernel);
            ops::spawn_worker(&kernel);
            schedule_worker::spawn_worker(&kernel);
            feed::spawn_worker(&kernel);
        }
        Ok(kernel)
    }

    pub(crate) fn arc(&self) -> Option<Arc<Kernel>> {
        self.me.get().and_then(std::sync::Weak::upgrade)
    }

    /// Address of the PostgreSQL database (configured or embedded), for pg_dump.
    pub(crate) async fn database_url(&self) -> Option<String> {
        if let Some(pg) = self.embedded.lock().await.as_ref() {
            return Some(pg.url.clone());
        }
        self.cfg.database.url.clone()
    }

    /// Stops the embedded PostgreSQL (if any).
    pub async fn shutdown(&self) {
        self.db.close().await;
        if let Some(pg) = self.embedded.lock().await.take() {
            pg.stop();
        }
    }

    pub(crate) fn emit(&self, e: DevEvent) {
        let _ = self.dev_events.send(e);
    }
}
