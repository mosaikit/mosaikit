| `target` | required: the address of the service endpoint, `https://svc:8080/schedules/run`; its origin must be in `permissions.network`; no credentials in the address. The kernel `POST`s the run here; the result is read from the same address with a final `/run` replaced by `/runs/{id}` (`/schedules/runs/{id}`), or `/runs/{id}` added to it |
| `service_key` | optional: the `id` of a `[[service_keys]]` entry; its shared key (the tenant's, else the platform's) is sent to the target as `Authorization: Bearer` |# Manifest reference

`plugin.toml` at the root of the plugin. It is read with **unknown keys refused** in every table: a misspelt key is an
error, and a kernel that does not know a key rejects the manifest. Source of truth: `crates/mskp/src/manifest.rs`;
`mosaikit-plugin validate` applies the same rules before you install.

Identifiers (resource names, field keys, view names, permission keys): lower case letter first, then lower case
letters, digits and `_`, at most 48 characters. Icon names: lower case, digits and `-`, at most 48 characters
(a name of the Lucide set; an unknown name draws a default icon).

## A complete manifest

```toml
id = "com.acme.notes"
name = "Notes"
version = "0.3.0"
description = "Personal and shared notes"
author = "Acme"
license = "MIT"
kind = "app"
icon = "notebook-pen"

[requires]
mosaikit = ">=1.0, <2"
api = 1

[[resources]]
name = "notes"
title_field = "title"
fields = [
  { key = "title", label = "Title", kind = "text", required = true },
  { key = "tag",   label = "Tag",   kind = "choice", options = ["personal", "work"] },
]

[ui]
entry = "index.html"

[permissions]
hooks = ["notes"]

[[kpi]]
view = "kpi_notes_by_tag"
label = "Notes by tag"
```

## Top level

| Key | Type | Rule |
|---|---|---|
| `id` | string, required | at least two segments separated by `.`, each lower case letters, digits and `-` (no leading `-`), at most 64 characters: `com.acme.notes` |
| `name` | string, required | not empty |
| `version` | string, required | `MAJOR.MINOR.PATCH`. A newer version updates an installed one; a downgrade is refused |
| `description` | string | shown in the catalog; required by `validate --strict` |
| `author`, `license` | string | at most 120 and 80 characters; required by `validate --strict` |
| `homepage` | string | an `http://` or `https://` address, no spaces, at most 300 characters |
| `details` | string | the long text of the plugin page, at most 4000 characters; a blank line separates paragraphs |
| `screenshots` | array of strings | up to 8 file names of `media/` (letters, digits, `- _ .`; extension `png`, `jpg`, `jpeg`, `webp`, `svg`); each must be in the package |
| `kind` | `app`, `service`, `extension`, `layout`, `language` | see Kinds. Absent: `extension` with `[extends]`, else `app` with `[ui]`, else `service` (a rule kept for old manifests) |
| `icon` | string | icon of the shell |
| `icon_image` | string | an illustrated icon: the name of an image of `media/` (same rules as `screenshots`). A layout may draw it in place of the line icon (the shell marks the app with `data-image` and publishes the address as `--msk-icon-image`); without one the line icon stays. Needs Mosaikit 1.5 or later |
| `abi`, `min_kernel` | | **deprecated**, see `[requires]` |

### Kinds

| Kind | Needs | Refused |
|---|---|---|
| `app` | normally `[ui]`; may have `[[nav]]` | |
| `service` | | `[[nav]]` |
| `extension` | `[extends]` | `[[nav]]`; `[extension]` is only for this kind |
| `layout` | files in `layout/` | `[[resources]]`, `[ui]`, `[[kpi]]`, `[search]` |
| `language` | `[language]` | `[[resources]]`, `[ui]`, `[[kpi]]`, `[search]`, `[[nav]]`, `[extension]` |

`[extends]` is only for `extension`, and `[language]` only for `language`.

## `[requires]`

Optional. Without it the plugin accepts any version and the current API, and `validate` warns.

| Key | Type | Rule |
|---|---|---|
| `mosaikit` | string | a range of Mosaikit versions: comma-separated comparators `>=`, `>`, `<=`, `<`, `=`, `^`, `~`; a bare version is `^`, so `"1.2"` means `>=1.2, <2`. Example `">=1.2, <2"` |
| `api` | integer | the plugin API the plugin was built for, 1 or more. Another value than the kernel's is refused with `plugin_incompatible` naming both |
| `database` | `"postgres"` | the plugin uses PostgreSQL features: it does not install on SQLite. Any other value is an error |
| `extensions` | array of identifiers | PostgreSQL extensions that must be installed (e.g. `["postgis"]`); needs `database = "postgres"` |

The old `abi` (the API) and `min_kernel` (a lower bound `MAJOR.MINOR.PATCH`) still work for one major version when
`[requires]` does not say; a plugin loaded from its folder in development logs a warning for each.

## `[contribution]`

Optional, kept for older hosts: `icon` (an emoji) and `label`. Absent, the label is the `name` and the icon a default
one. The shell uses `name` and `icon`.

## `[[resources]]`

Declares the items the platform keeps for the plugin. The host creates the table (named like the resource) with the
columns of the fields, plus `resource_id`, `tenant_id`, the foreign key and the row level security, and gives you the
CRUD, the search, sharing, trash and the `crud.*` calls of the UI.

| Key | Type | Rule |
|---|---|---|
| `name` | identifier, required | unique in the plugin; may not start with `kpi_` |
| `label` | string | shown in the UI |
| `title_field` | string | a field of the resource; default the first `text` field |
| `due_field` | string | a `date` field: the kernel copies it, and the Home of a person lists what is due soon |
| `public_read` | bool | default `true`. `false`: items of this type are never readable by a visitor and cannot be published on the Home (credentials, connections). Needs `[requires] mosaikit = ">=1.7"` |
| `listable` | bool | default `true`. `false`: items of this type never appear on the Home and cannot be published (types read through another item). Needs mosaikit >=1.7 |
| `links` | `[[resources.links]]` | links of the app in the details panel of an item of this type, under «Edit metadata» (for people who can edit the item): `key` (lower case, unique), `label` (translate it with `[i18n.<lang>.resources.<name>] links = { <key> = "..." }`), `route` (a place of a page of the plugin: letters, digits and `/ _ - . = & ? % :`, `{id}` stands for the id of the item) and an optional `condition`, the name of a command of the plugin that is called with `{ id }` and must answer `true` for the link to show. Needs mosaikit >=1.9 |
| `done_field` | string | a `bool` field: a done item is no longer due |
| `actions` | array of names | actions a share of this resource type can carry besides read / write / manage (`download`, `run`...): lower case letters, digits and `_`, at most 32, not `see`/`read`/`write`/`manage`. Set per person or group on the share (`PUT /resources/{id}/grants` with `actions`); manage implies all of them. Ask with `ctx.can_on(id, "download")` or `resources().list_with_action(...)` |
| `fields` | array, required | at least one; none is allowed only with `actions` (a kind the kernel keeps itself, like the files of the Documents app: no table is created) |

### Fields

| Key | Type | Rule |
|---|---|---|
| `key` | identifier, required | unique in the resource; not `resource_id`, `tenant_id`, `id`, `owner`, `my_level` |
| `label` | string | |
| `kind` | `text`, `number`, `bool`, `date`, `choice`, `tags`, `bbox`, required | SQL types: `text`, `double precision`, `boolean`, `date`, `text`, `text`, `text`. A field that already exists cannot change type. `tags` is a list of words and `bbox` a box `[west, south, east, north]` in degrees; both are kept as JSON in a `text` column and read and written as lists (kernel 1.7) |
| `required` | bool | |
| `multiline` | bool | for `text` |
| `options` | array of strings | required (not empty) for `choice` |
| `option_labels` | table value to label | each key must be one of `options`; the stored value stays the option |
| `hidden` | bool | computed (for example by a hook): not shown in forms or sorted by the UI; kept for extensions |
| `search` | bool | whether the search of the shell looks into it. Absent: yes for visible `text` fields, no otherwise |
| `references` | resource name | a relation: the `text` field holds the id of an item of that resource of the same plugin. A value that is not the id of an item the person can read (made up, of another tenant, in the trash) is refused when it is set; a relation that does not change is not checked again, so an item that goes to the trash and comes back keeps what points at it |
| `filter` | `true` | the field is offered as a filter of the app on the Home once one app is chosen: a `choice`, `bool` or `tags` field lists the values in use with their count (tags have a search box); a `number` or `date` field is a from-to range; a `bbox` field is a box, and items whose box intersects it are kept. Counts and ranges cover only what the person may see (kernel 1.6; `tags`, ranges and `bbox` need 1.7; the value of an item is kept when it is saved) |
| `group` | text | with `filter`: the panel of the Home the filter sits in; filters of one app with the same group share one collapsible panel (kernel 1.7) |

Adding a field to a resource of an installed plugin adds a column on update; the new key must not collide.

## `[ui]`

| Key | Rule |
|---|---|
| `entry` | the page of the UI, relative to `ui/dist`; default `index.html` |
| `public_view` | optional viewer for public links, relative to `ui/dist` |
| `share_page` | optional page that replaces the share dialog of the shell for the resources of this plugin: `<place>` of the plugin, or `<plugin id>/<place>` of another one. The Share button opens that page with `?resource=<id>` after the place; the grants API and `msk.pickPrincipals` stay available to it. A distribution may set it for an official app with `[[plugin_labels]] share_page` |
| `settings_page` | optional `<place>` of the plugin: the shell shows that page as a section of the Tenant Manager's settings, in a frame with the same API as the other pages. The page reads and writes the tenant settings with `msk.settings.get()` and `msk.settings.set()`. Needs `[requires] mosaikit = ">=1.2"` |
| `settings_edit` | key of a `[[user_permissions]]`: its holders may use the settings of the tenant of this plugin (the `scope = "tenant"` keys and the page) besides the Tenant Managers. In the shell the section is shown in the Manager's settings |

Both are safe relative paths (no `..`, no absolute path, no `\`, no `:`, no names Windows reserves).

## `[permissions]`

Everything is off by default. The Administrator sees what a plugin asks for when it is installed.

| Key | Type | What it allows |
|---|---|---|
| `hooks` | array of resource names | the logic receives hooks on these resources; each must be declared |
| `files` | bool | the file and folder API with content on disk (the plugin owns files) |
| `content` | bool | folder content uploaded from a zip (sites) |
| `network` | array of origins | origins the logic reaches with `http.fetch` and the UI with `connect-src`: `https://example.com`, no path |
| `frame_src` | array of origins | origins the UI may embed |
| `web` | bool | the UI may call `msk.web.probe(url)` and embed any web site (`frame-src https: http:`) |
| `calls` | array of plugin ids | plugins whose commands the logic calls with `plugin.call`; not itself |
| `notify` | bool | the logic may send notifications (`ctx.notify`) |
| `notify_done` | array of plugin ids | other plugins whose notifications to the person this plugin may mark as read (`ctx.notify_done`, `msk.notifications.markRead` with `plugin`); its own are always allowed. At most 8 |
| `files_read` | bool | the logic reads the Files area as the caller; the UI may list it and ask for the address of a file or folder (`source` on the files calls). **Sensitive** |
| `files_write` | bool | the UI creates folders, uploads files and unpacks zip archives in the Files area as the caller (`source` on the files calls). **Sensitive** |
| `script_eval` | bool | the CSP of the UI allows `'unsafe-eval'` and `'wasm-unsafe-eval'`. **Sensitive** |
| `run_commands` | array of identifiers | commands of the logic that a **run ticket** may call on behalf of a person (a background process of a distribution), at most 32. **Sensitive**; needs `[requires] mosaikit = ">=1.0"`. See [Logic](logic.md#run-commands-calls-on-behalf-of-a-run) |
| `run_targets` | array of plugin ids | other plugins that a run ticket of this plugin may also call (a background process that needs a command of another plugin in the middle of the run), at most 16, not the plugin itself, only with `run_commands`. Only the commands the target declares in its own `run_commands` can be reached, and only for a person who uses it. **Sensitive**; needs `[requires] mosaikit = ">=1.0"`. See [Logic](logic.md#run-targets-a-run-that-reaches-other-plugins) |
| `directory` | bool | the plugin may search the people and groups of the tenant (`ctx.directory()`, `msk.directory.search`), for callers who are Tenant Managers or may share in it; id, username and name only. **Sensitive**; needs `[requires] mosaikit = ">=1.0"`. See [Logic](logic.md#directory) |

An origin is `http://` or `https://` and a host of letters, digits and `.-:[]`, with no `/`.
`validate --strict` compares the permissions with what the logic calls: a call with no permission is an error, and so is
`files_read`, `notify` or `calls` asked for and never used. `files_read` counts as used when the page of the plugin calls `msk.files.*` (it reads the
source of the UI: `msk.files.list(`, `files.blob(`...), so a plugin whose page alone reads the Files area of another plugin is accepted; a package that
has a UI is given the benefit of the doubt, because a bundle cannot say.

## `[[folder_profiles]]`

Kinds of folder of the Files area the plugin knows. When a person unpacks a zip and the folder (or the only folder
inside it) has one of the marker files at its root, the kernel tells them in the bell, and Files offers a button, to open
the plugin at that folder. Nothing is read and no code runs: only the names at the root are compared.

```toml
[[folder_profiles]]
id = "tiles3d"                 # identifier, unique in the plugin
label = "3D Tiles dataset"     # what the person reads (English), 1 to 80 characters
markers = ["tileset.json"]     # file names, any case; one is enough (1 to 8)
```

At most 16 profiles. The page of the plugin is opened with `msk.at = "profile/<id>/<folder id>?source=<plugin that holds the
folder>"`; it reads the folder with `msk.files` and the `source` (needs `files_read`, and `files_write` to add to it).

## `[[kpi]]`

| Key | Rule |
|---|---|
| `view` | the name of a view of the plugin, starting with `kpi_`; it must exist after the migrations, with a `tenant_id` column |
| `label` | required |
| `columns` | optional labels of the columns of the view |

Only the reporting role reads `kpi_*` views. A view may compare or combine columns, so a KPI of two counts is one view
(here the notes and, of them, the ones with no tag):

```sql
create view kpi_notes_health as
  select tenant_id, count(*) as notes, count(*) filter (where tag is null) as untagged
  from notes group by tenant_id;
```

with `columns = ["Notes", "Untagged"]` in the `[[kpi]]` entry.

## `[[nav]]`

Pages of an `app` in the navigation of the shell. At most 40 entries, two levels.

| Key | Rule |
|---|---|
| `id` | identifier, unique |
| `label` | 1 to 60 characters |
| `icon` | icon name |
| `place` | letters, digits, `-`, `_`, at most 64: where the app opens (`msk.at`); absent: the `id`. An entry with children and no `place` is only a group |
| `parent` | the `id` of another entry that has no parent |
| `permission` | a standard permission or a declared `[[user_permissions]]` key; the entry is shown only to who has it |

## `[[user_permissions]]`

| Key | Rule |
|---|---|
| `key` | identifier, unique, not `use`, `create`, `delete`, `share` |
| `label` | required |
| `description` | |
| `default` | bool, default `true`: given by the profiles that do not list the plugin |

Experimental, together with `ctx.can`.

## `[[service_keys]]`

Keys of outside services the plugin uses, shared with other plugins that declare the same `id`.

| Key | Rule |
|---|---|
| `id` | lower case letters, digits and `-`, at most 40, not starting or ending with `-` |
| `label` | required |
| `description` | |
| `address` | bool: the value is an address (a self-hosted model), shown whole; `http.fetch` may reach it |
| `scopes` | subset of `platform`, `tenant`, `personal`, not empty, no repeats; default all three |

## `[[config]]`

Settings the Administrator sets for the platform (Plugins › Configuration). Experimental.

| Key | Rule |
|---|---|
| `key` | identifier, unique |
| `label` | required |
| `description` | |
| `kind` | `text`, `number`, `bool`, `choice`, `secret` |
| `options` | required for `choice` |
| `default` | must fit the kind; not allowed for `secret` |
| `public` | bool, default false: the page of a public link may read it (`msk.publicConfig()`). **A `secret` cannot be public**: the manifest is refused |
| `scope` | `"platform"` (default: the Administrator, in Plugins > Configuration) or `"tenant"`: each tenant chooses its own value, the Tenant Manager changes it in the settings of the tenant. The logic reads the value of the tenant that runs the command in `ctx.config`. A tenant setting cannot be `public`. Needs `[requires] mosaikit = ">=1.2"` |
| `edit` | only with `scope = "tenant"`: key of a `[[user_permissions]]` whose holders may change the setting besides the Tenant Managers |

## `[publication]`

The plugin takes part in the review of publications on the Home (kernel 1.7). Needs `[requires] mosaikit = ">=1.7"`.

| Key | Type | Meaning |
|---|---|---|
| `can_publish` | bool | the logic answers the hook `can_publish` for an item of the plugin: `{ "ok": bool, "issues": [text] }`. The kernel asks before a request (and before a direct publication) and again before an approval; an item with issues is not published |
| `describe` | bool | the logic answers the hook `describe_publication`: `{ "becomes_public": [text] }`, shown to the reviewer |
| `on_change` | bool | the logic answers the hook `public_changed` when an item of the plugin is published, withdrawn or its public sheet changes: `values: { "op": "upsert" \| "delete", "reason": "publish" \| "unpublish" \| "withdraw" \| "sheet" \| "refused" }`, as the person who made the change. The answer is ignored and a failure is only logged; it is told after the change is made (use it to open or close a service, remove a record) |

The hooks arrive as `{ kind: "hook", hook: "can_publish" \| "describe_publication", resource, id, ctx }`, as the person who asks (the reviewer for the approval, who reads the item while the request is open). A plugin that does not declare the section is treated as ok.

`can_publish` may add `link: { "label": "Open the metadata", "route": "item/{id}/profile" }` (a place of a page of the plugin, as in `[[resources.links]]`): when the refusal reaches the Home, the message offers that button to people who can edit the item. The sentence around the issues is translated by the host; the issues stay as the plugin wrote them. The hook answer written with the Rust SDK (`Some(Values{..})`) is read as it is. Needs mosaikit >=1.9.

## `[[metadata]]`

Fields the plugin adds to the **metadata sheet** of its items (kernel 1.7; needs `[requires] mosaikit = ">=1.7"`). Every item has a base profile (`description`, `keywords`, `licence`, `contact_name`, `contact_email`, `contact_url`, `created`, `updated`, `language`, `bbox`); these come after it, with their own checks. The picture of the item is its card picture (`thumbnail`, see `ctx.set_thumbnail`), not part of the sheet.

| Key | Rule |
|---|---|
| `resource` | optional: the `[[resources]]` name the fields are for; without it, every item of the plugin |
| `fields` | 1 to 30 fields with the keys of a resource field (`key`, `label`, `kind`, `required`, `options`, `option_labels`, `multiline`); the kinds are `text`, `number`, `bool`, `date`, `choice`, `tags`, `bbox`; no `filter`, `group` or `references`; a key of the base profile is refused |

A `required` field has to be filled before the item is published (the kernel refuses with `metadata_incomplete`, at the request and again at the approval). The sheet is read and written with `GET` / `PUT /api/t/<tenant>/resources/<id>/metadata`. A visitor reads the **public version**: a copy taken when the item is published or a change of it is approved, so a draft is not exposed. While the tenant reviews publications of that kind, a change of the sheet of a public item waits for a reviewer like any other change; otherwise it is public at once, as a new version.

## `[[resource_provider]]`

An app lists, for other apps, things that are not resources of the platform: layers of a map server, records of a registry. One
table per kind:

```toml
[[resource_provider]]
kind  = "layer"      # identifier, unique in the app
label = "Layers"     # what the picker shows
icon  = "map"        # optional
```

The logic answers three commands, always run as the person who asks (a scheduled run and the ticket of a run keep the rights of
their owner, and no more):

| Command | Arguments | Answer |
|---|---|---|
| `resource.list` | `{ kind, q, limit, cursor }` | `{ items: [{ id, title, subtitle?, icon?, updated_at? }], next? }`: at most `limit` (200), only what the person may see |
| `resource.describe` | `{ kind, id }` | `{ title, subtitle?, description?, icon?, updated_at?, bbox?, attrs? }` |
| `resource.open` | `{ kind, id }` | `{ route }` (a place inside the app) or `{ url }` (`http` or `https`) |

A **reference** is `{ provider, kind, id }`; `provider` is the id of the app. The page of an app uses `msk.resourceProviders()`,
`msk.listProvided`, `msk.describeProvided`, `msk.openProvided` and the picker `msk.pickResource({ provider?, kind?, title? })`.
An app that keeps a reference says so with `msk.setRefs(itemId, refs)` (the whole list: it needs the write level on the item);
`msk.usedBy(ref)` answers «where is it used»: only the items the person sees, never their number otherwise. The platform stores
the references in an index and drops those of an item that is deleted.

## `[[public_commands]]`

Commands of the logic that **any holder of a public link** may run, read only, on the shared item. **Sensitive**: the
Administrator sees them in «What it asks» when the plugin is installed, and a tenant must turn on the policy «Public
commands» (off by default) before they work. Needs `[requires] mosaikit = ">=1.0"` (an older Mosaikit rejects the key);
`validate` warns when the range is missing, `--strict` fails. See [Logic](logic.md#public-commands) and
[Security](security.md#public-link-commands-review-checklist).

| Key | Rule |
|---|---|
| `name` | the command of the logic, identifier, unique |
| `description` | required: what a visitor can do with it, shown to the Administrator |
| `max_arg_bytes` | optional, 1 to 16384 (the default and the ceiling) |
| `write` | optional, default false. `true`: the command may also **insert** rows (an answer to a form, a vote) into the tables declared with `insert_for = "visitor"` in `[[tables]]`, and nothing else: never an update, a delete, a resource or another table. The manifest is refused when `write` is set and no table has `insert_for = "visitor"`. Shown in red to the Administrator; a link may call such a command 10 times a minute and a tenant 100 |

## `[[schedules]]`

Jobs a person may put on a timetable (a cron expression) and have run later, as that person, by an outside service. At most 8.
**Sensitive**: `validate` lists it among the permissions the Administrator reviews (the install screen shows it with the shell step of the feature). Needs
`[requires] mosaikit = ">=1.0"`; `validate` warns when the range is missing, `--strict` fails. The kernel keeps the registry (create, list, pause, resume, delete, take over, run now) and a worker fires the jobs when they are
due: it checks the rights of the author again, mints a run ticket for the one command, and pushes the run to the `target`. See
architecture §8.17.

| Key | Rule |
|---|---|
| `name` | identifier, unique in the plugin; what the UI sends when it registers a schedule |
| `command` | required: a command of `permissions.run_commands` |
| `targets` | optional: plugins of `permissions.run_targets` that the run of this schedule may also call, with all their `run_commands` (default: none) |
| `target` | required: the address of the service endpoint, `https://svc:8080/run`; its origin must be in `permissions.network`; no credentials in the address |
| `service_key` | optional: the `id` of a `[[service_keys]]` entry, sent to the target as a bearer key |
| `min_interval_minutes` | optional, default 15: the least minutes between two runs; the kernel floor is 5 and wins |
| `max_runtime_minutes` | optional, default 15, at most 60 |
| `max_per_tenant` | optional, default 10, at most 50: schedules of this name in a tenant |
| `resources_required` | optional, default `false`: a schedule must name the resources it is limited to |

The cron expression has five fields (`minute hour day-of-month month day-of-week`): `*`, numbers, ranges, lists and steps, no names.
It is read in the time zone of the schedule (one IANA name, e.g. `Europe/Rome`, chosen when the person registers it; UTC when none is
given). When the clocks go forward, a wall time that does not exist runs once, just after the gap; when they go back, a wall time
that happens twice runs once, the first time.

**The push.** The body is JSON: `tenant`, `user` (the author), `schedule`, `schedule_name`, `run`, `run_ref`, `plugin`, `command`, `args`,
`ticket`, `ticket_path` (`/api/run/<ticket>`) and `expires_at`. The service answers `2xx` at once (`202`) with `{ "run_id": "..." }` and
works in the background, calling the plugin with the ticket (`POST /api/run/<ticket>/call/...`) and ending with `DELETE /api/run/<ticket>`.
The kernel asks `GET .../runs/{id}` every 30 seconds for `{ "status": "running" or "succeeded" or "failed", "error"? }` (a `404` is a
failure). Without a `run_id` the run ends when the service ends the ticket. A run that is not over after `max_runtime_minutes` is `timed_out`
and its ticket is revoked. The ticket carries the one `command` of the entry and nothing else; the logic sees `ctx.on_behalf().schedule`.

A failed push, a failed run or a timeout counts as a failure: the next run is brought forward to a retry (5 minutes, doubling, at most 60)
when that is sooner than the timetable, and after 5 failures in a row the schedule is paused. A run that is missed because the kernel was
down is skipped, unless the schedule was registered with `catch_up_once`: then it runs once.

## `[[assistant_tools]]` and `[assistant]`

Tools the AI assistant and the MCP server may call for the plugin (at most 16; `mosaikit-plugin new` writes list, create and update tools for the first resource, and `validate` tells a plugin with resources and no tools). A tool points to a command of the
plugin logic and runs with the rights of the person (role, ACL, RLS), never more. The texts are for the model: write
them in English, they are not translated. Offered to the model as `<plugin short name>__<name>`.

```toml
[[assistant_tools]]
name = "search"                      # identifier, unique in the plugin
description = "Finds notes by text"  # what it does and when to use it (at most 600 characters)
command = "search_notes"             # a command of the plugin logic
input_schema = { type = "object", properties = { q = { type = "string" } }, required = ["q"] }

[[assistant_tools]]
name = "create"
description = "Creates a note"
command = "create_note"
write = true                         # the person confirms before it runs; an MCP token needs writes turned on

# a tool on a resource: the generic CRUD of the kernel, no code in the plugin (and no `command`)
[[assistant_tools]]
name = "list_notes"
description = "Lists or searches the notes the person can see. Use q to look for words."
resource = "notes"                    # a resource of the plugin
action = "list"                       # list, create or update; create and update are always writes

[assistant]
prompt = "Notes are markdown; tags are lower case."   # domain context, at most 2000 characters
```

## `[search]`

`command = "<name>"`: a command of the logic (a plain identifier, no dots) that adds results to the search of the
shell. It receives `{ "q": "..." }` and answers `{ "results": [{ "id", "snippet" }] }`. Experimental. Not for layouts and
languages.

## `[extends]` and `[extension]`

For `kind = "extension"`: `[extends] plugin = "<id>"`, `min_version = "MAJOR.MINOR.PATCH"` (default `0.0.0`);
`[[extension.fields]]`, `[[extension.actions]]`, `[[extension.tabs]]`. Details in
[Extensions and layouts](extensions-layouts.md).

## `[language]`

For `kind = "language"`: `code` (two or three lower case letters, not `en` or `it`) and `name` (at most 60 characters).

## `[i18n.<lang>]`

Translations of the manifest. `<lang>` is two or three lower case letters, not `en` (English is the manifest itself).
Every key is optional and falls back to English; a key that names something the manifest does not have is an error,
and no text is longer than 300 characters. **When you remove or rename a field, a resource, a KPI view or a
permission, remove it from every `[i18n.<lang>]` too** (the template translates its sample fields in `it` and `es`):
`validate` fails with `i18n.es: field 'inventory.status' does not exist`, which names the language and the field.

```toml
[i18n.it]
name = "Note"
description = "Note personali e condivise"
label = "Note"                       # the contribution label
[i18n.it.resources.notes]
label = "Note"
fields = { title = "Titolo" }
options.tag = { personal = "personale", work = "lavoro" }
[i18n.it.kpi.kpi_notes_by_tag]
label = "Note per tag"
columns = { notes = "note" }
[i18n.it.permissions.export]         # a [[user_permissions]] key
label = "Esportare"
```

Also: `details`, `nav.<id>`, `config.<key>` and `service_keys.<id>` (`label`, `description`),
`extension = { fields = {...}, actions = {...}, tabs = {...} }`. The values of fields stay identifiers; a plugin that
translates stored values converts them with a migration. The shell sends its language with every request
(`Accept-Language`). `validate --strict` requires a declared language to cover everything the English manifest has.

## Files of the package

```
plugin.toml  logic.wasm  migrations/NNN_name.sql  ui/**  media/**  layout/**  lang/**
```

Migrations are `NNN_name.sql`, numbered from 001 with no gap or duplicate ([Data](data.md)). Paths are safe relative
paths on every platform. Limits of a package: [Packaging and signing](packaging.md).
