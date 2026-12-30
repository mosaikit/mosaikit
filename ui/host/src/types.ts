import type { CustomTheme } from './app/theme.ts'

/** role in the tenant; Administrator belongs to the system (`User.is_system_admin`) */
export type Role = 'tenant_manager' | 'user'
export type Level = 'read' | 'write' | 'manage'

export interface User {
  user_id: string
  username: string
  display_name: string
  home_tenant_id: string
  home_tenant_slug: string
  is_system_admin: boolean
}

export interface Membership {
  tenant_id: string
  slug: string
  name: string
  role: Role
  is_home: boolean
  is_system: boolean
}

export interface Session {
  user: User
  csrf: string
  /** nobody is signed in: a visitor of a tenant that allows public access (read only, what is published) */
  anonymous?: boolean
  /** signs in through the identity provider of the home tenant: no local password (recent servers) */
  external?: boolean
  /** version of the picture of Account › Profile (null: the initials) */
  picture?: string | null
  memberships: Membership[]
  invitations: number
  plugin_origin: string
  /** URL of plugin UIs and contents, with the base path */
  plugin_url?: string
  public_origin: string
  dev: boolean
  /** the server runs the developer profile (banner and developer tools) */
  developer?: boolean
  /** top bar of the shell, decided by the Administrator (recent servers) */
  band?: ShellBand
  /** theme of the platform, chosen by the Administrator (recent servers) */
  theme?: string
  /** themes made with the theme editor (platform) and the themes tenants may use (null: every one) */
  themes?: CustomTheme[]
  themes_allowed?: string[] | null
  /** preferences that follow the person everywhere */
  me?: PersonPrefs
  /** settings in use for the home tenant of the person (the platform's for the Administrator) */
  config?: Config
}

/** Values in use of the settings on three levels, by key (`security.password_min`, `lang.enabled`...). */
export type Config = Record<string, unknown>

/** A setting on three levels (docs/refactoring-ui.md §5), as the server describes it. */
export interface Setting {
  key: string
  kind: 'managed' | 'limit' | 'custom'
  /** settings with a limit: how the tenant may only be stricter */
  rule?: 'min' | 'max' | 'subset'
  scope: 'both' | 'platform' | 'tenant'
  /** value of the platform (its own or the default) */
  platform: unknown
  /** value the tenant set (tenant view) */
  tenant?: unknown
  /** value in use */
  value: unknown
  source: 'default' | 'platform' | 'tenant'
  /** tenants may customize it */
  customizable: boolean
  /** the tenant cannot change it */
  locked: boolean
  /** without a value of its own the tenant uses the platform's (false: a default of the tenant) */
  inherits: boolean
}

/** A key of an outside service: never the value, only its last four characters (or the address). The
 *  services are the ones the installed plugins declare (`[[service_keys]]`). */
export interface ServiceKey {
  service: string
  label: string
  description: string
  /** names of the plugins that use the service */
  plugins: string[]
  /** false: no installed plugin declares the service any more; the key can only be removed */
  declared: boolean
  address: boolean
  set: boolean
  hint?: string
  shared: boolean
  updated_at?: string
  in_use: 'own' | 'tenant' | 'platform' | 'none'
}

/** The theme of a tenant: the one of the platform and, if any, the one chosen by the Tenant Manager. */
export interface ThemeChoice {
  platform: string
  tenant: string | null
  /** the one in use */
  preset: string
  /** the Administrator turned off "tenants may customize it" (recent servers) */
  locked?: boolean
}

/** Items of the top bar: when off, they show for nobody. */
export interface ShellBand {
  logo: boolean
  search: boolean
  lang: boolean
  help: boolean
  mode: boolean
}

export interface TenantSettings {
  public_links_enabled: boolean
  public_link_max_days: number
  managers_see_titles: boolean
  public_commands_enabled: boolean
  /** people who are not signed in may open the Home and what is published on it (read only) */
  public_access_enabled: boolean
  /** only the Tenant Managers publish on the Home */
  public_publish_managers_only: boolean
  /** the organization is listed on the sign-in page (when the product lists only those that chose it) */
  directory_listed: boolean
  /** who may create an account from the sign-in page: nobody, by request, or open (after confirming the address) */
  registration: 'off' | 'request' | 'open'
  /** with registration on: only these email domains (empty: any) */
  registration_domains: string[]
  /** publications on the Home are reviewed first */
  publication_review_required: boolean
  /** per kind (`<plugin id>/<kind>`): true asks for review, false publishes directly */
  publication_review_kinds: Record<string, boolean>
  /** the author of a request may decide it too */
  publication_review_self: boolean
}

export type PluginKind = 'app' | 'service' | 'extension' | 'layout' | 'language'

/** An entry of the navigation of an app (`[[nav]]` of its manifest). */
export interface NavEntry {
  id: string
  label: string
  icon?: string | null
  /** the place inside the app it opens (`msk.at`); absent with children: a group */
  place?: string | null
  parent?: string | null
  permission?: string | null
}

export interface PluginView {
  id: string
  name: string
  version: string
  /** emoji of the manifest, for older hosts */
  icon: string
  /** name of the icon of the shell (Lucide) declared by the manifest (recent servers) */
  icon_name?: string | null
  /** name of the illustrated icon (an image of `media/`) declared by the manifest (recent servers) */
  icon_image?: string | null
  /** recent servers */
  kind?: PluginKind
  /** for an extension: the plugin it extends (recent servers) */
  extends?: string | null
  label: string
  description: string
  has_ui: boolean
  /** where its UI is served: the address of the plugins, or its own host with a wildcard plugin_url (recent servers) */
  ui_url?: string
  dev: boolean
  permissions: { hooks: string[]; files: boolean; content: boolean; network: string[]; frame_src: string[]; calls?: string[]; script_eval?: boolean; files_read?: boolean; files_write?: boolean; resources_read?: string[]; contributions?: string[]; embeds?: string[]; run_commands?: string[]; run_targets?: string[]; directory?: boolean; realtime?: boolean; media?: boolean }
  /** the pages of an app in the navigation of the shell (recent servers) */
  nav?: NavEntry[]
  /** page that replaces the share dialog for the resources of the app: `<place>` or `<plugin id>/<place>` (recent servers) */
  share_page?: string
  /** page of the app shown as a section of the Tenant Manager's settings: a `<place>` of the app (recent servers) */
  settings_page?: string
  /** the app has settings of the tenant (`[[config]] scope = "tenant"`) (recent servers) */
  tenant_settings?: boolean
  /** the distribution hides the app from the sidebar (`[[plugin_labels]] hidden`); the app stays on (recent servers) */
  nav_hidden?: boolean
  /** the kinds of resource of the app, with the actions a share can carry (recent servers) */
  resources?: { name: string; label?: string; actions?: string[]; links?: ResourceLink[] }[]
}

/** A link of an app in the details panel of its items (`[[resources.links]]`, texts in the language of the person). */
export interface ResourceLink {
  key: string
  label: string
  /** place of the page of the app; `{id}` stands for the id of the item */
  route: string
  /** command of the app that answers `true` when the link is to be shown */
  condition?: string
  /** this link opens the item itself: the details panel shows it first, as «Open» */
  open?: boolean
}

/** A plugin available to a tenant, as its Tenant Manager sees it (or every plugin, for the Administrator). */
export interface TenantPlugin {
  id: string
  label: string
  description: string
  version: string
  kind: PluginKind
  icon: string | null
  has_ui: boolean
  available: boolean
  enabled: boolean
  on: boolean
  off: 'platform' | 'unavailable' | 'turned_off' | 'base' | null
  extends: string | null
  /** recent servers: the name of the plugin it extends */
  extends_label?: string | null
  extensions: string[]
}

/** A tenant in the Tenants tab of a plugin. */
export interface PluginTenant {
  tenant_id: string
  slug: string
  name: string
  status: string
  available: boolean
  own_choice: boolean | null
  enabled: boolean
  on: boolean
}

export interface ConfigDecl {
  key: string
  label: string
  description: string
  kind: 'text' | 'number' | 'bool' | 'choice' | 'secret'
  default?: unknown
  options?: string[]
}

export interface PluginConfig {
  decls: ConfigDecl[]
  values: Record<string, unknown>
  secrets: string[]
}

export interface UninstallImpact {
  items: number
  tenants: number
  extensions: string[]
}

/** What a restricted person may reach (Settings › Navigation › Restricted access). */
export interface TenantScope {
  app: string
  /** only this resource of the app, and what is inside it */
  resource?: string
}

export interface TenantContext {
  /** the caller is a visitor (not signed in) */
  anonymous?: boolean
  /** set when the person is limited to one app or one resource */
  scope?: TenantScope | null
  tenant: { id: string; slug: string; name: string; role: Role; settings: TenantSettings }
  plugins: PluginView[]
  prefs: { hidden?: string[] }
  /** what the person may do in each plugin: plugin id -> permission keys (recent servers) */
  perms?: Record<string, string[]>
  /** recent servers */
  theme?: ThemeChoice
  /** custom themes the tenant can see: its own and the allowed ones of the platform */
  themes?: CustomTheme[]
  /** settings in use in the tenant (recent servers) */
  config?: Config
  /** the layout in use in the tenant (recent servers) */
  layout?: string
}

export interface Principal {
  kind: 'user' | 'group'
  id: string
  name: string
  detail: string
  /** 'all': the group the platform keeps with every member of the tenant (shown with its own name) */
  builtin?: 'all'
}

export interface Grant {
  principal_type: 'user' | 'group'
  principal_id: string
  name: string
  detail: string
  level: Level
  granted_at: string
  builtin?: 'all'
  /** the actions of the share besides the level (declared by the plugin) */
  actions?: string[]
}

export interface ResourceMeta {
  id: string
  plugin_id: string
  kind: string
  title: string
  owner_id: string
  owner_name: string
  size_bytes: number
  my_level: Level | 'none'
  is_owner: boolean
  created_at: string
  updated_at: string
}

export interface LinkInfo {
  id: string
  created_at: string
  expires_at: string | null
  has_password: boolean
  view_count: number
  created_by: string | null
  active: boolean
  url?: string
}

export interface Member {
  user_id: string
  username: string
  display_name: string
  home_tenant: string
  is_guest: boolean
  role: Role
  /** status of the account (active, disabled) */
  status: string
  /** status of the membership (active, suspended) */
  membership: string
  /** permission profile (null: the default one of the tenant) */
  profile_id: string | null
  profile: string
  groups: string[]
  email: string | null
  last_sign_in_at: string | null
  joined_at: string
  owned_resources: number
}

/** A permission of a plugin: standard (enforced by the kernel) or declared by the manifest. */
export interface PermDecl {
  key: string
  label: string
  description: string
  default: boolean
  standard: boolean
}

export interface Profile {
  id: string
  name: string
  description: string
  is_default: boolean
  /** plugin id -> permission keys */
  perms: Record<string, string[]>
  members: number
  created_at: string
}

export interface PluginGrant {
  principal_type: 'user' | 'group'
  principal_id: string
  name: string
  detail: string
  perms: string[]
}

export interface PluginAccess {
  plugin_id: string
  label: string
  icon: string
  permissions: PermDecl[]
  profiles: Profile[]
  grants: PluginGrant[]
}

export interface PermSource {
  key: string
  label: string
  standard: boolean
  granted: boolean
  sources: { kind: 'manager' | 'profile' | 'group' | 'personal'; name: string }[]
}

export interface PluginPerms {
  plugin_id: string
  label: string
  icon: string
  perms: PermSource[]
}

export interface MemberDetail {
  member: Member
  permissions: PluginPerms[]
  home_here: boolean
}

export interface SessionInfo {
  id: string
  created_at: string
  last_seen: string
  expires_at: string
}

export interface EventInfo {
  ts: string
  action: string
  tenant: string | null
  plugin_id: string | null
  resource_id: string | null
  detail: Record<string, unknown>
}

export interface ResetLink {
  url: string
  expires_at: string
  emailed: boolean
}

export interface WhyNot {
  level: string
  title: string
  plugin_id: string
  steps: { code: string; ok: boolean; detail: string }[]
}

export interface GroupDetail {
  id: string
  name: string
  members: { user_id: string; username: string; display_name: string }[]
  shared: { resource_id: string; title: string; plugin_id: string; level: string }[]
  plugins: [string, string[]][]
  /** 'idp': a group of the identity provider, read-only */
  source?: 'mosaikit' | 'idp'
  /** 'all': «All members», kept by the platform: no edits, no list of people */
  builtin?: 'all'
}

export interface AccessRequest {
  id: string
  resource_id: string
  title: string
  plugin_id: string
  owner_id: string
  owner_name: string
  requester_id: string
  requester_name: string
  requester_username: string
  level: 'read' | 'write'
  message: string
  status: string
  created_at: string
  mine: boolean
}

export interface PersonTenant {
  tenant_id: string
  slug: string
  name: string
  role: Role
  status: string
  profile_id: string | null
  profile: string
  is_home: boolean
}

export interface PersonRow {
  user_id: string
  username: string
  display_name: string
  email: string | null
  home_tenant_id: string
  home_tenant: string
  is_admin: boolean
  status: string
  totp: boolean
  last_sign_in_at: string | null
  created_at: string
  tenants: PersonTenant[]
}

export interface Invitation {
  id: string
  tenant_slug: string
  tenant_name: string
  user_id: string
  user: string
  role: Role
  status: string
  invited_by: string | null
  created_at: string
  expires_at: string
}

export interface Group {
  id: string
  name: string
  members: { user_id: string; username: string; display_name: string }[]
  /** 'idp': a group of the identity provider, read-only (servers before 1.1 omit it) */
  source?: 'mosaikit' | 'idp'
  /** 'all': «All members», kept by the platform: no edits, no list of people */
  builtin?: 'all'
}

export interface ResourceRow {
  id: string
  plugin_id: string
  kind: string
  title: string
  owner_id: string
  owner_name: string
  owner_active: boolean
  size_bytes: number
  created_at: string
  updated_at: string
  shares: number
  public_links: number
}

export interface TenantInfo {
  id: string
  slug: string
  name: string
  status: 'active' | 'suspended'
  is_system: boolean
  members: number
  guests: number
  resources: number
  bytes: number
  created_at: string
  active_users_30d?: number
  shares?: number
  public_links?: number
  /** end of the trial period (recent servers) */
  trial_until?: string | null
  /** archived: suspended and kept as it is (recent servers) */
  archived_at?: string | null
}

/** What a tenant holds: for the confirmations of archive and deletion. */
export interface TenantImpact {
  slug: string
  name: string
  people: number
  guests: number
  groups: number
  items: number
  bytes: number
  public_links: number
  items_elsewhere: number
}

export interface ExportManifest {
  format: string
  version: number
  backend: string
  kernel: string
  exported_at: string
  tenant: { id: string; slug: string; name: string }
  plugins: Record<string, string>
  blobs: string
  counts: Record<string, number>
}

export interface ImportReport {
  tenant_id: string
  slug: string
  name: string
  rows: number
  files: number
  people_missing: number
  replaced: boolean
}

export interface BackupInfo {
  id: string
  started_at: string
  finished_at: string | null
  status: 'running' | 'ok' | 'failed'
  manual: boolean
  file: string
  size_bytes: number
  /** the dump of the whole database is inside */
  whole: boolean
  tenants: number
  /** the error of a failed backup, or the note of one without the database dump */
  error: string
  by: string | null
}

export interface BackupSettings {
  enabled: boolean
  hour: number
  keep: number
}

export interface Maintenance {
  on: boolean
  message: string
  planned_at: string | null
  planned_message: string
}

export interface ServiceState {
  key: string
  name: string
  state: 'ok' | 'degraded' | 'down' | 'off'
  version: string
  ms: number | null
  detail: string
  /** more for the side panel: [label, value], labels in English (translated by the shell) */
  facts?: [string, string][]
}

export interface MetricPoint {
  ts: string
  requests: number
  errors: number
  p50_ms: number
  p95_ms: number
  p99_ms: number
  sessions: number
  mail_pending: number
  db_ms: number
}

export interface TenantLoad {
  id: string
  slug: string
  name: string
  status: string
  archived: boolean
  requests_24h: number
  requests_1h: number
  people: number
  items: number
  bytes: number
  /** the quota nearest to its limit (none without limits) */
  nearest_quota: { metric: 'storage' | 'people' | 'items'; limit: number | null; used: number; percent: number | null } | null
}

export interface Capacity {
  disk_total: number
  disk_free: number
  database_bytes: number
  contents_bytes: number
  backups_bytes: number
  memory_total: number
  memory_available: number
  process_memory: number
}

export interface AlertSettings {
  disk_free_pct: number
  error_rate_pct: number
  mail_failed: number
  backup_failed: boolean
  service_down: boolean
  recipients: string[]
}

export interface AlertState {
  key: string
  active: boolean
  since: string | null
  detail: string
  notified_at: string | null
}

export interface ResourceStat {
  plugin_id: string
  plugin: string
  kind: string
  /** the ones in the trash included (they count toward the quotas until purged) */
  count: number
  bytes: number
  /** of which in the trash (recent servers) */
  trash_count?: number
  trash_bytes?: number
}

export interface PluginKpi {
  plugin_id: string
  plugin: string
  view: string
  label: string
  /** labels of the columns, in the language of the request (missing: the name of the column) */
  columns?: Record<string, string>
  rows: Record<string, unknown>[]
}

export interface TenantKpi {
  tenant: string
  core: {
    members: number
    guests: number
    groups: number
    resources: ResourceStat[]
    shares: number
    public_links: number
    link_views: number
    active_users_30d: number
    active_users_prev_30d?: number
    activity: { day: string; events: number; users: number; creates?: number }[]
  }
  plugins: PluginKpi[]
}

export interface GlobalKpi {
  tenants: TenantInfo[]
  resources: ResourceStat[]
  plugins: PluginKpi[]
  /** the snapshot the figures come from (computed every ten minutes, or now on request) */
  computed_at?: string
  took_ms?: number
}

/** An item of a tenant inside a backup, with its state in the tenant now. */
export interface BackupItem {
  id: string
  plugin_id: string
  kind: string
  title: string
  owner_name: string
  updated_at: string | null
  /** items under it (a folder), restored with it */
  children: number
  state: 'missing' | 'trash' | 'present'
}

export interface BackupItems {
  tenant: string
  exported_at: string
  total: number
  items: BackupItem[]
}

export interface ItemRestoreReport {
  id: string
  title: string
  mode: 'original' | 'copy' | 'replace'
  items: number
  files: number
  shares: number
}

export interface AdminPlugin extends PluginView {
  /** the pages it offers to other plugins (`[[embeds]]`); recent servers */
  embeds?: { name: string; entry: string; same_origin?: boolean }[]
  status: 'installed' | 'active' | 'blocked'
  sha256: string
  signed_by: string | null
  installed_at: string
  has_logic: boolean
  kpi: { view: string; label: string }[]
  /** recent servers */
  requires?: { database: string | null; extensions: string[] }
  user_permissions?: { key: string; label: string; description: string; default: boolean }[]
  /** commands any holder of a public link may run (recent servers) */
  public_commands?: { name: string; description: string; max_arg_bytes?: number; write?: boolean }[]
  /** range of Mosaikit versions it works with (`>=1.2, <2`; `*` = any) */
  requires_mosaikit?: string
  /** plugin API it was built for */
  api?: number
  extends_min?: string | null
  extension?: { fields: { resource: string; key: string; label: string; kind: string }[]; actions: { resource: string; key: string; label: string }[] }
  has_config?: boolean
  /** brochure (recent servers) */
  author?: string | null
  license?: string | null
  homepage?: string | null
  details?: string | null
  screenshots?: string[]
  /** for a layout: what the package contains (recent servers) */
  layout?: { decl: import('./app/layouts.ts').LayoutDecl; css_bytes: number; images: [string, string][]; class: string } | null
}

export interface CatalogItem {
  id: string
  name: string
  description: string
  icon: string
  latest: string
  installed: string | null
  update_available: boolean
  /** the latest version does not fit this Mosaikit (range or plugin API) */
  incompatible?: { reason: 'mosaikit' | 'api'; wanted: string; have: string } | null
  /** recent servers */
  kind?: PluginKind | null
  extends?: string | null
  notes?: { version: string; notes: string }[]
}

export interface Overview {
  role: Role
  me: {
    resources: ResourceStat[]
    shared_by_me: number
    shared_with_me: number
    public_links: number
    link_views: number
    recent_shares: { resource_id: string; plugin_id: string; plugin: string; title: string; owner: string; level: Level; granted_at: string }[]
    activity: { ts: string; action: string; plugin_id: string | null; plugin: string | null; title: string | null }[]
    /** the actions of the person for each of the last 35 days */
    days?: { day: string; events: number }[]
    /** «Pick up where you left off» and «Due soon» (recent servers) */
    pick_up?: HomeItem[]
    due?: HomeItem[]
  }
  tenant?: TenantKpi['core']
}

/** an item of the Home: last change (pick up) or due date (due soon) */
export interface HomeItem {
  resource_id: string
  plugin_id: string
  plugin: string
  title: string
  at: string
}

/** overview of the Administrator (`/api/admin/overview`) */
export interface SystemOverview {
  tenants: number
  active_tenants: number
  users: number
  administrators: number
  resources: number
  bytes: number
  plugins_installed: number
  plugins_active: number
  active_users_30d: number
}

export interface AdminUser {
  user_id: string
  username: string
  display_name: string
  email?: string | null
  status: string
  /** second factor registered */
  totp: boolean
  created_at: string
}

/** tenant of the sign-in page */
export interface LoginTenant {
  slug: string
  name: string
  /** self registration: nobody, by request, or open (recent servers) */
  registration?: 'off' | 'request' | 'open'
  /** sign-in method: username and password, or the identity provider of the tenant (OIDC) */
  auth: 'local' | 'oidc'
  /** text of the button of the identity provider ("" = the default one) */
  button?: string
  /** the roles come from the identity provider: not changed by hand (recent servers) */
  idp_roles?: boolean
  /** the tenant lets people in without signing in (public access) */
  public?: boolean
  /** theme in use for the tenant: its own or the one of the platform (recent servers) */
  theme?: string
  /** identity of the tenant on its sign-in page (recent servers) */
  logo_light?: boolean
  logo_dark?: boolean
  welcome?: string
  footer?: string
  privacy_url?: string
  legal_url?: string
  /** languages of the tenant and the default one ("auto": the one of the browser) */
  languages?: string[]
  language?: string
  /** "remember me" is allowed */
  remember?: boolean
}

/** answer of the administrator sign-in waiting for the second factor */
export interface PendingLogin {
  pending: 'totp' | 'totp_setup'
  csrf: string
}

export interface TotpSetup {
  secret: string
  uri: string
  qr_svg: string
}

/** An item of the trash (`/api/t/<t>/trash`). */
export interface TrashItem {
  id: string
  plugin_id: string
  kind: string
  /** empty when the policy of the tenant hides the titles from the manager */
  title: string
  owner_id: string
  owner_name: string
  deleted_at: string
  deleted_by: string | null
  deleted_by_name: string | null
  size_bytes: number
  purge_at: string
  /** inside another item of the trash: it comes back with that one */
  inside_deleted: boolean
}

export interface TrashList {
  items: TrashItem[]
  total: number
  next: string | null
  retention_days: number
}

/** An event of the Log. */
export interface LogEvent {
  id: number
  ts: string
  tenant_id: string | null
  tenant_slug: string | null
  tenant_name: string | null
  user_id: string | null
  username: string | null
  user_name: string | null
  plugin_id: string | null
  resource_id: string | null
  resource_title: string | null
  action: string
  detail: Record<string, unknown>
  ok: boolean
  ip: string | null
  agent: string | null
}

export interface LogPage {
  events: LogEvent[]
  next: number | null
}

/** An item I shared (Home › Shared by me). */
export interface SharedByMe {
  id: string
  plugin_id: string
  kind: string
  title: string
  with: string[]
  shares: number
  public_links: number
  updated_at: string
}

export interface Revoked {
  shares: number
  links: number
}

/* ── Quotas (docs/architecture.md, "Quotas and usage") ── */

export type QuotaMetric = 'storage' | 'people' | 'items'

/** a limit for each quota; null: no limit */
export interface QuotaLimits {
  storage: number | null
  people: number | null
  items: number | null
}

/** one quota of a tenant: of the platform or of the tenant, with its usage */
export interface QuotaRow {
  metric: QuotaMetric
  /** the quota of the platform for new tenants */
  platform: number | null
  /** the tenant has a quota of its own (set by the Administrator) */
  customized: boolean
  limit: number | null
  used: number
  percent: number | null
  /** days until the limit at the pace of the last 30 days */
  forecast_days: number | null
}

export interface TenantQuotas {
  tenant_id: string
  rows: QuotaRow[]
}

export interface PlatformQuotaRow {
  metric: QuotaMetric
  default: number | null
  capacity: number | null
  given: number
  unlimited: number
  used: number
  over: boolean
}

export interface PlatformQuotas {
  rows: PlatformQuotaRow[]
  tenants: {
    id: string
    slug: string
    name: string
    status: string
    limits: QuotaLimits
    own: QuotaMetric[]
    usage: Record<QuotaMetric, number>
  }[]
}

export interface QuotaDay {
  day: string
  storage: number
  people: number
  items: number
}

export interface QuotaConsumer {
  id: string
  name: string
  items: number
  bytes: number
}

export interface QuotaConsumers {
  people: QuotaConsumer[]
  groups: QuotaConsumer[]
  plugins: QuotaConsumer[]
}

export interface QuotaAlerts {
  at_80: boolean
  at_100: boolean
  forecast: boolean
  managers: boolean
  people: string[]
  groups: string[]
}

export interface MyUsage {
  storage: number
  items: number
  tenant: QuotaRow[]
}

/** Preferences of a person that follow them everywhere. */
export interface PersonPrefs {
  contrast: boolean
  tours_done: string[]
}

export type { CustomTheme }

/** Search of the shell: the items of one app. */
export interface SearchGroupResult {
  plugin_id: string
  label: string
  icon?: string | null
  count: number
  items: { id: string; kind: string; title: string; snippet: string; owner_name: string; updated_at: string }[]
}

/** An item of the Home catalog (what the caller sees: own, shared with them, published). */
export interface HomeCatalogItem {
  id: string
  plugin_id: string
  plugin: string
  icon: string
  /** name of the icon of the shell (Lucide) declared by the manifest; `icon` is the old emoji */
  icon_name?: string | null
  kind: string
  title: string
  owner_id: string
  owner: string
  size_bytes: number
  created_at: string
  updated_at: string
  level: 'read' | 'write' | 'manage'
  mine: boolean
  shared_with_me: boolean
  shared_by_me: boolean
  /** visible to everybody (it, or a folder above it, is published) */
  public: boolean
  /** published itself */
  published: boolean
  /** it has a picture of its own for the card (`GET resources/<id>/thumb`) */
  thumb?: boolean
  /** the `description` property of the item */
  description?: string
}

export interface HomeCatalogFacet {
  /** `attr:<field>` is a filter an app brings for its own items (the title is in `label`) */
  key: 'source' | 'plugin' | 'kind' | 'owner' | 'visibility' | `attr:${string}`
  label?: string
  /** how a filter of an app is shown: values (`choice`, `bool`, `tags`), a from-to range (`number`, `date`) or a box (`bbox`) */
  kind?: 'choice' | 'bool' | 'tags' | 'number' | 'date' | 'bbox' | 'text'
  /** the panel of the Home the filter belongs to */
  group?: string
  values: { value: string; label: string; count: number }[]
  /** smallest and largest value there are (`number`, `date`) */
  min?: string
  max?: string
  /** the box that holds every box there is: west, south, east, north (`bbox`) */
  extent?: [number, number, number, number]
}

export interface HomeCatalog {
  total: number
  all: number
  items: HomeCatalogItem[]
  facets: HomeCatalogFacet[]
}

/** An item published on the Home, for the Tenant Manager. */
export interface PublishedItem {
  resource_id: string
  plugin_id: string
  plugin: string
  kind: string
  title: string
  owner: string
  published_by: string | null
  published_at: string
  inside: number
}
