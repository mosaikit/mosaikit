// Host side of the bridge with the UIs of the plugins.
//
// Every request of the plugin is translated into a REST call **limited to the
// plugin of the iframe** (the plugin cannot name another one) and to the active
// tenant. Unknown operations or invalid arguments are refused.

import { api, ApiError, enc, errText } from './api.ts'

export interface RestCall {
  method: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE'
  url: string
  json?: unknown
  raw?: Blob
  blob?: boolean
}

export class OpError extends Error {
  constructor(
    message: string,
    /** stable code the plugin may react to (`incompatible_api`) */
    readonly code?: string,
  ) {
    super(message)
  }
}

/** The plugin API the shell speaks: the `API_VERSION` of `@mosaikit/plugin-api` (a test keeps them equal). */
export const SHELL_API = 1

/**
 * The handshake, host side: `hello` carries the plugin API the plugin UI was built for. A plugin that
 * announces nothing predates the handshake and speaks API 1. One built for a newer API than this shell
 * speaks is refused with `incompatible_api`; the shell speaks every API up to its own.
 */
export function checkPluginApi(args: unknown): void {
  const a = args && typeof args === 'object' ? (args as { api?: unknown }).api : undefined
  if (a === undefined) return
  if (typeof a !== 'number' || !Number.isInteger(a) || a < 1) throw new OpError('invalid plugin API', 'incompatible_api')
  if (a > SHELL_API) throw new OpError(`this plugin needs plugin API ${a}, this Mosaikit speaks API ${SHELL_API}`, 'incompatible_api')
}

/** The answer to a request that failed: the text in the language of the host and, for the errors of the
 *  server, the stable code, the HTTP status and the untranslated message (the plugin may translate the
 *  code itself, or react to it). */
export function errorReply(e: unknown): { err: string; code?: string; status?: number; message?: string } {
  // an error the logic of the plugin gave a code of its own reaches the plugin UI with that code
  if (e instanceof ApiError) return { err: errText(e), code: e.pluginCode ?? e.code, status: e.status, message: e.message }
  if (e instanceof OpError && e.code) return { err: errText(e), code: e.code }
  return { err: errText(e) }
}

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i
const IDENT = /^[a-z][a-z0-9_]{0,47}$/
const COMMAND = /^[A-Za-z0-9_.-]{1,64}$/
/** The name of a real-time channel (the kernel checks it again). */
const CHANNEL = /^[a-z0-9_.-]{1,64}$/
const PLUGIN_ID = /^[a-z0-9-]+(\.[a-z0-9-]+)+$/

type Args = Record<string, unknown>

function obj(a: unknown): Args {
  if (a === undefined || a === null) return {}
  if (typeof a !== 'object' || Array.isArray(a)) throw new OpError('invalid arguments')
  return a as Args
}

export function uuid(v: unknown, what = 'id'): string {
  if (typeof v !== 'string' || !UUID.test(v)) throw new OpError(`invalid ${what}`)
  return v
}

function optUuid(v: unknown, what = 'parent'): string | null {
  return v === undefined || v === null || v === '' ? null : uuid(v, what)
}

function ident(v: unknown, what: string): string {
  if (typeof v !== 'string' || !IDENT.test(v)) throw new OpError(`invalid ${what}`)
  return v
}

export function channelName(v: unknown): string {
  if (typeof v !== 'string' || !CHANNEL.test(v)) throw new OpError('invalid channel name')
  return v
}

function pluginId(v: unknown): string {
  if (typeof v !== 'string' || v.length > 64 || !PLUGIN_ID.test(v)) throw new OpError('invalid extension')
  return v
}

function str(v: unknown, what: string, max = 255): string {
  if (typeof v !== 'string' || !v.length || v.length > max) throw new OpError(`invalid ${what}`)
  return v
}

function blob(v: unknown): Blob {
  if (!(v instanceof Blob)) throw new OpError('invalid file')
  return v
}

function values(v: unknown): Args {
  const o = obj(v)
  for (const val of Object.values(o)) {
    if (val !== null && !['string', 'number', 'boolean'].includes(typeof val)) throw new OpError('invalid values')
  }
  return o
}

const PAGE = /^[A-Za-z0-9_.-]+(\/[A-Za-z0-9_.-]+)*\.html$/

/** The page of a tab of an extension is an .html file of its UI (no `..`, no absolute path). */
export function safePage(page: string): string {
  if (!PAGE.test(page) || page.split('/').some((s) => s === '.' || s === '..')) throw new OpError('invalid page of the tab')
  return page
}

/** Operations handled locally by the host (they do not become REST calls). */
/** The only plugin that may use the assistant operations (they run tools as the person). */
export const ASSISTANT_PLUGIN = 'com.mosaikit.ai-assistant'
const TOOL_NAME = /^[A-Za-z0-9_-]{1,64}$/

export function toolName(v: unknown): string {
  if (typeof v !== 'string' || !TOOL_NAME.test(v)) throw new OpError('invalid tool')
  return v
}

export const LOCAL_OPS = new Set(['hello', 'share', 'toast', 'confirm', 'band.set', 'band.reset', 'principals.pick', 'resource.pick'])

/** Translates an operation of the plugin into a REST call. */
/** A whole number of at least zero (a size, an offset). */
function count(v: unknown, what: string): number {
  if (typeof v !== 'number' || !Number.isSafeInteger(v) || v < 0) throw new OpError(`invalid ${what}`)
  return v
}

/** The `source` of a files call (the Files area of another plugin) as a query string; `first` is what comes before it. */
function sourceQuery(a: Args, first = ''): string {
  if (a.source === undefined || a.source === null) return first
  return `${first || '?'}${first ? '&' : ''}source=${enc(pluginId(a.source))}`
}

export function routeOp(tenant: string, plugin: string, op: string, rawArgs: unknown): RestCall {
  const base = `/api/t/${enc(tenant)}/p/${enc(plugin)}`
  const a = obj(rawArgs)
  switch (op) {
    case 'crud.list': {
      const q = new URLSearchParams()
      if (typeof a.filter === 'string' && a.filter) q.set('filter', a.filter.slice(0, 200))
      const parent = optUuid(a.parent)
      if (parent) q.set('parent', parent)
      if (typeof a.limit === 'number' && Number.isInteger(a.limit) && a.limit > 0) q.set('limit', String(Math.min(a.limit, 500)))
      if (typeof a.cursor === 'string' && a.cursor) q.set('cursor', a.cursor.slice(0, 200))
      // the sort of the whole list: a field name (the server checks it against the manifest) and a direction
      if (typeof a.sort === 'string' && /^[A-Za-z0-9_]{1,64}$/.test(a.sort)) {
        q.set('sort', a.sort)
        if (a.dir === 'asc' || a.dir === 'desc') q.set('dir', a.dir)
      }
      const qs = q.toString()
      return { method: 'GET', url: `${base}/r/${ident(a.resource, 'resource')}${qs ? '?' + qs : ''}` }
    }
    case 'crud.get':
      return { method: 'GET', url: `${base}/r/${ident(a.resource, 'resource')}/${uuid(a.id)}` }
    case 'crud.create':
      return { method: 'POST', url: `${base}/r/${ident(a.resource, 'resource')}`, json: { values: values(a.values), parent: optUuid(a.parent) } }
    case 'crud.update':
      return { method: 'PUT', url: `${base}/r/${ident(a.resource, 'resource')}/${uuid(a.id)}`, json: { values: values(a.values) } }
    case 'crud.delete':
      return { method: 'DELETE', url: `${base}/r/${ident(a.resource, 'resource')}/${uuid(a.id)}` }
    case 'call': {
      const name = a.name
      if (typeof name !== 'string' || !COMMAND.test(name)) throw new OpError('invalid command name')
      return { method: 'POST', url: `${base}/call/${enc(name)}`, json: { args: a.args ?? null } }
    }
    // `source`: the Files area of another plugin (the kernel checks `files_read` / `files_write` of the manifest)
    case 'files.list': {
      const q = new URLSearchParams()
      const parent = optUuid(a.parent)
      if (parent) q.set('parent', parent)
      if (a.source !== undefined && a.source !== null) q.set('source', pluginId(a.source))
      const qs = q.toString()
      return { method: 'GET', url: `${base}/files${qs ? '?' + qs : ''}` }
    }
    case 'files.mkdir': {
      const q = new URLSearchParams()
      if (a.source !== undefined && a.source !== null) q.set('source', pluginId(a.source))
      const qs = q.toString()
      return { method: 'POST', url: `${base}/files/folder${qs ? '?' + qs : ''}`, json: { name: str(a.name, 'nome'), parent: optUuid(a.parent) } }
    }
    case 'files.upload': {
      const q = new URLSearchParams({ name: str(a.name, 'nome') })
      const parent = optUuid(a.parent)
      if (parent) q.set('parent', parent)
      if (a.replace === true) q.set('replace', '1')
      if (a.source !== undefined && a.source !== null) q.set('source', pluginId(a.source))
      return { method: 'POST', url: `${base}/files/upload?${q}`, raw: blob(a.file) }
    }
    // a zip unpacked into a folder (`parent`) or into a new one inside it (`folder`); `conflict`: fail, skip or replace
    case 'files.unzip': {
      const q = new URLSearchParams()
      const parent = optUuid(a.parent)
      if (parent) q.set('parent', parent)
      if (typeof a.folder === 'string' && a.folder) q.set('folder', str(a.folder, 'folder'))
      if (a.conflict === 'skip' || a.conflict === 'replace') q.set('conflict', a.conflict)
      if (a.source !== undefined && a.source !== null) q.set('source', pluginId(a.source))
      return { method: 'POST', url: `${base}/files/unzip?${q}`, raw: blob(a.file) }
    }
    // what the plugins that know a kind of folder (`[[folder_profiles]]`) make of one folder
    case 'files.profiles': {
      const src = a.source !== undefined && a.source !== null ? `?source=${enc(pluginId(a.source))}` : ''
      return { method: 'GET', url: `${base}/files/${uuid(a.id)}/profiles${src}` }
    }
    // a file too big for one request, in pieces: begin, one chunk at a time (`offset` is where it starts), finish
    case 'files.upload.begin':
      return {
        method: 'POST',
        url: `${base}/files/uploads${sourceQuery(a)}`,
        json: { name: str(a.name, 'nome'), parent: optUuid(a.parent), size: count(a.size, 'size'), replace: a.replace === true },
      }
    case 'files.upload.chunk':
      return { method: 'PUT', url: `${base}/files/uploads/${uuid(a.id)}${sourceQuery(a, `?offset=${count(a.offset, 'offset')}`)}`, raw: blob(a.file) }
    case 'files.upload.status':
      return { method: 'GET', url: `${base}/files/uploads/${uuid(a.id)}${sourceQuery(a)}` }
    case 'files.upload.finish':
      return { method: 'POST', url: `${base}/files/uploads/${uuid(a.id)}/finish${sourceQuery(a)}` }
    case 'files.upload.abort':
      return { method: 'DELETE', url: `${base}/files/uploads/${uuid(a.id)}${sourceQuery(a)}` }
    case 'files.rename':
      return { method: 'POST', url: `${base}/files/${uuid(a.id)}/rename`, json: { name: str(a.name, 'nome') } }
    case 'files.move':
      return { method: 'POST', url: `${base}/files/${uuid(a.id)}/move`, json: { parent: optUuid(a.parent) } }
    case 'files.copy':
      return { method: 'POST', url: `${base}/files/${uuid(a.id)}/copy`, json: { parent: optUuid(a.parent) } }
    case 'files.delete': {
      const src = a.source !== undefined && a.source !== null ? `?source=${enc(pluginId(a.source))}` : ''
      return { method: 'DELETE', url: `${base}/files/${uuid(a.id)}${src}` }
    }
    case 'files.info': {
      const src = a.source !== undefined && a.source !== null ? `?source=${enc(pluginId(a.source))}` : ''
      return { method: 'GET', url: `${base}/files/${uuid(a.id)}/info${src}` }
    }
    case 'files.blob': {
      const src = a.source !== undefined && a.source !== null ? `?source=${enc(pluginId(a.source))}` : ''
      return { method: 'GET', url: `${base}/files/${uuid(a.id)}/content${src}`, blob: true }
    }
    case 'files.zip':
      return { method: 'GET', url: `${base}/files/${uuid(a.id)}/zip`, blob: true }
    case 'ticket': {
      const src = a.source !== undefined && a.source !== null ? `?source=${enc(pluginId(a.source))}` : ''
      return { method: 'POST', url: `${base}/ticket/${uuid(a.id)}${src}`, json: { download: a.download === true } }
    }
    case 'content.upload':
      return { method: 'POST', url: `${base}/content/${uuid(a.id)}`, raw: blob(a.file) }
    case 'web.probe':
      return { method: 'POST', url: `${base}/web/probe`, json: { url: str(a.url, 'url', 2000), image: a.image === true } }
    case 'resource.meta':
      return { method: 'GET', url: `/api/t/${enc(tenant)}/resources/${uuid(a.id)}` }
    // who an item is shared with, and the change of a share: the rules are those of the share dialog (the person
    // must manage the item; the kernel checks it, the `share` permission of the plugin and the actions it declares)
    case 'share.list':
      return { method: 'GET', url: `/api/t/${enc(tenant)}/resources/${uuid(a.id)}/grants` }
    case 'share.set':
    case 'share.remove': {
      const p = (a.principal ?? {}) as Args
      const type = p.type
      if (type !== 'user' && type !== 'group' && type !== 'all') throw new OpError('invalid principal')
      const json: Args = { principal_type: type }
      if (type !== 'all') json.principal_id = uuid(p.id)
      if (op === 'share.set') {
        if (a.level !== 'read' && a.level !== 'write' && a.level !== 'manage') throw new OpError('invalid level')
        json.level = a.level
        if (a.actions !== undefined && a.actions !== null) {
          if (!Array.isArray(a.actions) || a.actions.length > 32 || a.actions.some((x) => typeof x !== 'string' || x.length > 32)) throw new OpError('invalid actions')
          json.actions = a.actions
        }
      }
      return { method: 'PUT', url: `/api/t/${enc(tenant)}/resources/${uuid(a.id)}/grants`, json }
    }
    // the people and groups of the tenant, for a plugin that declares `directory` (the kernel checks the
    // permission, the right of the person and the limits)
    case 'directory.search': {
      const kind = a.kind
      if (kind !== 'user' && kind !== 'group') throw new OpError('invalid kind')
      const body: Args = { kind, q: str(a.q, 'q', 64) }
      if (a.limit !== undefined && a.limit !== null) {
        if (typeof a.limit !== 'number' || !Number.isInteger(a.limit) || a.limit < 1) throw new OpError('invalid limit')
        body.limit = Math.min(a.limit, 50)
      }
      return { method: 'POST', url: `${base}/directory/search`, json: body }
    }
    // what the apps list for other apps (`[[resource_provider]]`) and the references that say where it is used
    case 'providers.list':
      return { method: 'GET', url: `/api/t/${enc(tenant)}/providers` }
    case 'providers.items': {
      const q = new URLSearchParams()
      if (typeof a.q === 'string' && a.q) q.set('q', a.q.slice(0, 200))
      if (typeof a.limit === 'number' && Number.isInteger(a.limit) && a.limit > 0) q.set('limit', String(Math.min(a.limit, 200)))
      if (typeof a.cursor === 'string' && a.cursor) q.set('cursor', a.cursor.slice(0, 200))
      const qs = q.toString()
      return { method: 'GET', url: `/api/t/${enc(tenant)}/providers/${enc(pluginId(a.provider))}/${ident(a.kind, 'kind')}/items${qs ? '?' + qs : ''}` }
    }
    case 'providers.describe':
    case 'providers.used_by': {
      const what = op === 'providers.describe' ? 'describe' : 'used-by'
      return { method: 'GET', url: `/api/t/${enc(tenant)}/providers/${enc(pluginId(a.provider))}/${ident(a.kind, 'kind')}/${what}?id=${enc(str(a.id, 'id', 200))}` }
    }
    case 'providers.open':
      return { method: 'GET', url: `/api/t/${enc(tenant)}/providers/${enc(pluginId(a.provider))}/${ident(a.kind, 'kind')}/open?id=${enc(str(a.id, 'id', 200))}` }
    case 'refs.get':
      return { method: 'GET', url: `/api/t/${enc(tenant)}/resources/${uuid(a.id)}/refs` }
    case 'refs.set': {
      if (!Array.isArray(a.refs) || a.refs.length > 500) throw new OpError('invalid references')
      const refs = a.refs.map((r) => {
        const x = obj(r)
        return { provider: pluginId(x.provider), kind: ident(x.kind, 'kind'), id: str(x.id, 'id', 200) }
      })
      return { method: 'PUT', url: `/api/t/${enc(tenant)}/resources/${uuid(a.id)}/refs`, json: { refs } }
    }
    // real-time channels (needs `realtime` in the permissions: the kernel checks it, the right to read or write the resource and
    // the limits); the stream itself is opened by the frame (`rt.open`), these two only send
    case 'rt.send': {
      const body: Args = { data: a.data === undefined ? null : a.data }
      if (a.to !== undefined && a.to !== null && a.to !== '') body.to = uuid(a.to, 'recipient')
      return { method: 'POST', url: `${base}/rt/${uuid(a.resource, 'resource')}/${channelName(a.name)}`, json: body }
    }
    case 'rt.state':
      return { method: 'POST', url: `${base}/rt/${uuid(a.resource, 'resource')}/${channelName(a.name)}/state`, json: { state: a.state === undefined ? {} : a.state } }
    // the page of another plugin to show in a frame (needs `embeds` in the permissions: the kernel checks it)
    case 'embed.url':
      return {
        method: 'POST',
        url: `${base}/embed/url`,
        json: { plugin: pluginId(a.plugin), name: ident(a.name, 'name'), resource: uuid(a.resource, 'resource') },
      }
    // the schedules of the plugin of the iframe: the kernel checks the right of the person, the host forces the plugin
    case 'schedules.list':
      return { method: 'GET', url: `/api/t/${enc(tenant)}/schedules?plugin=${enc(plugin)}` }
    case 'schedules.timezone':
      return { method: 'GET', url: `/api/t/${enc(tenant)}/schedules/timezone` }
    case 'schedules.create': {
      const j: Args = { plugin, name: str(a.name, 'name', 64), cron: str(a.cron, 'cron', 200) }
      if (a.time_zone !== undefined && a.time_zone !== null && a.time_zone !== '') j.time_zone = str(a.time_zone, 'time zone', 64)
      if (a.catch_up_once !== undefined) j.catch_up_once = a.catch_up_once === true
      if (a.label !== undefined && a.label !== null) j.label = str(a.label, 'label', 120)
      if (a.args !== undefined && a.args !== null) j.args = values(a.args)
      if (a.resources !== undefined && a.resources !== null) {
        if (!Array.isArray(a.resources) || a.resources.length > 64) throw new OpError('invalid resources')
        j.resources = a.resources.map((x) => uuid(x, 'resource'))
      }
      return { method: 'POST', url: `/api/t/${enc(tenant)}/schedules`, json: j }
    }
    case 'schedules.update': {
      const j: Args = {}
      if (a.label !== undefined && a.label !== null) j.label = str(a.label, 'label', 120)
      if (a.cron !== undefined && a.cron !== null) j.cron = str(a.cron, 'cron', 200)
      if (a.time_zone !== undefined && a.time_zone !== null) j.time_zone = str(a.time_zone, 'time zone', 64)
      if (typeof a.catch_up_once === 'boolean') j.catch_up_once = a.catch_up_once
      if (typeof a.enabled === 'boolean') j.enabled = a.enabled
      if (a.args !== undefined && a.args !== null) j.args = values(a.args)
      if (a.resources !== undefined && a.resources !== null) {
        if (!Array.isArray(a.resources) || a.resources.length > 64) throw new OpError('invalid resources')
        j.resources = a.resources.map((x) => uuid(x, 'resource'))
      }
      return { method: 'PATCH', url: `/api/t/${enc(tenant)}/schedules/${uuid(a.id)}?plugin=${enc(plugin)}`, json: j }
    }
    case 'schedules.pause':
    case 'schedules.resume':
    case 'schedules.run':
      return { method: 'POST', url: `/api/t/${enc(tenant)}/schedules/${uuid(a.id)}/${op.slice('schedules.'.length)}?plugin=${enc(plugin)}` }
    case 'schedules.remove':
      return { method: 'DELETE', url: `/api/t/${enc(tenant)}/schedules/${uuid(a.id)}?plugin=${enc(plugin)}` }
    case 'schedules.runs':
      return { method: 'GET', url: `/api/t/${enc(tenant)}/schedules/${uuid(a.id)}/runs?plugin=${enc(plugin)}` }
    // the AI assistant: the kernel runs everything as the person; the host lets only its own plugin in
    case 'assistant.status':
    case 'assistant.tools':
    case 'assistant.models':
    case 'assistant.chat':
    case 'assistant.call':
    case 'assistant.tokens.list':
    case 'assistant.tokens.create':
    case 'assistant.tokens.revoke':
    case 'assistant.settings.get':
    case 'assistant.settings.set':
    case 'assistant.settings.clear': {
      if (plugin !== ASSISTANT_PLUGIN) throw new OpError('this plugin may not use the assistant', 'forbidden')
      const t = `/api/t/${enc(tenant)}`
      switch (op) {
        case 'assistant.status':
          return { method: 'GET', url: `${t}/assistant/status` }
        case 'assistant.tools':
          return { method: 'GET', url: `${t}/assistant/tools` }
        case 'assistant.models':
          return { method: 'GET', url: `${t}/assistant/models` }
        case 'assistant.chat': {
          if (!Array.isArray(a.messages) || a.messages.length > 120) throw new OpError('invalid messages')
          return { method: 'POST', url: `${t}/assistant/chat`, json: { messages: a.messages, context: a.context ?? null, model: typeof a.model === 'string' ? a.model.slice(0, 200) : null } }
        }
        case 'assistant.call':
          return { method: 'POST', url: `${t}/assistant/tools/${toolName(a.name)}/call`, json: { arguments: a.arguments ?? {} } }
        case 'assistant.tokens.list':
          return { method: 'GET', url: `${t}/assistant/tokens` }
        case 'assistant.tokens.create': {
          const j: Args = { name: str(a.name, 'name', 80), allow_write: a.allow_write === true }
          if (a.days !== undefined && a.days !== null) j.days = count(a.days, 'days')
          return { method: 'POST', url: `${t}/assistant/tokens`, json: j }
        }
        case 'assistant.tokens.revoke':
          return { method: 'DELETE', url: `${t}/assistant/tokens/${uuid(a.id)}` }
        case 'assistant.settings.get':
          return { method: 'GET', url: `${t}/manage/assistant` }
        case 'assistant.settings.set': {
          const j: Args = { provider: str(a.provider, 'provider', 40), model: str(a.model, 'model', 200), enabled: a.enabled !== false }
          if (typeof a.api_key === 'string') j.api_key = a.api_key.slice(0, 4096)
          return { method: 'PUT', url: `${t}/manage/assistant`, json: j }
        }
        default:
          return { method: 'DELETE', url: `${t}/manage/assistant` }
      }
    }
    case 'notify': {
      const n: Args = { title: str(a.title, 'title', 160) }
      if (a.body !== undefined && a.body !== null && a.body !== '') n.body = str(a.body, 'body', 600)
      if (a.at !== undefined && a.at !== null && a.at !== '') n.at = str(a.at, 'place', 200)
      const rid = optUuid(a.resource, 'resource')
      if (rid) n.resource = rid
      if (Array.isArray(a.to) && a.to.length) {
        if (!rid) throw new OpError('`to` needs the resource of the notification')
        n.to = a.to.slice(0, 200).map((u) => uuid(u))
      }
      return { method: 'POST', url: `${base}/notify`, json: n }
    }
    // the public link of an item (the rules of the share dialog: the kernel checks that the person manages the item,
    // the `share` permission of the plugin, the policy of the tenant and the limits)
    case 'publicLink.get':
      return { method: 'GET', url: `/api/t/${enc(tenant)}/resources/${uuid(a.id, 'resource')}/links` }
    case 'publicLink.create': {
      const j: Args = {}
      if (a.days !== undefined && a.days !== null) {
        if (typeof a.days !== 'number' || !Number.isInteger(a.days) || a.days < 1 || a.days > 3650) throw new OpError('invalid expiry')
        j.days = a.days
      }
      if (a.password !== undefined && a.password !== null && a.password !== '') j.password = str(a.password, 'password', 128)
      return { method: 'POST', url: `/api/t/${enc(tenant)}/resources/${uuid(a.id, 'resource')}/links`, json: j }
    }
    case 'publicLink.revoke':
      return { method: 'DELETE', url: `/api/t/${enc(tenant)}/resources/${uuid(a.id, 'resource')}/links` }
    // listing in the Home ("Anyone, listed in the Home"): a state of its own, apart from the secret public link
    case 'listing.get':
      return { method: 'GET', url: `/api/t/${enc(tenant)}/resources/${uuid(a.id, 'resource')}/public` }
    case 'listing.set':
      if (typeof a.on !== 'boolean') throw new OpError('`on` must be true or false')
      return { method: a.on ? 'PUT' : 'DELETE', url: `/api/t/${enc(tenant)}/resources/${uuid(a.id, 'resource')}/public` }
    case 'settings.get':
      return { method: 'GET', url: `${base}/settings` }
    case 'settings.set': {
      const n: Args = {}
      if (a.values !== undefined && a.values !== null) n.values = obj(a.values)
      if (a.secrets !== undefined && a.secrets !== null) n.secrets = obj(a.secrets)
      return { method: 'PUT', url: `${base}/settings`, json: n }
    }
    case 'notifications.markRead': {
      const n: Args = {}
      const rid = optUuid(a.resource, 'resource')
      if (rid) n.resource = rid
      if (a.at !== undefined && a.at !== null && a.at !== '') n.at = str(a.at, 'place', 200)
      if (a.plugin !== undefined && a.plugin !== null && a.plugin !== '') n.plugin = str(a.plugin, 'plugin', 120)
      return { method: 'POST', url: `${base}/notify/done`, json: n }
    }
    // the extensions of the plugin of the iframe: fields and actions on its own items (the kernel
    // checks the permissions of each item)
    case 'ext.list':
      return { method: 'GET', url: `${base}/ext/${ident(a.resource, 'resource')}` }
    case 'ext.values': {
      if (!Array.isArray(a.ids) || a.ids.length > 1000) throw new OpError('invalid ids')
      return { method: 'POST', url: `${base}/ext/${ident(a.resource, 'resource')}/values`, json: { ids: a.ids.map((x) => uuid(x)) } }
    }
    case 'ext.set':
      return {
        method: 'PUT',
        url: `${base}/ext/${ident(a.resource, 'resource')}/${uuid(a.id)}/${pluginId(a.extension)}`,
        json: { values: values(a.values) },
      }
    case 'ext.action':
      return { method: 'POST', url: `${base}/ext/${ident(a.resource, 'resource')}/${uuid(a.id)}/${pluginId(a.extension)}/${ident(a.action, 'action')}` }
    default:
      throw new OpError(`operation not available: ${op}`)
  }
}

export async function execute(call: RestCall): Promise<unknown> {
  return api(call.method, call.url, call.json, { raw: call.raw, blob: call.blob })
}

/** Variables of the theme of the host passed to the UIs of the plugins. */
export const THEME_VARS = [
  '--bg', '--panel', '--panel2', '--line', '--fg', '--dim', '--acc', '--acc-soft', '--acc-line', '--ok', '--err', '--on-acc', '--on-err', '--err-fill',
]

export function themeVars(): Record<string, string> {
  const cs = getComputedStyle(document.documentElement)
  const out: Record<string, string> = {}
  for (const v of THEME_VARS) {
    const val = cs.getPropertyValue(v).trim()
    if (val) out[v] = val
  }
  // the type of the pages of the host, for the header of the pages of the plugins
  const font = document.body ? getComputedStyle(document.body).fontFamily : ''
  if (font) out['--msk-font'] = font
  return out
}
