# UI reference

The UI of a plugin is a web page (Vite and TypeScript in the template) in `ui/`, built to `ui/dist`, that the shell
shows in an iframe on the **untrusted origin**. It talks to the host only through the postMessage bridge of the npm
package `@mosaikit/plugin-api` (plugin API 1). Source: `ui/plugin-api/src`; only what `src/index.ts` exports is public.
Architecture §8.4 and §8.11.

```ts
import '@mosaikit/plugin-api/style.css'
import { connect, mountCrud, errText } from '@mosaikit/plugin-api'

const msk = await connect()        // handshake: API, language, theme, mode, user, tenant
mountCrud(document.getElementById('app')!, msk, 'notes', { title: 'Notes' })
```

## `connect()` and `Msk`

`connect()` reads the `host` parameter of the URL of the iframe (the page must be opened inside Mosaikit), sends `hello`
with `{ api: API_VERSION }`, applies language, mode and theme to `<html>` and returns an `Msk`. Every message goes only to
the origin of the host and is accepted only from it. A call that gets no answer in 120 s fails with
`the host did not answer <op>`.

| Member | What |
|---|---|
| `msk.api` | the plugin API the host speaks |
| `msk.user` | `{ id, username, name }` (absent in public links) |
| `msk.tenant` | `{ slug, name, role: 'manager' \| 'member' }` |
| `msk.plugin` | `{ id, version }` |
| `msk.perms`, `msk.can(key)` | permissions of the person in the plugin; use them to hide what they may not do (the kernel and the logic enforce them anyway). An older host: everything allowed |
| `msk.context` | `{ lang, preset, mode, preference, contrast?, theme }`, updated at every change |
| `msk.onContext(fn)` | called when language, theme or mode change; returns the stop function |
| `msk.at` | the place the page was opened at (from a notification, or the `place` of a `[[nav]]` entry) |
| `msk.tab` | in an extension page opened as a tab: `{ base, resource, item, key, level }` |
| `msk.isPublic`, `msk.publicResource`, `msk.publicGet()` | public-link viewer (`public_view`) |
| `msk.publicConfig()` | the `[[config]]` settings marked `public = true` (never a secret), by key |
| `msk.publicCall(name, args)` | runs a `[[public_commands]]` command, read only, on the shared item; errors `command_not_public`, `public_commands_off`, `public_rate_limited` |
| `msk.embeds.url({ plugin, name, resource })` | the address of a page of another plugin (`[[embeds]]` in its manifest) that shows a resource, with a ticket limited to that resource and to the commands of the embed; open it in an `iframe` whose `sandbox` attribute is exactly the `sandbox` field of the answer (`"allow-scripts"`, or `"allow-scripts allow-same-origin"` when the offering plugin declares `same_origin = true` in its `[[embeds]]`; the kernel serves the page with the same CSP `sandbox`, so a host cannot get more; in a public link it is always `"allow-scripts"`; absent on older servers: use `"allow-scripts"`). Needs the plugin in `[permissions] embeds` and `[requires] mosaikit = ">=1.0"`. The page that is embedded calls its own plugin with `embedSession().call(command, args)`. Architecture §8.15. In a public link the ticket belongs to the link: `resource` must be the shared item or one under it, and the page may call only the commands of the embed that the embedded plugin also lists in `[[public_commands]]`, read only (§8.15). |
| `msk.schedules.list({resource?})`, `.create`, `.update(id, patch)`, `.pause`, `.resume`, `.remove`, `.run`, `.runs`, `.timezone()` | the schedules of this plugin (`[[schedules]]` in the manifest), run by the shell with the session of the person; the plugin is forced to the one of the page. Same rules and error codes as the REST API (architecture, «Schedules»). No extra permission |
| `msk.presence.get()`, `.status(id)`, `.onChange(fn)`, `.live`, `.supported` | who of the tenant is online now, in any page: `{ [userId]: 'available' \| 'away' }` (a person not in it is offline); `away` after 5 minutes without input; `live` is false while the connection of the shell is down (the list is then unknown). No permission. When `supported` is false (an older shell) keep your own logic, for example a real-time channel. Architecture §8.18 |
| `msk.band.set(state)`, `msk.band.reset()` | the contextual top band of the shell for a resource on the full page: `{ search?: false, mode?: { value: 'view'\|'edit', canEdit, onChange }, presence?: [{ id, name, initials? }], comments?: { resource } \| { open, count?, onToggle }, back?: { label, onClick } }`. No permission. See [the contextual band](#the-contextual-band) |
| `msk.directory.search({ kind, q, limit? })` | the people (`{id, username, name}`) or groups (`{id, name}`) of the tenant, for a picker; needs `[permissions] directory = true`; only a Tenant Manager or a person who may share; errors `permission_denied`, `invalid_argument`, `rate_limited`; never in public links. See [security](security.md#directory-the-author-rule) |

### Operations

| Call | What |
|---|---|
| `msk.crud(resource).list({ filter, parent, limit, cursor, sort, dir })` | rows, latest changed first; all of them (up to 5,000) or a page with `limit` (the next with `cursor` = the previous `next`); `sort` a declared field that is not hidden, or `created_at`, `updated_at`, `owner_name`, sorts the whole list; an unknown field is `sort_unknown` |
| `.get(id)`, `.create(values, parent?)`, `.update(id, values)`, `.remove(id)` | one row; each is limited to this plugin and runs with the session |
| `msk.call(name, args)` | a command of the logic |
| `msk.files.*` (`list`, `mkdir`, `upload`, `rename`, `move`, `copy`, `remove`, `blob`, `zip`, `url`) | the file API, only with `[permissions] files`. `source` (the last argument of `list`, `remove`, `info`, `blob`, `url`, `ticket`…) points at the Files area of another plugin: `files_read` for what reads, `files_write` for what changes, and the person's rights there still decide (`remove` is refused for a folder she may not delete in Files) |
| `msk.files.info(id, source?)` | `{ id, is_dir, size, can_share, public_link }`: the size in bytes (a folder: every file under it that the person sees) and the active public link (id, expiry, password, views) when there is one and the person manages the entry. The address of a link is not given: the server keeps only a hash of the token, so it is shown once, when the link is made. Needs `files_read` for a `source` |
| `msk.files.ticket(id, download?, source?)` | like `msk.files.url`, answers `{ url, expires_in }` (seconds): ask again before it ends |
| `msk.files.open(folder, { share? })` | opens the Files page on a folder, with its sharing dialog when `share` is true and the person manages it. The plugin never makes the public link: the person does, in Files. Needs Files in the sidebar of the person (`nav.open`) |
| `msk.content.upload(id, zip)`, `.url(id)` | folder content, only with `content` |
| `msk.web.probe(url, image?)` | may the page be framed, its title and picture; only with `web`. Experimental |
| `msk.resource(id)` | metadata of an item (owner, level, size…) |
| `msk.share(id)` | the share dialog of the host, or the page the plugin of the item sets with `[ui] share_page` |
| `msk.shares(id)` | who the item is shared with (level and actions per person or group) and the actions the plugin declares; the person must manage the item |
| `msk.setShare(id, { principal, level, actions? })`, `msk.removeShare(id, principal)` | share an item or change/remove a share, with the rules of the dialog (manage the item, `share` permission, declared actions); people are notified. `principal` is a `SharePrincipal` (`{ type: 'all' }` for every member) |
| `msk.resourceProviders()`, `msk.listProvided(provider, kind, { q, limit, cursor })`, `msk.describeProvided(ref)`, `msk.openProvided(ref)` | the things the apps list for other apps (`[[resource_provider]]`) |
| `msk.pickResource({ provider?, kind?, title? })` | the picker of the host over those things; returns the chosen one with its reference, or `null` on cancel |
| `msk.setRefs(item, refs)`, `msk.refsOf(item)`, `msk.usedBy(ref)` | the references an item keeps, and «where is it used» (only what the person sees) |
| `msk.pickPrincipals({ kind?, exclude?, multiple?, title? })` | the picker of the host: the person searches the people and groups of the tenant and chooses; returns `SharePrincipal[]` (empty on cancel) |
| `msk.listing.get(id)` / `set(id, on)` | "Anyone, listed in the Home": the item is shown on the Home of the tenant to everybody, also without signing in (read only); a folder lists what is inside it. A state of its own: the public link below stays a secret address and is never listed. `get` → `{ listed, can_list, enabled, inside }`; `set` is refused when the tenant has public access off, the person lacks the manage level, or the manifest keeps the type off the Home (`listable = false` / `public_read = false`). Not in public links or runs. Needs `[requires] mosaikit = ">=1.7"` |
| `msk.publicLink.get(id)` / `create(id, { expires_in_days?, password? })` / `revoke(id)` | the public link of an item (read only, expiry, optional password), for a page that replaces the share dialog. The rules of the dialog: manage the item, `share` permission, policy of the tenant (links off, maximum lifetime), at most 30 links in 10 minutes. `get` → `{ active: false }` or `{ active, id, expires_at?, has_password, views }`; `create` → `{ id, url }` (the address is given once: only its hash is kept); `revoke` revokes every active link. Not in public links or runs. Needs `[requires] mosaikit = ">=1.3"` |
| `msk.notify({ title, body?, at?, resource? })` | a notification; returns how many people got it. Experimental |
| `msk.notifications.markRead({ resource?, at?, plugin? })` | marks as read the person's notifications about an item or a place (the dot of the app and the bell go off); returns how many. Own plugin always, another one with `[permissions] notify_done`. One of `resource` or `at` is required |
| `msk.settings.get()` / `msk.settings.set({ values?, secrets? })` | the tenant settings of the plugin (`[[config]] scope = "tenant"`) that the person may change: `{ decls, values, secrets }`; a secret is only said to be set, never returned. In `set`, a value `null` goes back to the default and a secret `null` is removed. Refused to who may change none. For the page of `[ui] settings_page` |
| `msk.toast(text, error?)`, `msk.confirm(text)` | a toast; the confirmation dialog of the host |
| `msk.extensions(resource)` | `list`, `values(ids)`, `set(id, ext, values)`, `action(id, ext, key)`, `mountTab(el, id, ext, tab)` |
| `msk.tabClient()` | in a tab page: `item()`, `values()`, `set(values)`, `action(key)`, `resize(h)`, `autoResize(el?)` |
| `msk.onEvent(fn)` | every event of the host; see below |

`crud.list` rows have `id, values, owner_id, owner_name, my_level ('read'|'write'|'manage'), shared, parent_id,
created_at, updated_at`; the result also has `fields` (with the labels and choice labels in the language of the host) and,
with `limit`, `next` and `total`.

### Errors

Every failure is a `BridgeError` with `message` (in the language of the host), `code`, `status` (HTTP, if the request
reached the server) and `serverMessage`. **Switch on `code`, never on the text.** The type `ErrorCode` lists the codes of
the platform and stays open for codes your logic chose.

| Code | Meaning |
|---|---|
| `bad_request`, `unauthorized`, `forbidden`, `not_found`, `conflict`, `too_many`, `internal` | the category, when there is no more specific code |
| `missing_permission` | the permission profile does not allow it |
| `plugin_off`, `base_off`, `plugin_unavailable` | the plugin (or the one an extension extends) is not on or not available |
| `plugin_error` | raised by the logic without a code (your own code arrives instead when the logic gave one) |
| `quota_exceeded`, `content_too_large`, `too_many_rows`, `too_many_notifications` | limits |
| `sort_unknown`, `item_exists` | list and items |
| `web_blocked`, `web_unreachable`, `web_url` | `msk.web.probe` |
| `maintenance`, `server_unavailable`, `unexpected` | the platform and the connection |
| `incompatible_api` | the handshake: `isIncompatible(e)` tells it apart |

`errText(e, lang?)` gives the text for the person: the message the host translated, or the translation of the code
when the host could not, in English or Italian.

### Events

`context` (language, theme, mode: use `msk.onContext`), `theme` (**deprecated**, the same variables as `context`, still sent
in API 1, removed in API 2), `ext.changed` `{ extension, id }`, `ext.tab.height` `{ handle, height }` (handled by
`mountTab`), `presence` `{ live, users }` (handled by `msk.presence`), `band.mode` `{ value }`, `band.comments` `{}` and `band.back` `{}` (the switch, the comments and the back button of the contextual band; handled by
`msk.band`).

### The contextual band

When a page of your plugin shows one resource on the full page (a map, a dashboard, a process), ask the shell for the
contextual top band: no search bar, the tenant, a **View | Edit** switch (or «Read only»), the people connected, a comments
button, then language, theme, help, notifications and the person as always.

```ts
const msk = await connect()
msk.band.set({
  search: false,
  mode: { value: 'view', canEdit: me.canEdit, onChange: (v) => { setMode(v); publish() } },
  presence: peers.map((p) => ({ id: p.id, name: p.name })), // initials are derived from the name
  comments: { open: panelOpen, count: comments.length, onToggle: () => { panelOpen = !panelOpen; publish() } },
  back: { label: 'Back to the list', onClick: () => showList() },
})
// leaving the page (optional: the shell does it when the page closes or the route changes)
msk.band.reset()
```

- `set` replaces the whole state; call it again when something changes. The switch shows `mode.value` and moves only when you
  set the new value, so keep the mode in your page and republish it in `onChange`. With `canEdit: false` the shell shows
  «Read only».
- Presence is data you pass: Mosaikit has no real-time service. Show only people who may see the resource.
- The shell checks everything: names at most 80 characters, initials 3, 50 people (the rest is dropped), `count` an integer
  0 to 9999, plain text only (never HTML). A wrong type makes the call fail with `invalid band ...`.
- `back` adds an arrow-left button on the left, right after the tenant; `label` (plain text, at most 80 characters, already
  translated by you) is its accessible name and tooltip. Use it for a page that has a way back (for example the plugin's list).
- You cannot hide the tenant, language, theme, help, notifications or the person menu, and no manifest permission is needed.
- **Comments.** Pass `comments: { resource: <id of the resource> }` and the shell keeps the comments itself: the button, its badge, a panel on the right and the thread in the platform (`GET|POST /api/t/{t}/resources/{id}/comments`, whoever sees the resource reads and writes). You write no code for them. Or pass `{ open, count, onToggle }` to draw your own panel: then the button only calls `onToggle` and shows `open` and `count`.
- Declarative layouts (`layout.toml`) may ignore the band; hosts older than this feature answer «operation not available» (the
  call is ignored). Architecture §8.16 has the details.

## `mountCrud(root, msk, resource, options)`

Draws a whole page from the manifest: the header (`pageHead`), a filter box, a `gridTable` (or your views) paged 100 rows
at a time, a detail panel with the form, sharing, delete, extension fields and tabs, and the empty state. It speaks
English, Italian and Spanish by itself and follows language changes. Returns a function that closes it.

| Option | Type | What |
|---|---|---|
| `title` | string | the title of the page; **always give it** (`validate --strict` warns without) |
| `section` | string | the open subsection, the header reads «title › section» |
| `columns` | string[] | fields in the table; default the visible fields, at most 5 |
| `newLabel` | string | label of the new button; default «New» |
| `where` | `(row) => boolean` | show only the rows that pass: a page of the navigation («Mine», a tag) |
| `views` | `CrudView[]` | your own rendering next to the detail panel instead of the table; more than one adds a switch |
| `empty` | `{ art?, title?, text?, actions? }` | the empty state; defaults are a generic picture, «Nothing here yet», «Create the first one to get started.» and the new button |
| `panel` | `'selected' \| 'always'` | the detail panel only while an item is open (default), or always. Experimental |
| `form` | `'inline' \| 'modal'` | where the form of an item is: `inline` (under the table, or in the detail panel with `views`) or `modal`, a dialog over the page opened by «New» and by selecting a row, closed by Save, Cancel, Escape or a click outside. The template of `mosaikit-plugin new` uses `modal` |
| `cell` | `(field, row, text) => string \| Node \| undefined` | draws a cell of the table your own way (the template shows the status as a chip with `chip`); `undefined` keeps the default |
| `detail` | `(row, box) => void` | your own tools in the detail of an existing item |
| `reader` | `(ctx: ItemCtx) => HTMLElement` | a read-only view of the open item, with «Edit» for the fields |
| `bar` | `HTMLElement[]` | a bar of yours above the list, under the header |
| `editor` | `(ctx: EditorCtx, box) => void` | your own part of the form; set hidden fields with `ctx.set` |
| `onLoad` | `(rows) => void` | called with the rows every time the list loads |

`CrudView`: `{ key, label, kind: 'list' | 'cards' | 'flow' | 'board', item(ctx), box?(ctx, el), columns? }`; a `board`
needs `columns: [{ key, label(lang), match(row) }]`. `ItemCtx`: `row`, `fields`, `text(key)`, `value(key)`, `selected`,
`canWrite`, `lang`, `update(values)`. `EditorCtx`: `row` (null for a new item), `value`, `set`, `canWrite`, `lang`.

Hidden fields are not columns or form fields; fields that extensions add appear as columns and in the detail, and their
actions as buttons. The sort of the whole list is done by the server for the declared fields and the owner.

## `gridTable(options)`

The table of your own lists: a fixed header row, only the rows scroll, sortable titles, the foot as the last row
(`.msk-grid`).

```ts
const grid = gridTable<Row>({
  label: 'Expenses',                       // accessible name
  columns: [
    { key: 'title', title: 'Title', sort: (r) => String(r.values.title) , cell: (r) => String(r.values.title) },
    { key: 'amount', title: 'Amount', align: 'right', width: '8rem', sort: (r) => Number(r.values.amount), cell: (r) => String(r.values.amount) },
  ],
})
card.append(grid.el)
grid.set(rows, footButton, 'No expenses')   // draws the rows
```

| Option | What |
|---|---|
| `columns` | `{ key, title, width?, align?: 'right', sort?, serverSort?, cell, className? }`; `width` is a CSS grid track, default `minmax(7rem,1fr)`; a title is a button only with `sort` (local) or `serverSort` (server) |
| `label` | accessible name of the table |
| `decorate(row, tr)` | called for every row: classes, listeners, `tabindex` |
| `local` | `{ step, more, of }`: a list whole in memory shown a page at a time, the next as the foot comes into view |
| `server` | `{ onSort({ field, dir } \| null) }`: rows paged by a server that sorts them; only columns with `serverSort` sort |

It returns `{ el, scroller, set(rows, foot?, empty?), columns(cols) }`. Numbers sort as numbers, text by language with
numbers inside as numbers, empty values last; `aria-sort` is kept.

## `emptyState`, `filteredEmpty`

```ts
emptyState({ art: 'tasks', title: 'No tasks yet', text: 'Add your first task.', actions: [newButton] })
filteredEmpty('No result', 'Clear filters', () => clear())   // a filter that matches nothing
```

`art` is `documents`, `maps`, `notes`, `tasks`, `contacts`, `apps` or `generic`. Never a bare «no items» line
([UI guidelines](ui-guidelines.md)).

## `pageHead`, `pageBody`

```ts
document.body.append(
  pageHead({ title: 'Insights', section: 'Overview', sub: '12 expenses', filters: [search], actions: [newButton] }),
  pageBody(content),            // the part that scrolls
)
```

`pageHead` draws the header of a page like the shell's: title with the subsection, the line under it, filters and
actions at the right (the primary action last). The header never scrolls; `pageBody` is `.msk-body`, the part that does.
Also exported: `avatar(name, big?)`, `chip(text, tone?)` (`ok`, `err`, `acc`), `el` (a small element builder),
`watchTableScroll()`.

## Theme and style tokens

`connect()` applies the host theme to `<html>`: `lang`, `data-mode` (`light` or `dark`), `data-preset`,
`data-contrast` (`more` for high contrast), `color-scheme` and the CSS variables. Import `@mosaikit/plugin-api/style.css`
for the base style and use the variables, never fixed colours, so a plugin follows every theme, dark mode and high
contrast:

| Variable | Use |
|---|---|
| `--bg`, `--panel`, `--panel2` | page, card, raised surface |
| `--fg`, `--dim` | text, secondary text |
| `--line` | borders and dividers |
| `--acc`, `--acc-soft`, `--acc-line`, `--on-acc` | accent, its soft fill and line, text on the accent |
| `--ok`, `--err`, `--on-err` | success, error, text on the error colour |
| `--font-ui`, `--font-mono` | fonts |

The classes of the base style (`.msk-btn`, `.msk-chip`, `.msk-grid`, `.msk-pagehead`, `.msk-body`, `.msk-emptystate`,
`.msk-field`, `.msk-toolbar`…) are what `mountCrud` uses; reuse them for pages of your own.

## i18n

- The texts of the **manifest** (names, field labels, KPI labels, nav) are translated in `[i18n.<lang>]`
  ([Manifest reference](manifest.md)); the host sends them in the language of the person.
- The texts **inside your UI** are yours: read `msk.context?.lang` at start and redraw on `msk.onContext`. The template
  has `ui/src/i18n.ts` with `en`, `it`, `es`. `mountCrud` has its own texts in the same three languages and falls back to
  English for another code (a language plugin may add any language).
- Dates and numbers: format with `Intl` and `msk.context.lang`.

## Accessibility

The shell is checked with axe and the layout contract; plugin pages must keep the same level.

- Use real controls (`button`, `a`, `input` with a `label`), a `h1` per page (`pageHead` does it) and visible focus.
- Give tables an accessible name (`label` of `gridTable`) and keep the titles as buttons with `aria-sort`.
- Colours only from the variables (contrast follows the theme); never convey state by colour alone (`chip` has text).
- Respect `data-contrast="more"` and `color-scheme`; do not set your own.
- Everything works at 390 px wide, with no horizontal overflow.
- Test it: `expectAccessible(page)` of `@mosaikit/plugin-testing` runs axe on the page and the plugin frame
  ([Testing](testing.md)).
