import { Bridge, BridgeError } from './bridge.ts'
import { API_VERSION, checkHostApi } from './version.ts'
import { translate, type Vars } from './text.ts'
import { setBusy, withBusy } from './busy.ts'
import { forwardActivity, makePresence, type PresenceApi } from './presence.ts'
import { newUuid } from './uuid.ts'
import type { AssistantApi, AssistantChatOptions, AssistantChatResult, AssistantModels, AssistantMessage, AssistantStreamEvent, AssistantSettings, AssistantStatus, AssistantTool, AssistantToken, RealtimeEvent, RealtimeMessage, RealtimePerson, RealtimeStatus, BandApi, BandState, DirectoryApi, EmbedsApi, Schedule, SchedulesApi, DirectorySearch, ExtensionView, FileEntry, Hello, HostEventName, ListResult, Listing, Notify, NotificationRef, SettingsChange, SettingsView, PublicLinkState, ListingState, PublicResource, Rect, ResourceMeta, Row, SiteInfo, TabInfo, Unzipped, UploadProgress, FolderSuggestion, FileInfo, FileTicket, UiContext, Values, WebProbe, SharePreselect, SharePrincipal, PickPrincipalsOptions, ShareList, PickResourceOptions, ProvidedResource, ResourceProviderInfo, ResourceRef, ResourceUse } from './protocol.ts'

/** The extensions of the plugin on a resource (fields and actions other plugins add to its items). */
export interface ExtensionsClient {
  /** the extensions on in the tenant that the person may use (empty with an older host) */
  list(): Promise<ExtensionView[]>
  /** item id -> extension id -> values, for the items the person can see */
  values(ids: string[]): Promise<Record<string, Record<string, Values>>>
  /** changes the values of an extension on an item (the person must be able to edit it) */
  set(id: string, extension: string, values: Values): Promise<Values>
  /** runs an action of an extension on an item; returns the new values of the extension */
  action(id: string, extension: string, action: string): Promise<Values>
  /** Shows the tab `tab` of `extension` for the item `id` over `el`: the host draws the page of the
   *  extension in a frame of its own, placed and sized on `el` (which this keeps in step). Returns the
   *  function that closes it. */
  mountTab(el: HTMLElement, id: string, extension: string, tab: string): () => void
}

/** In a page of an extension opened as a tab: the item it is shown for, and its values. */
export interface TabClient {
  /** the item of the extended plugin, as the person sees it */
  item(): Promise<Row>
  /** the values of this extension on the item */
  values(): Promise<Values>
  /** changes some values of this extension on the item (the person must be able to edit it) */
  set(values: Values): Promise<Values>
  /** runs an action of this extension on the item */
  action(action: string): Promise<Values>
  /** asks the host for this height (the tab grows with its content: see `autoResize`) */
  resize(height: number): Promise<void>
  /** keeps the height of the tab equal to the height of `el` (default: the body); returns the stop */
  autoResize(el?: HTMLElement): () => void
}

function rectOf(el: HTMLElement): Rect {
  const r = el.getBoundingClientRect()
  return { top: Math.round(r.top), left: Math.round(r.left), width: Math.round(r.width), height: Math.round(r.height) }
}

/** Base side of a tab: asks the host to open it and keeps its frame on `el` (position, size, visibility). */
function mountTab(b: Bridge, el: HTMLElement, resource: string, id: string, extension: string, tab: string): () => void {
  let closed = false
  let handle: string | null = null
  let last = ''
  let frame = 0
  const place = () => {
    if (closed) return
    frame = requestAnimationFrame(place)
    if (!handle) return
    const rect = rectOf(el)
    const visible = el.isConnected && el.getClientRects().length > 0
    const key = `${rect.top},${rect.left},${rect.width},${rect.height},${visible}`
    if (key === last) return
    last = key
    void b.call('ext.tab.place', { handle, rect, visible }).catch(() => {})
  }
  const off = b.onEvent((event, data) => {
    const d = data as { handle?: string; height?: number }
    if (event === 'ext.tab.height' && d?.handle === handle && typeof d.height === 'number') {
      el.style.height = `${Math.min(Math.max(Math.round(d.height), 80), 4000)}px`
    }
  })
  void b
    .call<{ handle: string }>('ext.tab.open', { resource, id, extension, tab, rect: rectOf(el) })
    .then((r) => {
      if (closed) {
        void b.call('ext.tab.close', { handle: r.handle }).catch(() => {})
        return
      }
      handle = r.handle
    })
    .catch((e) => {
      el.textContent = e instanceof Error ? e.message : String(e)
    })
  frame = requestAnimationFrame(place)
  return () => {
    closed = true
    cancelAnimationFrame(frame)
    off()
    if (handle) void b.call('ext.tab.close', { handle }).catch(() => {})
  }
}

export interface CrudClient {
  /** the rows, the latest changed first: all of them (up to 5,000), or a page with `limit` (the next with
   *  `cursor`, the `next` of the previous page). `sort` (a declared field that is not hidden, or `created_at`,
   *  `updated_at`, `owner_name`) and `dir` (`asc` by default, or `desc`) sort the WHOLE list, not the page: with `limit`
   *  the pages follow that order. A field that cannot be sorted is a 400 (`sort_unknown`). */
  list(opts?: { filter?: string; parent?: string; limit?: number; cursor?: string; sort?: string; dir?: 'asc' | 'desc' }): Promise<ListResult>
  get(id: string): Promise<Row>
  create(values: Values, parent?: string): Promise<Row>
  update(id: string, values: Values): Promise<Row>
  remove(id: string): Promise<void>
}

/** API of a plugin UI. Every call goes through the host, which limits it to the plugin. */
export class Msk {
  /** the plugin API the host speaks (the handshake already checked that this plugin can use it) */
  readonly api: number
  readonly isPublic: boolean
  readonly user: Hello['user']
  readonly tenant: Hello['tenant']
  readonly plugin: Hello['plugin']
  readonly publicResource: PublicResource | undefined
  /** current language, theme and mode of the host (updated at every `context` event) */
  context: UiContext | undefined
  /** the place the page was opened at, from a notification of the plugin (see `notify`) */
  readonly at: string | undefined
  /** permissions of the person in the plugin (older hosts: undefined, everything allowed) */
  readonly perms: string[] | undefined
  /** in a page of an extension opened as a tab of an item: where (otherwise undefined) */
  readonly tab: TabInfo | undefined

  constructor(
    readonly bridge: Bridge,
    hello: Hello,
  ) {
    this.api = checkHostApi(hello.api)
    this.presence = makePresence(bridge, hello.presence === true && !hello.public)
    if (this.presence.supported) forwardActivity(bridge)
    this.isPublic = !!hello.public
    this.user = hello.user
    this.tenant = hello.tenant
    this.plugin = hello.plugin
    this.publicResource = hello.resource
    this.context = hello.context
    this.at = hello.at
    this.perms = hello.perms
    this.tab = hello.tab
  }

  /** In a page opened as a tab of an item (`msk.tab`): the item and the values of the extension on it. */
  tabClient(): TabClient {
    if (!this.tab) throw new BridgeError('this page is not open as the tab of an item')
    const b = this.bridge
    const resize = async (height: number) => {
      await b.call('tab.resize', { height: Math.round(height) })
    }
    return {
      item: () => b.call<Row>('tab.item'),
      values: () => b.call<Values>('tab.values'),
      set: async (values) => (await b.call<{ values: Values }>('tab.set', { values })).values,
      action: async (action) => (await b.call<{ values: Values }>('tab.action', { action })).values,
      resize,
      autoResize: (el = document.body) => {
        let last = 0
        const send = () => {
          const h = Math.ceil(el.scrollHeight)
          if (h !== last) {
            last = h
            void resize(h).catch(() => {})
          }
        }
        const ro = new ResizeObserver(send)
        ro.observe(el)
        send()
        return () => ro.disconnect()
      },
    }
  }

  /** The person has the permission `key` in the plugin (to hide what they may not do; the kernel and the
   *  logic of the plugin enforce it anyway). With an older host, true. */
  can(key: string): boolean {
    return this.perms ? this.perms.includes(key) : true
  }

  private own: Record<string, Record<string, string>> = {}

  /**
   * The text in the language of the host. The key is the English phrase; `{name}` is replaced by `vars.name`. The
   * translation comes from the language plugin (`lang/ui/<plugin id>.json`, passed in the `context`), then from the
   * tables given to `ownTexts`; without one, the English phrase. Safe with an older host: the phrase itself.
   */
  t(phrase: string, vars?: Vars): string {
    const lang = this.context?.lang ?? 'en'
    return translate(phrase, vars, this.context?.texts, this.own[lang])
  }

  /** The translations the plugin carries itself, by language code (`{ it: { Upload: 'Carica' } }`): used by `t` when no
   *  language plugin has the phrase. Lets a plugin keep its own `it` while the other languages come from plugins. */
  ownTexts(tables: Record<string, Record<string, string>>) {
    this.own = tables
  }

  /** Tells when the host changes language, theme or mode (already applied to `<html>`). */
  onContext(fn: (ctx: UiContext) => void) {
    return this.bridge.onEvent((event, data) => {
      if (event === 'context') fn(data as UiContext)
    })
  }

  /**
   * Tells when the person clicks again, in the sidebar, the entry of the page that is already open. A plugin with a list page
   * and a detail page goes back to its list. (A page that declares a back button with `msk.band` needs no code: the shell
   * presses it.) Returns the function that stops listening.
   */
  onNavReselect(fn: () => void) {
    return this.bridge.onEvent((event) => {
      if (event === 'nav.reselect') fn()
    })
  }

  /**
   * Real-time channels (needs `[permissions] realtime = true`): ephemeral messages and presence between the people who may see a
   * resource of the plugin. Who may listen and who may send is the access rule of the resource (read, write). The kernel stores
   * nothing: keep what must last in the data of the plugin. See `docs/realtime-design.md`.
   */
  readonly realtime: RealtimeApi = {
    open: (o) => openChannel(this.bridge, o),
  }

  /**
   * Who of the tenant is online, in any page: `msk.presence.get()` is `{ [userId]: 'available' | 'away' }` (a person that is not
   * there is offline), `onChange` tells every change. It needs no permission and costs nothing to the plugin: the shell keeps
   * one connection for everybody. Check `msk.presence.supported`: an older shell does not publish it, and the plugin then keeps
   * its own logic (for example a real-time channel).
   */
  readonly presence: PresenceApi

  crud(resource: string): CrudClient {
    const b = this.bridge
    return {
      list: (opts) => b.call('crud.list', { resource, ...opts }),
      get: (id) => b.call('crud.get', { resource, id }),
      create: (values, parent) => b.call('crud.create', { resource, values, parent }),
      update: (id, values) => b.call('crud.update', { resource, id, values }),
      remove: async (id) => {
        await b.call('crud.delete', { resource, id })
      },
    }
  }

  /** Fields and actions that the extensions of the plugin add to the items of `resource`. */
  extensions(resource: string): ExtensionsClient {
    const b = this.bridge
    return {
      list: () =>
        b
          .call<ExtensionView[]>('ext.list', { resource })
          .then((r) => (Array.isArray(r) ? r : []))
          .catch(() => []),
      values: async (ids) => (ids.length ? b.call('ext.values', { resource, ids }) : {}),
      set: async (id, extension, values) => (await b.call<{ values: Values }>('ext.set', { resource, id, extension, values })).values,
      action: async (id, extension, action) => (await b.call<{ values: Values }>('ext.action', { resource, id, extension, action })).values,
      mountTab: (el, id, extension, tab) => mountTab(b, el, resource, id, extension, tab),
    }
  }

  /** Opens the page of another plugin of the tenant, at a place inside it (what the page reads as `msk.at`). */
  open(plugin: string, at?: string): Promise<void> {
    return this.bridge.call<void>('nav.open', { plugin, at })
  }

  /** Command of the WASM logic of the plugin. */
  async call<T = unknown>(name: string, args?: unknown): Promise<T> {
    const r = await this.bridge.call<{ result: T }>('call', { name, args })
    return r.result
  }

  /**
   * Files and folders. `source` (the id of another plugin, usually `com.mosaikit.files`) works in the Files
   * area of that plugin instead of the own one, as the person: `files_read` in the manifest is enough for
   * `list` and `url`, the rest needs `files_write`.
   */
  readonly files = {
    list: (parent?: string | null, source?: string) => this.bridge.call<Listing>('files.list', { parent: parent ?? null, source }),
    mkdir: (name: string, parent?: string | null, source?: string) =>
      this.bridge.call<FileEntry>('files.mkdir', { name, parent: parent ?? null, source }),
    upload: (file: Blob, name: string, parent?: string | null, replace = false, source?: string) =>
      this.bridge.call<FileEntry>('files.upload', { file, name, parent: parent ?? null, replace, source }),
    /**
     * A file of any size, sent in pieces (of `chunk` bytes, 8 MB by default) so that no request is big: it shows in the
     * folder only when it is complete. A piece that fails is sent again from where the server says the upload is.
     * `onProgress(sent, total)` is called after every piece.
     */
    uploadLarge: async (
      file: Blob,
      name: string,
      opts: { parent?: string | null; replace?: boolean; source?: string; chunk?: number; onProgress?: (sent: number, total: number) => void } = {},
    ): Promise<FileEntry> => {
      const b = this.bridge
      const { parent = null, replace = false, source } = opts
      const size = file.size
      const step = Math.max(1, Math.min(opts.chunk ?? 8 << 20, 64 << 20))
      const up = await b.call<UploadProgress>('files.upload.begin', { name, parent, size, replace, source })
      try {
        let at = up.received
        while (at < size) {
          let tries = 0
          for (;;) {
            try {
              const r = await b.call<UploadProgress>('files.upload.chunk', { id: up.id, offset: at, file: file.slice(at, Math.min(size, at + step)), source })
              at = r.received
              break
            } catch (e) {
              if (++tries >= 3) throw e
              // where the server is: a piece that arrived but whose answer was lost is not sent again
              at = (await b.call<UploadProgress>('files.upload.status', { id: up.id, source })).received
            }
          }
          opts.onProgress?.(at, size)
        }
        return await b.call<FileEntry>('files.upload.finish', { id: up.id, source })
      } catch (e) {
        await b.call('files.upload.abort', { id: up.id, source }).catch(() => {})
        throw e
      }
    },
    /**
     * Unpacks a zip into the folder `parent` (the root if absent), or into a new folder `folder` inside it,
     * keeping its structure. `conflict` says what to do with a name already taken: `fail` (default, nothing is
     * left behind), `skip` or `replace`.
     */
    unzip: (file: Blob, opts: { parent?: string | null; folder?: string; conflict?: 'fail' | 'skip' | 'replace'; source?: string } = {}) =>
      this.bridge.call<Unzipped>('files.unzip', { file, parent: opts.parent ?? null, folder: opts.folder, conflict: opts.conflict, source: opts.source }),
    rename: (id: string, name: string) => this.bridge.call<FileEntry>('files.rename', { id, name }),
    move: (id: string, parent: string | null) => this.bridge.call<FileEntry>('files.move', { id, parent }),
    copy: (id: string, parent: string | null) => this.bridge.call<FileEntry>('files.copy', { id, parent }),
    /** to the trash; `source`: another plugin's Files area (needs `files_write`); refused where the person may not delete in Files */
    remove: async (id: string, source?: string) => {
      await this.bridge.call('files.delete', { id, source })
    },
    /** content of the file (previews, downloads from the plugin; `source`: another plugin's Files area, needs `files_read`) */
    blob: (id: string, source?: string) => this.bridge.call<Blob>('files.blob', { id, source }),
    /** zip of a folder */
    zip: (id: string) => this.bridge.call<Blob>('files.zip', { id }),
    /** the plugins that know a kind of folder and recognise this one (nothing is announced) */
    profiles: async (id: string, source?: string) =>
      (await this.bridge.call<{ suggestions: FolderSuggestion[] }>('files.profiles', { id, source })).suggestions,
    /** temporary URL on the origin of the contents (iframe, new tab, download) */
    url: async (id: string, download = false, source?: string) => (await this.bridge.call<{ url: string }>('ticket', { id, download, source })).url,
    /** the same, with how long the address works (`expires_in`, seconds): ask again before it ends */
    ticket: (id: string, download = false, source?: string) => this.bridge.call<FileTicket>('ticket', { id, download, source }),
    /** the size and the public link of a file or folder (`source`: another plugin's Files area, needs `files_read`) */
    info: (id: string, source?: string) => this.bridge.call<FileInfo>('files.info', { id, source }),
    /**
     * Opens the Files page on a folder, with its sharing dialog when `share` is true and the person manages it. The
     * plugin never makes the public link itself: the person does, in Files. `files` is the id of the Files plugin.
     */
    open: (folder: string, opts: { share?: boolean; files?: string } = {}) =>
      this.bridge.call<void>('nav.open', { plugin: opts.files ?? 'com.mosaikit.files', at: `f=${folder}${opts.share ? '&share=1' : ''}` }),
  }

  readonly content = {
    upload: (id: string, zip: Blob) => this.bridge.call<SiteInfo>('content.upload', { id, file: zip }),
    url: async (id: string) => (await this.bridge.call<{ url: string }>('ticket', { id })).url,
  }

  /** Web pages seen by the host (permission `web`): may the site be framed, its title and picture. */
  readonly web = {
    probe: (url: string, image = false) => this.bridge.call<WebProbe>('web.probe', { url, image }),
  }

  /**
   * The people and groups of the current tenant, for a picker of the plugin (needs `[permissions] directory = true`
   * and `[requires] mosaikit = ">=1.0"`). People come as `{ id, username, name }` (never an email), groups as
   * `{ id, name }`; only active members, `q` 1 to 64 characters, `limit` 20 by default and at most 50. Only a
   * Tenant Manager or a person with the `share` permission of the plugin may search: the others get
   * `permission_denied`. Also `rate_limited` and `invalid_argument`. Keep what you get only as long as the editor
   * on screen needs it.
   */
  readonly directory: DirectoryApi = {
    search: (s: DirectorySearch) => this.bridge.call('directory.search', { ...s }),
  } as DirectoryApi

  /** Pages of other plugins to show in a frame of this one (see `EmbedsApi`). */
  readonly embeds: EmbedsApi = {
    url: (a) => this.bridge.call('embed.url', { ...a }),
  }

  /** The AI assistant of the kernel (see `AssistantApi`); only the plugin `com.mosaikit.ai-assistant` may use it. */
  readonly assistant: AssistantApi = {
    status: () => this.bridge.call<AssistantStatus>('assistant.status', {}),
    close: () => this.bridge.call<void>('assistant.close', {}),
    tools: () => this.bridge.call<AssistantTool[]>('assistant.tools', {}),
    chat: (messages: AssistantMessage[], options?: AssistantChatOptions) =>
      this.bridge.call<AssistantChatResult>('assistant.chat', { messages, ...options }),
    models: () => this.bridge.call<AssistantModels>('assistant.models', {}),
    chatStream: async (messages: AssistantMessage[], onEvent: (e: AssistantStreamEvent) => void, options?: AssistantChatOptions) => {
      const handle = newUuid()
      const off = this.bridge.onEvent((event, data) => {
        if (event !== 'assistant.event') return
        const e = data as { handle: string; type: string; data: Record<string, unknown> }
        if (e.handle !== handle) return
        if (e.type === 'delta') onEvent({ type: 'delta', text: String(e.data.text ?? '') })
        else if (e.type === 'message') onEvent({ type: 'message', message: e.data.message as AssistantMessage })
        else if (e.type === 'tool') onEvent({ type: 'tool', name: String(e.data.name ?? '') })
      })
      const stop = () => void this.bridge.call<void>('assistant.chat.cancel', { handle }).catch(() => {})
      options?.signal?.addEventListener('abort', stop, { once: true })
      if (options?.signal?.aborted) stop()
      try {
        const { signal: _signal, ...sent } = options ?? {}
        return await this.bridge.call<AssistantChatResult>('assistant.chat.stream', { messages, ...sent, handle })
      } finally {
        off()
        options?.signal?.removeEventListener('abort', stop)
      }
    },
    call: (name, args) => this.bridge.call('assistant.call', { name, arguments: args }),
    tokens: {
      list: () => this.bridge.call<AssistantToken[]>('assistant.tokens.list', {}),
      create: (t) => this.bridge.call('assistant.tokens.create', { ...t }),
      revoke: (id) => this.bridge.call<void>('assistant.tokens.revoke', { id }),
    },
    settings: {
      get: () => this.bridge.call<AssistantSettings>('assistant.settings.get', {}),
      set: (s) => this.bridge.call<AssistantSettings>('assistant.settings.set', { ...s }),
      clear: () => this.bridge.call<void>('assistant.settings.clear', {}),
    },
  }

  /** The schedules of this plugin (see `SchedulesApi`): the shell runs them with the session of the person. */
  readonly schedules: SchedulesApi = {
    list: async (opts) => {
      const all = await this.bridge.call<Schedule[]>('schedules.list', {})
      const r = opts?.resource
      return r ? all.filter((s) => s.resources?.includes(r)) : all
    },
    create: (s) => this.bridge.call('schedules.create', { ...s }),
    update: (id, patch) => this.bridge.call('schedules.update', { ...patch, id }),
    pause: (id) => this.bridge.call<void>('schedules.pause', { id }),
    resume: (id) => this.bridge.call<void>('schedules.resume', { id }),
    remove: (id) => this.bridge.call<void>('schedules.remove', { id }),
    run: (id) => this.bridge.call('schedules.run', { id }),
    runs: (id) => this.bridge.call('schedules.runs', { id }),
    timezone: async () => (await this.bridge.call<{ time_zone: string }>('schedules.timezone', {})).time_zone,
  }

  /** Metadata of a resource (owner, level, size...). */
  resource(id: string): Promise<ResourceMeta> {
    return this.bridge.call<ResourceMeta>('resource.meta', { id })
  }

  /** Sends a notification: to the person using the plugin or, with `resource`, to the people who can see
   *  that item. It arrives in the bell of the host and, if they chose so, by email. Returns how many
   *  people received it. */
  async notify(n: Notify): Promise<number> {
    const r = await this.bridge.call<{ sent: number }>('notify', { ...n })
    return r.sent
  }

  /**
   * The public link of an item (read only, with an expiry and an optional password), for a page that replaces the
   * share dialog (`[ui] share_page`). The rules are those of the dialog: the person must manage the item, the plugin
   * needs the `share` permission, and the tenant must allow public links (and its maximum lifetime applies). Not in
   * public links nor in runs. Needs `[requires] mosaikit = ">=1.3"`.
   * - `get(id)`: the active link, `{ active: true, id, expires_at?, has_password, views }`, or `{ active: false }`.
   *   The address is not kept: it is given only by `create`.
   * - `create(id, { expires_in_days?, password? })`: `{ id, url }`; `url` is given once. Without `expires_in_days`
   *   the tenant's maximum applies (none if it sets none). The password has at least 6 characters.
   * - `revoke(id)`: revokes every active link of the item.
   */
  publicLink = {
    get: async (id: string): Promise<PublicLinkState> => {
      const list = await this.bridge.call<{ id: string; expires_at?: string | null; has_password: boolean; view_count: number; active: boolean }[]>('publicLink.get', { id })
      const l = list.find((x) => x.active)
      if (!l) return { active: false }
      return { active: true, id: l.id, ...(l.expires_at ? { expires_at: l.expires_at } : {}), has_password: l.has_password, views: l.view_count }
    },
    create: async (id: string, opts: { expires_in_days?: number; password?: string } = {}): Promise<{ id: string; url: string }> => {
      const r = await this.bridge.call<{ id: string; url: string }>('publicLink.create', {
        id,
        ...(opts.expires_in_days !== undefined ? { days: opts.expires_in_days } : {}),
        ...(opts.password ? { password: opts.password } : {}),
      })
      return { id: r.id, url: r.url }
    },
    revoke: async (id: string): Promise<void> => {
      await this.bridge.call('publicLink.revoke', { id })
    },
  }

  /** "Anyone, listed in the Home": an item shown on the Home of the tenant to everybody, also without signing in
   *  (read only). It is a state of its own: the public link (`publicLink`) stays a secret address that is never
   *  listed. A folder lists what is inside it, also what is added later.
   * - `get(id)`: `{ listed, can_list, enabled, inside }` (`enabled`: the tenant turned public access on; `can_list`:
   *   the person may change it; `inside`: items below a folder).
   * - `set(id, on)`: lists or removes the item; refused when the tenant has public access off, the person lacks the
   *   manage level, or the manifest keeps the type off the Home (`listable = false` / `public_read = false`).
   */
  listing = {
    get: async (id: string): Promise<ListingState> => {
      const r = await this.bridge.call<{ published: boolean; enabled: boolean; can_publish: boolean; inside: number }>('listing.get', { id })
      return { listed: r.published, can_list: r.can_publish, enabled: r.enabled, inside: r.inside }
    },
    set: async (id: string, on: boolean): Promise<void> => {
      await this.bridge.call('listing.set', { id, on })
    },
  }

  /** The settings of the tenant the plugin declares (`[[config]] scope = "tenant"`), for the page of the section the
   *  shell shows in the settings of the tenant (`[ui] settings_page`): the ones the person may change. Refused to
   *  who may change none. */
  settings = {
    get: (): Promise<SettingsView> => this.bridge.call<SettingsView>('settings.get', {}),
    set: (change: SettingsChange): Promise<SettingsView> => this.bridge.call<SettingsView>('settings.set', { ...change }),
  }

  /** The person's notifications that concern an item or a place are done with: they are marked as read (the
   *  dot of the app and the bell go off). Own plugin always; another one when `[permissions] notify_done` names
   *  it. Returns how many were marked. */
  notifications = {
    markRead: async (ref: NotificationRef): Promise<number> =>
      (await this.bridge.call<{ marked: number }>('notifications.markRead', { ...ref })).marked,
  }

  /**
   * The contextual top band: while a page shows a resource on the full page (a map, a dashboard, a process) the
   * plugin declares what the band of the shell shows (no search, a View | Edit switch, the people connected, a
   * comments button, a back button). `set` replaces the whole state; `reset` gives the band back. The shell resets it itself when
   * the page closes or the route changes. No permission is needed. Callbacks travel back as `band.*` events.
   */
  get band(): BandApi {
    return (this.bandApi ??= this.makeBand())
  }
  private bandApi?: BandApi
  private makeBand(): BandApi {
    let state: BandState | null = null
    this.bridge.onEvent((event, data) => {
      if (event === 'band.mode') {
        const v = (data as { value?: unknown } | null)?.value
        if (v === 'view' || v === 'edit') state?.mode?.onChange?.(v)
      } else if (event === 'band.comments') state?.comments?.onToggle?.()
      else if (event === 'band.back') state?.back?.onClick?.()
    })
    return {
      set: (s: BandState) => {
        state = s
        // functions cannot cross the bridge: the host only learns whether a callback exists
        const wire = {
          ...(s.search !== undefined ? { search: s.search } : {}),
          ...(s.mode ? { mode: { value: s.mode.value, canEdit: s.mode.canEdit } } : {}),
          ...(s.presence ? { presence: s.presence.map((p) => ({ id: p.id, name: p.name, ...(p.initials ? { initials: p.initials } : {}) })) } : {}),
          ...(s.comments ? { comments: { ...(s.comments.resource ? { resource: s.comments.resource } : {}), ...(s.comments.open !== undefined ? { open: s.comments.open } : {}), ...(s.comments.count !== undefined ? { count: s.comments.count } : {}) } } : {}),
          ...(s.back ? { back: { label: s.back.label } } : {}),
          ...(s.identity ? { identity: { name: s.identity.name, ...(s.identity.logo ? { logo: s.identity.logo } : {}) } } : {}),
        }
        void this.bridge.call('band.set', wire).catch(() => {})
      },
      reset: () => {
        state = null
        void this.bridge.call('band.reset').catch(() => {})
      },
    }
  }

  /** «Loading…» in the language of the page: the phrase of the language plugin of the page, else the built-in three languages. */
  private loadingLabel(): string {
    const own = this.t('Loading…')
    if (own !== 'Loading…') return own
    const lang = this.context?.lang
    return lang === 'it' ? 'Caricamento…' : lang === 'es' ? 'Cargando…' : own
  }

  /**
   * The standard loading spinner of the page: `busy(true)` shows it, `busy(false)` hides it. It appears only if the
   * work lasts a little, never blocks the page, is counted (two `true` need two `false`) and goes off by itself at an
   * unhandled error of the page. `mountCrud` and the other views of the kit use it for their first load, so a plugin
   * that only uses them has it without writing anything. Same look in every plugin.
   */
  busy(on: boolean): void {
    setBusy(on, this.loadingLabel())
  }

  /** `busy(true)`, then the work, then `busy(false)` (also when it fails): `await msk.loading(msk.list(...))`. */
  loading<T>(work: Promise<T> | (() => Promise<T>)): Promise<T> {
    return withBusy(work, this.loadingLabel())
  }

  /**
   * Opens the share dialog of the host (users, groups, public links). With `opts.principals` the dialog starts with
   * those people and groups ready to be shared with, at `opts.level` (default `read`): the person sees who they
   * are, can share with all of them in one step or ignore it, and the usual rules apply (they must manage the
   * resource). The names are only labels: the host checks the ids. At most 200 principals. `{ type: 'all' }` stands
   * for every member of the tenant (the built-in group «All members», no id needed).
   */
  async share(id: string, opts?: SharePreselect): Promise<void> {
    await this.bridge.call('share', opts ? { id, principals: opts.principals, level: opts.level } : { id })
  }

  /**
   * Who an item is shared with, as the sharing dialog shows it (the person must manage the item):
   * `{ resource, grants: [{ principal_type, principal_id, name, detail, level, actions, builtin? }], actions }`, where
   * `actions` is what the plugin declares for the kind of the item (`[[resources]] actions`).
   */
  async shares(id: string): Promise<ShareList> {
    return this.bridge.call<ShareList>('share.list', { id })
  }

  /**
   * Shares an item with a person, a group or everybody (`{ type: 'all' }`), or changes that share: the level and,
   * when `actions` is given, the actions (they replace the stored ones, `[]` clears them; without it they stay).
   * The same rules as the dialog: the person must manage the item, the plugin needs the `share` permission, the
   * actions must be declared by the plugin for the kind of the item. The people are notified as the dialog does.
   */
  async setShare(id: string, share: { principal: SharePrincipal; level: 'read' | 'write' | 'manage'; actions?: string[] }): Promise<void> {
    await this.bridge.call('share.set', { id, principal: share.principal, level: share.level, ...(share.actions ? { actions: share.actions } : {}) })
  }

  /** Removes the share of a person, a group or everybody (`{ type: 'all' }`) on an item. */
  async removeShare(id: string, principal: SharePrincipal): Promise<void> {
    await this.bridge.call('share.remove', { id, principal })
  }

  /**
   * Opens the picker of the host: the person searches the people and groups of the tenant (with their own rights:
   * the Tenant Manager and holders of the `share` permission) and chooses. Returns what they chose, empty when they
   * cancel. `{ type: 'all' }` is the built-in group «All members». For a page that replaces the share dialog
   * (`[ui] share_page`), which adds people without the dialog of the shell.
   */
  async pickPrincipals(opts: PickPrincipalsOptions = {}): Promise<SharePrincipal[]> {
    return this.bridge.call<SharePrincipal[]>('principals.pick', { ...opts })
  }

  /** The kinds of things the apps of the tenant list for other apps (`[[resource_provider]]`). */
  async resourceProviders(): Promise<ResourceProviderInfo[]> {
    return this.bridge.call<ResourceProviderInfo[]>('providers.list', {})
  }

  /** What a provider lists, with the rights of the person: `q` searches, `cursor` goes on from `next`. */
  async listProvided(provider: string, kind: string, opts: { q?: string; limit?: number; cursor?: string } = {}): Promise<{ items: ProvidedResource[]; next: string | null }> {
    return this.bridge.call('providers.items', { provider, kind, ...opts })
  }

  /** What the provider says about one thing (`resource.describe`). */
  async describeProvided(ref: ResourceRef): Promise<ProvidedResource & Record<string, unknown>> {
    return this.bridge.call('providers.describe', { ...ref })
  }

  /** How to open one thing (`resource.open`): a route inside the app or an address. */
  async openProvided(ref: ResourceRef): Promise<{ route?: string; url?: string; provider?: string }> {
    return this.bridge.call('providers.open', { ...ref })
  }

  /** Says which provided things an item of this app uses (the whole list: what is not in it is dropped). */
  async setRefs(item: string, refs: ResourceRef[]): Promise<void> {
    await this.bridge.call('refs.set', { id: item, refs })
  }

  /** The things an item uses. */
  async refsOf(item: string): Promise<ResourceRef[]> {
    return this.bridge.call<ResourceRef[]>('refs.get', { id: item })
  }

  /** «Where is it used»: the items that use a provided thing and that the person sees. */
  async usedBy(ref: ResourceRef): Promise<ResourceUse[]> {
    return this.bridge.call<ResourceUse[]>('providers.used_by', { ...ref })
  }

  /** Opens the picker of the host over the things the apps list; `null` when the person cancels. */
  async pickResource(opts: PickResourceOptions = {}): Promise<ProvidedResource | null> {
    return this.bridge.call<ProvidedResource | null>('resource.pick', { ...opts })
  }

  toast(text: string, error = false) {
    void this.bridge.call('toast', { text, error }).catch(() => {})
  }

  /** Confirmation with the dialog of the host. */
  confirm(text: string): Promise<boolean> {
    return this.bridge.call<boolean>('confirm', { text })
  }

  /** In public links: the shared resource with its values. */
  publicGet(): Promise<PublicResource> {
    return this.bridge.call<PublicResource>('public.get')
  }

  /**
   * In public links: the settings of the plugin that its manifest marks `public = true` (`[[config]]`), by key.
   * A secret is never in it. Needs a Mosaikit with `[requires] mosaikit = ">=1.0"` and the key declared `public`.
   */
  publicConfig(): Promise<Record<string, unknown>> {
    return this.bridge.call<Record<string, unknown>>('public.config')
  }

  /**
   * In public links: runs a command the plugin declares in `[[public_commands]]`, read only, on the shared
   * item (never on another one: the arguments cannot choose it). Fails with `command_not_public` for any
   * other command, `public_commands_off` when the tenant has not allowed them and `public_rate_limited` when
   * the link is used too often. Needs `[requires] mosaikit = ">=1.0"`.
   */
  publicCall<T = unknown>(name: string, args?: unknown): Promise<T> {
    return this.bridge.call<T>('public.call', { name, args })
  }

  /** Every event of the host (see `HostEvents` for what each carries); returns the function that stops listening. */
  onEvent(fn: (event: HostEventName, data: unknown) => void) {
    return this.bridge.onEvent((event, data) => fn(event as HostEventName, data))
  }
}

/** Applies language, mode and theme of the host to `<html>`: `lang`, `data-mode`, `data-preset`, `color-scheme`. */
/** @internal */
export function applyContext(ctx: UiContext | undefined, root: HTMLElement = document.documentElement) {
  if (!ctx) return
  if (/^[a-z]{2,3}(-[A-Za-z0-9]{2,8})?$/.test(ctx.lang)) {
    root.lang = ctx.lang
    // the languages written from right to left (the page of the host does the same)
    root.dir = ['ar', 'he', 'fa', 'ur'].includes(ctx.lang.slice(0, 2)) ? 'rtl' : 'ltr'
  }
  if (ctx.mode === 'light' || ctx.mode === 'dark') {
    root.dataset.mode = ctx.mode
    root.style.colorScheme = ctx.mode
  }
  if (/^[a-z0-9-]{1,32}$/.test(ctx.preset)) root.dataset.preset = ctx.preset
  if (ctx.contrast) root.dataset.contrast = 'more'
  else delete root.dataset.contrast
  applyTheme(ctx.theme, root)
}

/** @internal */
export function applyTheme(vars: Record<string, string> | undefined, root: HTMLElement = document.documentElement) {
  if (!vars) return
  for (const [k, v] of Object.entries(vars)) {
    if (/^--[a-z0-9-]+$/.test(k) && typeof v === 'string' && !/[;{}<>]/.test(v)) root.style.setProperty(k, v)
  }
}

/**
 * Connection to the host. The host passes its own origin in the `host` parameter
 * of the URL of the iframe: every message is sent only to that origin.
 */
export async function connect(win: Window = window): Promise<Msk> {
  const params = new URLSearchParams(win.location.search)
  const host = params.get('host')
  if (!host || win.parent === win) {
    throw new BridgeError('this page must be opened inside Mosaikit (the host is missing)')
  }
  const bridge = new Bridge(win.parent, host, win)
  // the handshake: the host refuses (`incompatible_api`) a plugin built for an API it does not speak
  const hello = await bridge.call<Hello>('hello', { api: API_VERSION })
  applyTheme(hello.theme)
  applyContext(hello.context)
  const msk = new Msk(bridge, hello)
  // `theme` is deprecated (API 1 still sends it for plugins that predate `context`); `context` carries the same
  // variables, so a plugin that gets both applies the same values twice
  msk.onEvent((event, data) => {
    if (event === 'theme') applyTheme(data as Record<string, string>)
    if (event === 'context') {
      msk.context = data as UiContext
      applyContext(msk.context)
    }
  })
  return msk
}


// ------------------------------------------------------------------------------------------------------ real-time

export interface RealtimeOptions {
  /** the resource of the plugin the channel is about */
  resource: string
  /** 1 to 64 characters of a-z 0-9 _ - . : a resource may have several channels (chat, call, cursors) */
  name: string
  /** what the others see of you (at most 1 KB of JSON): `{ typing: false }` */
  state?: unknown
}

export interface RealtimeChannel {
  /** a message of someone (also yours, with `from` you) */
  onMessage(fn: (m: RealtimeMessage) => void): () => void
  /** the people on the channel, now and at every change */
  onPresence(fn: (people: RealtimePerson[]) => void): () => void
  onStatus(fn: (s: RealtimeStatus) => void): () => void
  /** sends `data` (at most 16 KB) to everyone, or to one person with `to` (their user id); rejects with `rt_forbidden`, `rt_too_large` or `rt_rate` */
  send(data: unknown, opts?: { to?: string }): Promise<{ seq: number }>
  /** changes what the others see of you (typing, cursor) */
  setState(state: unknown): Promise<void>
  readonly people: RealtimePerson[]
  readonly status: RealtimeStatus
  close(): void
}

export interface RealtimeApi {
  open(o: RealtimeOptions): RealtimeChannel
}

function openChannel(b: Bridge, o: RealtimeOptions): RealtimeChannel {
  const handle = newUuid()
  const msg = new Set<(m: RealtimeMessage) => void>()
  const pres = new Set<(p: RealtimePerson[]) => void>()
  const stat = new Set<(s: RealtimeStatus) => void>()
  let people = new Map<string, RealtimePerson>()
  let status: RealtimeStatus = 'connecting'
  let closed = false
  const list = () => [...people.values()]
  const setStatus = (s: RealtimeStatus) => {
    status = s
    for (const f of stat) f(s)
  }
  const off = b.onEvent((event, data) => {
    if (event !== 'rt.event') return
    const e = data as RealtimeEvent
    if (e.handle !== handle) return
    const d = e.data as Record<string, unknown>
    switch (e.type) {
      case 'status':
        setStatus(String(d.status) as RealtimeStatus)
        break
      case 'presence': {
        people = new Map((d.people as RealtimePerson[]).map((p) => [p.id, p]))
        for (const f of pres) f(list())
        break
      }
      case 'join':
      case 'state': {
        const from = d.from as RealtimePerson
        people.set(from.id, from)
        for (const f of pres) f(list())
        break
      }
      case 'leave':
        people.delete((d.from as RealtimePerson).id)
        for (const f of pres) f(list())
        break
      case 'message':
        for (const f of msg) f({ seq: d.seq as number, from: d.from as RealtimePerson, data: d.data })
        break
    }
  })
  void b
    .call('rt.open', { handle, resource: o.resource, name: o.name, state: o.state ?? {} })
    .catch(() => {
      if (!closed) setStatus('closed')
    })
  const sub = <T>(set: Set<T>, fn: T) => {
    set.add(fn)
    return () => void set.delete(fn)
  }
  return {
    onMessage: (fn) => sub(msg, fn),
    onPresence: (fn) => sub(pres, fn),
    onStatus: (fn) => sub(stat, fn),
    send: (data, opts) => b.call('rt.send', { resource: o.resource, name: o.name, data, ...(opts?.to ? { to: opts.to } : {}) }),
    setState: (state) => b.call('rt.state', { resource: o.resource, name: o.name, state }),
    get people() {
      return list()
    },
    get status() {
      return status
    },
    close: () => {
      if (closed) return
      closed = true
      off()
      void b.call('rt.close', { handle }).catch(() => undefined)
      setStatus('closed')
    },
  }
}
