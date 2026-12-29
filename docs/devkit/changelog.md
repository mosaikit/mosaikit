# Changelog and compatibility

## Since 1.0.0 (current release: 1.0.5)

- Fixed: the `ui/src/main.ts` that `mosaikit-plugin new --model` writes could leave a page blank when the page was drawn twice (at the start and when the host sends the context) and the first draw finished last: it cleared the page of the second. Every draw now works in a box of its own. `main.ts` is yours, so a plugin made earlier keeps the old file: replace the `open` function with the one of the template (`crates/plugin-cli/templates/model/ui/src/main.ts`).
- New: the model of `mosaikit-plugin gen` has the view `calendar` (a month grid placed by `calendar_field`, else `due_field`, else the first `date` field); `mosaikit-plugin wizard` offers it for an entity with a date.
- New: `[brand] landing` and `tenant_directory` in `branding/brand.toml`: a landing page of the product at `/`, a tenant picker (`/picker.js`) and who is listed on the sign-in page; organizations are found by typing their exact name (kernel 1.7).
- New: `[[resource_provider]]` and the commands `resource.list`, `resource.describe`, `resource.open`; `msk.pickResource`, `msk.setRefs`, `msk.usedBy` and the index «where is it used» (kernel 1.7).
- New: `[publication] on_change = true`: the logic answers the hook `public_changed` when an item is published, withdrawn or its public sheet changes (kernel 1.7).
- New: `[[resources.links]]` (a link of the app in the details panel of an item) and `link: { label, route }` in the answer of `can_publish` (a button in the refusal that opens the page where the item is completed); the sentence of the refusal is translated (kernel 1.9).
- New: `[publication]` with `can_publish` and `describe`: the plugin takes part in the review of publications on the Home (kernel 1.7).
- New: `public_read = false` and `listable = false` on a `[[resources]]` type: it is never readable by a visitor, never listed on the Home and cannot be published (kernel 1.7).
- New: `[map]` in `branding/brand.toml` (`tiles`, `attribution`, `max_zoom`): the source of the tiles of the map where an area is drawn; default OpenStreetMap (kernel 1.7).
- New: visitors of a tenant are limited per address and per minute (`visitor_rate_per_minute`, `MOSAIKIT_VISITOR_RATE`, default 300) and the catalog has an `ETag` and `Cache-Control` (kernel 1.7).
- New: `msk.listing.get(id)` / `set(id, on)`: "Anyone, listed in the Home" as a state of its own, apart from `msk.publicLink` (the secret link is never listed) (kernel 1.7).
- New: `[fonts]` (`display`, `mono`: woff2 files served by the platform) and `[theme]` with `[theme.light]` / `[theme.dark]` (a palette of the product for the shell, checked for contrast, the default theme of the platform) in `branding/brand.toml` (kernel 1.7).
- New: `[[metadata]]`: fields a plugin adds to the metadata sheet of its items (base profile: description, keywords, licence, contact, dates, language, area); `required` ones are needed before publication; the public version of the sheet follows the publication (kernel 1.7).
- New: `ctx.set_metadata(id, data)`: a plugin writes fields of the metadata sheet of its items (base profile and `[[metadata]]` fields); the other fields stay, `null` removes one (kernel 1.11.1).
- New: `ctx.set_attrs(resource, id, attrs)` and `ctx.set_thumbnail(id, data)`: a plugin that keeps its metadata in tables of its own refreshes the filter values and the card picture of an item outside the save of the item (kernel 1.7).
- New: field kinds `tags` (a list of words) and `bbox` (a box `[west, south, east, north]`); `filter = true` also on `number`, `date`, `tags` and `bbox` (a from-to range, tags with a search box, a box that intersects); `group` puts the filters of an app in collapsible panels on the Home (kernel 1.7).
- New: `filter = true` on a `choice` or `bool` field of `[[resources]]`: the field becomes a filter of the app on the Home (kernel 1.6).
- New: `references = "<resource>"` on a `text` field of `[[resources]]`: the kernel refuses a value that is not the id of an item the person can read.
- New in 1.0.2: the Dev Kit is the only download for a plugin and for a product. `mosaikit-product ... --base <version>` downloads the Base from the release `v<version>`, checks it against the signed `SHA256SUMS` and keeps it in a cache; `mosaikit-plugin new` takes the SDK and the UI package from the kit by itself.
- New in 1.0.3: `[bootstrap.idp_demo]` in `distribution.toml` and `[docker] keycloak = true`: the Docker release of a product runs Keycloak with a sample tenant that signs in through OpenID Connect.
- New in 1.0.5: `mosaikit-product build desktop` and `build docker` take the Base of the Dev Kit when `--base` is not given; `validate`, `dev` and `test` do the same when the product keeps official plugins. The PDF manuals and a presentation are attached to every release (`cargo xtask docs`).
- New: `mosaikit-product` (`crates/product-cli`): `new`, `validate`, `dev`, `build desktop|docker|k8s`, `sign`, `doctor`, `test`.
- New in `distribution.toml`: `[product] base`, `[defaults]`, `[locked]`, `[languages]`, `[bootstrap]`, `[database] extensions`, `[about]` (architecture `14.4);
  `mosaikit-server check-distribution`; `about` in `GET /api/brand`.
- New: the kit archive has `plugin-testing/` (`@mosaikit/plugin-testing`: `signIn`, `openPlugin`, `expectAccessible`) next to `plugin-api/`; `npm install --install-links <kit>/plugin-testing` in a product or plugin folder; the package ships compiled JavaScript (`dist/`).
- Changed: `mosaikit-plugin validate --strict` refuses a manifest without `[requires] mosaikit` (a warning without `--strict`).

## Versions at a glance

One version number for the whole kit, on the cadence of the platform (decision D6 of the plan). The packages that carry
the plugin API also have a version of their own, with a changelog.

| Piece | Version | Changelog |
|---|---|---|
| Mosaikit (platform) | 1.0.5 | [CHANGELOG.md](../../CHANGELOG.md) |
| Dev kit (`mosaikit-plugin`, `mosaikit-product`, this documentation) | 1.0.5 (the version of the platform) | [crates/plugin-cli/CHANGELOG.md](../../crates/plugin-cli/CHANGELOG.md) |
| Plugin API | 1 | architecture §8.11 |
| Logic ABI | 1 | architecture §8.3 |
| SDK `mosaikit-plugin-sdk` | 1.0.0 | [crates/plugin-sdk/CHANGELOG.md](../../crates/plugin-sdk/CHANGELOG.md) |
| UI package `@mosaikit/plugin-api` | 1.0.0 | [ui/plugin-api/CHANGELOG.md](../../ui/plugin-api/CHANGELOG.md) |
| Test helpers `@mosaikit/plugin-testing` | 1.0.0 | [ui/plugin-testing/CHANGELOG.md](../../ui/plugin-testing/CHANGELOG.md) |
| Package format `.mskp` | 3 | architecture §8.5 |
| Manifest | v3 | [Manifest reference](manifest.md) |

## Updating the kit

`mosaikit-plugin self-update` brings an installed kit to the latest release (see [Releasing the kit](releasing.md)). Every
release has release notes with a **Breaking changes** section (a `### Breaking changes` heading in the changelog of the
component that breaks); `self-update` shows it and asks for `--yes` when it is not empty or the major version changes.
Each release also carries `COMPATIBILITY.md`, generated from the manifests.

## Which versions work together

| Plugin built for | Platform | SDK | UI package | Result |
|---|---|---|---|---|
| plugin API 1, `[requires] mosaikit = ">=1.0, <2"` | 1.x | 1.x | 1.x | works |
| plugin API 1 | 1.x | newer 1.x | newer 1.x | works: a minor version adds, a patch fixes |
| plugin API 2 | 1.x | | | refused: `plugin_incompatible` (the platform speaks API 1) |
| plugin API 1 | a platform that speaks API 2 | | | the host speaks every API up to its own, so it keeps working |
| a UI package newer than the shell's API | older shell | | | `incompatible_api`, the page may show its own message |
| no `[requires]` | any | | | works on any version: a warning, and no protection on upgrade |

Rules:

- A plugin declares `[requires] mosaikit` (a range) and `api` (an integer). The kernel refuses a plugin outside the range
  or built for another API, with one error that names both ([Troubleshooting](troubleshooting.md)).
- The plugin API is an integer that grows only with a breaking change. A release of Mosaikit that changes it raises the
  SDK and the UI package together. The host speaks every API up to its own; a plugin built for a newer one is refused with
  `incompatible_api`; a host or a plugin that predates the handshake counts as API 1.
- The keys added to API 1 without a bump (`[[config]] public`, `[[public_commands]]`, `permissions.run_commands`, `[[schedules]]`, `permissions.directory`) need `[requires] mosaikit = ">=1.0"`:
  an older kernel rejects the manifest, which is the intended fail-closed behaviour.
- A kernel that does not know `[requires]` rejects the manifest (unknown keys are refused): release the kernel that reads a
  key before the first plugin that uses it.
- Build the logic with the SDK of the major version of the API you declare, and pin the UI package with `^1.0.0`.

## Deprecation rule

A deprecated item (manifest key, SDK function, UI export or event) **stays for one major version** of the API, is marked
`@deprecated` (or `#[deprecated]`) with what replaces it, logs a warning in development where it can (the kernel does for
manifest keys), appears in the changelog of its package, and is removed in the next major version.

### Deprecated in API 1

| Item | Replace with | Removed in |
|---|---|---|
| manifest key `abi` | `[requires] api` | API 2 |
| manifest key `min_kernel` | `[requires] mosaikit = ">=1.2, <2"` | API 2 |
| the `theme` event | `context` (`msk.onContext`) | API 2 |
| the emoji `[contribution]` (now optional) | `name` and `icon` | API 2 |

## Experimental in API 1

Part of the surface has kernel tests but no official sample plugin yet, so API 1 does **not** promise it will stay as it
is until a sample (or a template of the kit) uses it. A change to one of them is announced in the changelog of the
package, with the deprecation rule applied when a distribution relies on it. Experimental:

- `[[config]]` and `ctx.setting`
- `[[user_permissions]]` and `ctx.can`
- `[permissions] calls` and `plugin.call` (`ctx.call_plugin`)
- `ctx.notify` and `msk.notify`
- `network` and `http.fetch`
- `script_eval`
- `[search]`
- the `command` actions of an extension
- `CrudOptions.panel`
- `Resources::create` and `Resources::delete` of the SDK (`resource.create`, `resource.delete`)
- `msk.web` (permission `web`)
- `[[config]] public`, `[[public_commands]]`, `msk.publicConfig`, `msk.publicCall` and `ctx.link_resource()` (public link pages)
- `permissions.run_commands` and `ctx.on_behalf()` (calls on behalf of a run, with a run ticket)
- `permissions.run_targets`, `[[schedules]] targets` and `ctx.runs()` / `runs.mint` (a run that reaches other plugins with one ticket)
- `[[schedules]]` (jobs on a timetable, registered by people; the kernel keeps the registry and a worker runs them: it checks the rights of the author again, mints a run ticket for the one command and pushes the run to the service; `ctx.on_behalf().schedule` tells the logic that a schedule started the run)
- `permissions.directory`, `ctx.directory()` and `msk.directory.search` (search the people and groups of the tenant)
- `msk.band` (the contextual top band for a resource on the full page; no permission); the field `back` (an arrow in the top bar that returns to the list)

The `insights` example now uses `[search]` and `note-priority` the `set` actions of an extension; architecture §8.11 still lists them as experimental until the owner takes them off the list (a decision for a release, not for these documents).

## Changes by package

Read the changelog of each package when you upgrade. In short, for the first release:

- **SDK 1.0.0** — `Error` is a struct with a code (`Error::coded`); `Ctx` is `#[non_exhaustive]`; `abi`, `Registry` are
  `#[doc(hidden)]`; `Values::bool` reads `true`, `1`, `yes`. Unreleased: `Ctx::files()` (needs `files_read`); host
  errors keep their `code`; `ctx.public`, `ctx.link_resource()` and `MockHost::as_public` (public commands).
- **`@mosaikit/plugin-api` 1.0.0** — the version handshake (`API_VERSION`, `msk.api`, `isIncompatible`), typed `ErrorCode`,
  `HostEvents`, explicit exports (`Bridge`, `applyTheme`, `emptyArt`… are no longer exported), `ResourceMeta`.
- **`mosaikit-plugin` 1.0.0** — `new` (variants, examples), `build`, `test`, `validate --strict`, `pack`, `sign`, `keygen`,
  `install`, `doctor`, `dev`.
- **`@mosaikit/plugin-testing` 1.0.0** — `startDevServer`, `attachDevServer`, `signIn`, `openPlugin`, `createItem`, the axe
  helpers.

## This documentation

Written for plugin API 1 and kit 1.0.0. When a release changes the API, this page gets a row in the tables above, the
affected documents change, and the Italian versions follow.
