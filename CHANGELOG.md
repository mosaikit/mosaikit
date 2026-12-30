# Changelog

What changes from one version of Mosaikit to the next. The shell shows the section of its own version
in Help › What is new (one `## <version>` heading per version, `- ` items, `### ` groups), in the
language of the person: this file in English, [CHANGELOG.it.md](CHANGELOG.it.md) in Italian (keep them
in step).

## 1.12.2

### Home

- The cards of the Home show the icon of the app as the sidebar does (the Lucide name of the manifest); apps whose old icon is an emoji no longer show a puzzle piece.

## 1.12.1

### Home

- The picture of a card no longer flashes the cover of the app: a soft skeleton shows while it loads and the picture fades in. The first cards load at once, and a picture with a version in its address is cached for a year.

## 1.12.0

### Home

- The cards of the Home have the style of the cards of Sites: 284 px wide, a picture of a fixed height (the cover of the app when the item has none: colour of the app, soft waves and its icon), the icon of the app before the name, the description on at most three lines (cut, with a tooltip of the whole text), the footer fixed at the bottom, softer shadows and corners, and a light that follows the pointer. The selected card stays highlighted while the details panel is open.
- The Home entry of the sidebar shows how many items the person sees; the badges of the apps follow the items made or deleted inside the apps (no need to reload).
- The details panel always shows the defaults of an item (description, dates, language, owner as contact) even when the sheet was never filled.

### Metadata

- The description is a property of the item itself, no longer a field of the metadata sheet: the card, the details panel, the search and the feed (`dct:description`) read it from the item. Descriptions of items made before are copied to the Home in the background (PostgreSQL).
- The dialog to edit the metadata is easier to fill in: sections with icons and hints, keywords as chips, ready-to-pick values for language and licence, a Today button for the dates, defaults to start from, and a bar with how many fields are filled.

### Plugins

- A plugin can write the metadata sheet of its items (`ctx.set_metadata`): base profile and `[[metadata]]` fields, merged with what is there and checked as when a person saves the sheet. The Home filters on the sheet then work for items that a plugin keeps in tables of its own.
- `@mosaikit/plugin-api` offers the cover of the Home for items without a picture (`appCover`, `appHue`) and a description on at most three lines with a tooltip (`clampedText`).

### Fixes

- Shell at `/app/` under a landing page: a link that is only a hash (the public items on the sign-in page, the Home button of the sidebar) stays in the shell instead of leading to the landing page.

## 1.11.0

### Landing page

- The default distribution has a landing page at `/` in the style of the default theme, describing what Mosaikit does, with the organization picker when the platform has two or more organizations (English and Italian, light and dark).

### Home filters

- The Home filters on the metadata sheet of the items, in panels by subject (Description, Licence, Contact, Time, Area): keywords, language, licence, contact, created and updated dates, area on a map and a word to find in the description. A filter is offered only when some item has a value for it, and every panel starts closed (the choice is remembered). An app can offer the fields of its own sheet (`[[metadata]]`) as filters with `filter = true` and a `group` (choice, yes/no, number, date, tags), shown once the app is chosen. A `[[metadata]]` field cannot repeat a field of the base profile (use the base one) nor another of the same table. Names of groups, fields and values can be translated in the manifest (`filter_groups`, `metadata`, `metadata_options`).

### Fixes

- With a landing page, `/t/<tenant>` leads to the shell at `/app/`, and an address `<host>/#/...` (a link in an e-mail, a bookmark) leads there too.

## 1.10.0

### Pages

- The Home stays the one of the product: a tenant no longer composes it. In Tenant settings › Identity and appearance › Pages a Tenant Manager adds pages of their own, composed with the same blocks and templates, each with a name. Above the banner of the Home a row of pills leads to every published page, with a first pill back to the Home (the row shows only when there is a page); the pill of the page you are on is marked. What a tenant had composed for the Home becomes the page «Welcome».
- The sign-in page hides the selector of the organization when the address names it or there is only one; the organization remembered from the last sign-in is still shown in the selector.

### Home and sidebar

- The badge of the sidebar is on every app and counts the items of the person in it (a visitor: the items published in the app), no longer the apps of a group.
- The details panel of an item starts with «Open» when its app declares how to open it (Maps, Dashboard and Sites do), also for a visitor; «Go to the item» leads to the page of the app where it is. The panel has the same header height as the other two.
- The picture of an item shows on the cards, in the list and in the details panel; items made before pictures were kept get theirs copied by the server.
- The names of the apps on the cards, in the details and in the lists of the Home follow the language of the person.
- A resource link of an app can be marked `open = true`: it is the way to open the item itself.

### Look

- The dark theme of Mosaikit has lighter bluish surfaces, a sidebar that is not black, a visible search field and stronger borders.

## 1.9.1

### Fixes

- The sign-in page hides the organization selector when the address names it (`#/login/<organization>`), as it already did when the platform has a single organization: the form takes less room and the sign-in still carries the organization.

## 1.9.0

### Apps

- An app can add links to the details panel of its items (`[[resources.links]]` in the manifest, with a label that can be translated and an optional condition): they open the item in a page of the app, for example the sheet of metadata the app keeps itself.
- The page editor (Tenant settings › Identity and appearance › Pages) checks every field with the rules of the server: a wrong value is marked on its field with the reason, the block is marked, a list names «Button 1 › Address» and so on, and saving is disabled while there are errors.
- The preview of the page editor shows the whole page, read only, as people see it: the Home with its banner and catalog, the sign-in page with its form, with the draft in the place of the published page.
- The page editor has three panes with the same header and resizable widths: the components (a palette to drag from and the blocks in order, with a menu when folded), the preview (click a block to change it, drag a component where the drop zone shows) and the settings of the selected block. On a narrow window the panes stack.
- New blocks for the Home and the sign-in page: banner, columns, links and note. The part the product draws itself (the catalog of the Home, the sign-in form) is a row that can be moved above or below the blocks, and the introduction of the product can be hidden. Ready-made page templates start a page in one click.
- The side panel of the sign-in page can be changed: colours, title, text and up to four lines with a tick.
- Top bar: ready-made templates for its items (System) and ready-made patterns for the image under the bar (Tenant settings).
- The list of sections of a settings page can be folded with a button in the header; the choice is kept.
- When a product brings a default page (`[pages]`) and the tenant has none of its own, the editor and the preview start from that page, with a note; nothing is stored until the manager saves.
- When an app refuses a publication (`can_publish`) it can say where to complete the item (`link: { label, route }`): the message shows a button that opens that page. The sentence of the refusal is now translated.

## 1.8.0

### Product

- A product can bring default pages for the sign-in page and the Home: `[pages]` in `brand.toml` (`login`, `home`, files `pages/<name>.json`, language variants `pages/<name>.<lang>.json`). They are used while a tenant has published no page of its own.

## 1.7.3

### Product

- A product with a landing page: the shell served at `/app/` talks to the API at the root (it used the address of the page, so the sign-in page showed «No organization available»).

## 1.7.2

### Public Home

- The publication hooks `can_publish` and `describe_publication` also work when the plugin is written with the Rust SDK (its answer `{ "values": ... }` is read as the answer of the hook, so a refusal of `can_publish` is no longer ignored).

## 1.7.1

### Public Home

- A folder with an `index.html` is shown as a website: the public feed item carries `site.index` (the page to open) and the details panel says so and how to publish it (a public link of the folder).
- The count of visitor requests is kept per running app, not per process.

## 1.7.0

### Public Home

- A product can bring its own landing page at `/`, a tenant picker (`/picker.js`) and a directory of its organizations (`tenant_directory`: all, opt-in or none). The sign-in page asks for the organization by name; after signing in the person returns to the page they asked for, and OIDC sign-in lands on the Overview.
- Publications can be reviewed: a Tenant Manager turns review on, chooses the reviewers, and a publication, or a change to a published item, waits for a decision on the new Reviews page (entry with a badge on the icon bar). The decision is notified and logged.
- A resource type can be hidden from visitors (`public_read = false`) or kept off the Home (`listable = false`). «Anyone, listed in the Home» is a state of its own, apart from the secret public link.

### Filters, details and metadata

- The filters of an app are no longer limited to choice and yes/no: tags, number and date ranges and a box on the map can be filtered, grouped in collapsible panels (`filter = true`, `group = "..."` in the manifest).
- A plugin can refresh the filter values and the picture of an item outside its save (`set_attrs`, `set_thumbnail`); a save leaves those values alone.
- Every item has a metadata sheet: description, keywords, licence, contact, dates, language and area, plus the fields an app declares with `[[metadata]]` (a required field blocks the publication). Visitors see the public version, which follows the publication. The Home search reads the description and the keywords.
- The area is drawn on an OpenStreetMap map (a toggle turns drawing on; the rectangle can be moved and resized), in the sheet and as a filter of the Home.
- A click on a card of the Home opens a details panel on the right, over the list, with every metadata field and the map of the area. Its header lists the actions: go to the item, edit the metadata, publish it on the Home or take it off. The three-dot menu of the cards is gone.

### Folders, feed and traffic

- A published folder is public with the folders below it or for its own level only, and a file that lands in it (upload, move, copy) says that it becomes public. A visitor sees the files of a public folder in the details panel, downloads them one by one or the folder as a ZIP.
- Service keys (Tenant settings › Sharing) give a machine a feed of the public catalog, with changes and tombstones, and an optional signed webhook; an app can be told with the hook `public_changed` (`[publication] on_change = true`).
- Every public item has a page for search engines (`/t/<tenant>/i/<id>`, with canonical address, Open Graph and JSON-LD) and every tenant a sitemap and a robots.txt; `/t/<tenant>` leads to its Home.
- A tenant can let people create an account from the sign-in page: by request (a Tenant Manager approves) or open, with an optional list of email domains and the address confirmed first.
- An app can list things of its own for other apps (`[[resource_provider]]`): a picker, references on items and «where is it used».
- A Tenant Manager composes the sign-in page and the Home with blocks (heading, text, button, cards), per language, with a draft, a preview and a publication, and chooses a background; no free HTML or CSS.
- Visitors are limited per address (`visitor_rate_per_minute`, default 300) and the catalog of the Home is cached (ETag, `Cache-Control`).

### Branding

- A product can set the tiles of the area map (`[map]` in `brand.toml`: tile address, credit, maximum zoom).
- A product can ship its fonts (`[fonts]`, `.woff2` up to 1 MB) and a colour theme (`[theme]` with a light and a dark set, checked for contrast) in `branding/brand.toml`; the theme is installed as a platform theme.

## 1.6.0

### Public access

- A tenant can open the same Home to people who are not signed in (Tenant settings › Sharing › Public access, off by default). A visitor sees the same sidebar, search and Home as a member, with only the published items and a «Sign in» button; a member sees their own items, the ones shared with them and the published ones.
- The Home is now a catalog of tiles (Mine, Shared with me, Public) with a collapsible filter panel: source, app, kind, owner, visibility, update date and size, with counts, chips and sorting. Members can switch back to the dashboard.
- Publish an item from its menu on the Home or from the Share dialog («Public on the home»). Publishing a folder publishes what is inside it, also what is added later; the dialog says how many items become public. The owner or whoever has the manage level publishes and withdraws.
- A Tenant Manager sees the published items (search, app filter, pager) and may remove one as an exception, giving a reason: the owner is notified, the removal is logged, the item is not deleted. The tenant can allow only Tenant Managers to publish.
- A plugin is open to visitors only when its manifest says `public_read = true`; Notes does. All other plugins and every management page stay closed to visitors.
- A plugin can add filters of its own to the Home: a choice or yes/no field with `filter = true` in the manifest. They show when one app is chosen (Tasks: priority, done; Bookmarks: favourite; Snippets: kind; Announcements: level). Items show them once saved again. An item with a thumbnail field shows its picture on the card.
- The Home has two entries on the rail: Home (the catalog, open to visitors) and Overview (the page of a signed-in person, where signing in lands). Signing out leads to the public Home without a flash of the sign-in page; the sidebar keeps its open or closed state.
- Cards show a cover in the colour of the app, the kind, size, date and the owner (not shown to visitors); long texts have a tooltip with the whole text. A signed-in person can also filter by source (mine, shared with me, public).

## 1.5.8

### System › AI assistant

- The models of a provider can be loaded before saving: with the address (and the key) typed, the list comes at once when the field is left, or with the button next to the address. The saved key is used only for the saved address, never sent to another one.
- The separate "Default model" field is gone. In "Models people may choose" each row has a "Default" radio and an "Allowed" box: exactly one model is the default and it is always allowed. When the provider cannot be asked, the default is written by hand in the same box.
- The failure of the models (for example "the provider is not reachable: error sending request for url ...") is shown next to the address, with the hint that an OpenAI-compatible server such as Ollama usually has an address ending in /v1.
- The settings page says how many tenants have the plugin "AI assistant" on (or that it is not installed, or off everywhere), and the Plugins page of a Tenant Manager says when the assistant is set up but its plugin is missing or off for the tenant: the assistant icon is in the top bar only when both are true.

## 1.5.7

### Fixes and small additions

- Stopping the desktop program (tray "Quit", Ctrl+C or Ctrl+Break in headless mode, a service stop) no longer waits for ever for the connections of an open browser page: the servers wait 8 seconds for them, close what is left, and go on with the database and the sidecars (before, a signed-in page kept the stop waiting for as long as the page stayed open).
- A window tells the person that the program is shutting down: the current step (closing connections, closing the database, stopping each sidecar, with n/N) and the seconds that went by, until the program has stopped and the computer can be turned off. In headless mode the same steps are log lines.
- A sidecar is always stopped with everything it started (a launcher script, a JVM, a proxy), and if the program ends in any other way (killed from the task manager, a crash) Windows ends the sidecars with it: none stays behind as an orphan. The PostgreSQL of the embedded database is not one of them: it keeps running and the next start finds it.

## 1.5.6

### Features

- A product brings its own release notes for the "What is new" section of the About dialog: `[about] changelog = "CHANGELOG.md"` (English) and `changelog_it = "CHANGELOG.it.md"` (Italian, optional), files inside the folder of `distribution.toml` with the same format as this file (`## <version>` headings, `- ` items, `### ` groups). The dialog looks the section up by the version of the product (`[product] version`), in the language of the person; without the files nothing changes. `mosaikit-product build` copies them next to `distribution.toml` (desktop and Docker) and `validate` warns when the file has no section of the current version.

### Fixes and small additions

- The title "What is new in version ..." of the About dialog and the notes now use the version of the product, the same as the first line of the dialog (before, the title could show the version of the brand).

## 1.5.5

### Features

- The desktop program can run without interface, for a Windows service, a container or a server session: `mosaikit --headless` (or `MOSAIKIT_HEADLESS=1`). No tray icon, no splash window, no message box and no browser: errors go to the log and to the exit code (1 after a failed start, 0 after a clean stop). Ctrl+C, Ctrl+Break, closing the console, logoff and shutdown (on Windows), `SIGTERM` and Ctrl+C (elsewhere) stop the kernel, the database and then the sidecars in the same orderly way as "Quit" in the tray menu. See "Running as a Windows service" in the Administrator guide.

## 1.5.4

### Fixes and small additions

- The shell and the plugin API work on a page served over plain HTTP from an address that is not `localhost` (for example `http://10.0.0.5:49080` on a LAN). Before, the page stayed blank after signing in, because browsers define `crypto.randomUUID` only in secure contexts. A UUID is now made with `crypto.getRandomValues` where `randomUUID` is missing, and copying a link or a text falls back to a hidden field where `navigator.clipboard` is missing.
- Administrator guide: new section "Serving over plain HTTP" with what stays out of reach without HTTPS.

## 1.5.3

### Features

- A distribution can hide an official app from the sidebar: `[[plugin_labels]] hidden = true`. The app stays on in the tenant and works as before (the AI assistant keeps its button in the top bar); a layout of the tenant that lists it does not bring it back.
- A distribution can give an official app a section in the Tenant Manager's settings: `[[plugin_labels]] settings_page = "<place>"`, like `share_page`.
- AI Assistant 0.2.0: the key of the tenant (provider, model, key, «Use the platform key») is a section «AI Assistant» of the Tenant Manager's settings, next to the Administrator's one, shown only when the Administrator allows it; it is no longer in the Tokens and settings tab of the panel.
- AI assistant, for small local models: an optional argument sent as `null` is left out instead of failing («argument 'q' must be string»), and the list tool of a resource takes `fields` (a list, or a text of names) to return only those fields of each item; without it the hidden long fields (a map's configuration, the messages of a chat) are left out.

## 1.5.2

### Features

- OIDC roles as a table: in Sign-in › Where roles come from, with **Managed by the identity provider**, a table of the roles of the provider maps a value of the token (a role or a group, as the token carries it) to Tenant Manager or User, rows added and removed. The claim of the roles sits with the table. It replaces the two fields of groups; saved configurations show up as rows, and the API still takes `manager_groups` and `user_groups`.
- Sign-in tab in sections: where roles come from (with the roles of the provider), groups of the provider in Mosaikit (the claim of the groups sits under the switch, and takes nested claims such as `resource_access.my-client.groups`), and claims of the token.
- New tenant with a provider (OIDC): the Roles step asks the roles of the provider (at least one value that makes a Tenant Manager), or, with roles managed in Mosaikit, only the usernames of the initial managers. The name of the step stands out in the wizard.
- The log says when the claim of the roles is not in the ID token of the provider (the usual cause of a Tenant Manager signing in as a User), listing the names of the claims it has, never their values.
- Test of the sign-in (Sign-in tab › **Test the sign-in**): the Administrator signs in at the provider in a window of its own and Mosaikit shows the claims of the ID token, the username, the role and the groups they would give. Nobody is signed in and nothing is saved.
- Tenants with an identity provider: the Administrator's people tab has no «New Tenant Manager» and no password reset, and with the roles from the provider the role is read-only (also for the Tenant Manager; the server refuses with `oidc_roles`). Suspending a person still works.

## 1.5.1

### Fixes and small additions

- Sign-in honours a `return` parameter of the page address (`?return=%23%2Ft%2Falfa%2Fp%2Fx`, same origin only): after signing in the person lands on that page instead of the tenant home.
- OIDC roles: a claim of its own for the roles (Sign-in › Claims of the token › Roles; empty: the claim of the groups), and a claim name with dots walks into nested objects (`resource_access.my-client.roles`).
- New tenant with a provider (OIDC): no local Tenant Manager is asked. The third step chooses where the roles come from: the groups of the provider (at least the group of the Tenant Managers) or Mosaikit, naming the usernames or the groups that become Tenant Manager at their first sign-in; after that the Tenant Managers give the roles.
- Plugin API: `ctx.resources().visibility(ids)` gives the platform's visibility (Private, Shared, Organization, Public) for items a plugin read itself, so its own lists show the same exact badge as the catalog. Additive.
- Bookmarks 0.7.0 (mosaikit-plugins): a public link on a bookmark opens a page with its title, picture, note and address, and a button that opens the site in a new tab.
- Documents (mosaikit-plugins): the Share button of a file or a folder opens a page with a table of ticks for each person or group (Read, Edit, Manage, Download), the people picker and the public link, instead of the dialog.

## 1.5.0

### New plugins and apps

- AI Assistant 0.1.0 (mosaikit-plugins): a chat with the assistant of the platform, in a side panel of the shell and as an app of the Work group. Saved chats, files in a question (images, PDF, text), voice, a model chooser, streamed replies the person can stop, and tokens for outside AI clients.
- The assistant acts as the person: the apps declare `[[assistant_tools]]` (list, create and update on a resource, no plugin code) and `[assistant]`; Notes, Tasks, Bookmarks, Contacts, Calendar, Projects, Announcements and other apps ship them. A change is shown in words (app, title, label and value of each field) and happens only after the person confirms; a refused write is in the Log.
- MCP server with OAuth 2.1 (metadata, registration, PKCE, consent page, tokens with refresh): outside AI clients use the same tools with the rights of the person. Providers: Anthropic, OpenAI and OpenAI-compatible servers (a local Ollama included); System > AI assistant chooses the model from the list of the provider.
- Plugins: `msk.assistant` in the plugin API (for the AI Assistant plugin only) and the `[[assistant_tools]]` and `[assistant]` manifest keys (additive, plugin API 1 unchanged).

### Features

- Restricted access: the Tenant Manager can limit a person or a group to one app, or to one item of an app (Settings › Identity and appearance › Navigation › Restricted access). The person gets the app without the sidebar or the Home, and the server refuses everything else.
- Plugins carry their own translations (`lang/<code>.json` and `lang/<code>.toml` in the plugin folder), over what a language plugin says about them.
- Plugin manifest `icon_image`: an illustrated icon that a layout may draw in place of the line icon; every official app has one and Layout Studio draws them.
- Shell: About modal, Help and What is new, required fields marked with an asterisk, password strength in the new person forms, the band image in a Top bar tab, permanent public links (the lifetime is limited only when the tenant sets a maximum), protected sites under a key, default languages of the installed plugins.
- Dev kit: `mosaikit-plugin new --model` generates a plugin from `plugin.model.toml` (wizard, `gen`, `add entity|field`): pages, relations the kernel enforces, logic (WASM) with the rules of the model, a calendar view, and assistant tools for every entity. `mosaikit-product new` has a wizard (apps by sidebar group, languages, database, first tenant). The plugin template carries assistant tools and `validate` tells a plugin with resources and no tools.
- The product catalog follows the platform sidebar: group Social with chat and announcements (Meet is out).
- Plugins updated: Sites 0.12.0 (spotlight cards, compact lists), Layout Studio 1.2.0, and a new minor version of every app (assistant tools, illustrated icons, own translations, new screenshots); the language plugins have the texts of the assistant and of restricted access.

### Licence

- Mosaikit and the official plugins are released under the MIT licence instead of Apache-2.0; the copyright is held by Massimo Antonini. Dependencies keep their own licences.

### Fixes

- Generated `main.ts`: every draw works in a box of its own, so a late draw cannot blank the page of a newer one.
- Chat: the Urgent label of a message keeps a contrast of 4.5:1 on the bubble.

## 1.4.1

- Sites 0.11.1 (mosaikit-plugins): the forms to create and edit a site open in a modal with a scrolling body and a fixed footer.
- Sites with content or files and a wildcard plugin host: public sites are no longer blank (the plugin CSP lets plugins with content or files frame the public origin).

## 1.4.0

- Shell: layouts with the `sidebar` pattern show the sidebar button in the band, the number of apps of each group, and a search box that keeps its label at 430 px (`msk-band-search`, `msk-navg-count`); the widgets of the Overview carry `data-widget` / `data-widget-title` and an empty `data-widget-icon` slot for layout stylesheets, and «Waiting for you» shows the total with a bar by kind.
- Overview of the Tenant Manager as in the mockup: a hero with its own line, key figures without the line, «Waiting for you» with a bar and a row for each kind, «Active people» with the change against the month before and an area chart, «Recent activity» with a column for each day, «For you» with the map of the last five weeks, and «Usage» with a line for each figure. The API gives `active_users_prev_30d` and `creates` for each day (tenant) and `days` (the last 35 days of the person).
- The closed sidebar shows one icon for each group of the distribution and, when the names under the icons are on, the names. The default distribution has «Social» instead of «Com» and Meet is no longer in a group.
- Layout Studio 1.1.0 (mosaikit-plugins): wide search, narrower sidebar, 3D icons on the groups, the key figures and the widgets of the Overview, and a hero banner with 3D art.
- Presence of people is platform-wide: from the moment the shell of a tenant is open, the other members see the person online in every page and plugin, not only where a real-time channel is open. They are shown as offline as soon as the connection is lost (browser closed, log out). A person is away after 5 minutes without input (typing in a plugin page counts) or with a tab hidden for 2 minutes, and available again on the next input; with several tabs the person is available if any tab is.
- Plugins: `msk.presence.get()` (`{ [userId]: 'available' | 'away' }`, a person not in it is offline), `msk.presence.status(id)`, `msk.presence.onChange(fn)`, `msk.presence.live` and `msk.presence.supported`. No permission; an older shell reports `supported = false` and the plugin keeps its own logic. The plugin API stays 1.
- Kernel: `GET /api/t/{t}/presence/stream?tab=<id>&status=<available|away>` (server-sent events: `presence`, `join`, `state`, `leave`, `closed`) and `POST /api/t/{t}/presence/state` `{ tab, status }`; any member of the tenant, nothing is stored.

## 1.3.0

- Plugins: `msk.publicLink.get(id)`, `msk.publicLink.create(id, { expires_in_days?, password? })` and `msk.publicLink.revoke(id)`: a page (in particular the one that replaces the share dialog, `[ui] share_page`) shows, creates and revokes the public link of an item. The rules are those of the dialog: manage the item, the `share` permission of the plugin, the policy of the tenant (links turned off, maximum lifetime); the same Log events and notification. The address is given once, by `create`. Not available in public links or runs.
- A person can create at most 30 public links in 10 minutes (the dialog and the pages count together).
- Kernel: `DELETE /api/t/{t}/resources/{id}/links` revokes every active link of an item.
- Shell: in the Overview (Recent activity, For you, My recent activity) and in the Log, a title written as Markdown link shows only its text, and a long title without spaces no longer leaves its card.

## 1.2.0

- Plugins: settings of the tenant. `[[config]] scope = "tenant"` (default `"platform"`, as before) makes a setting that each tenant chooses for itself, with the same kinds, secret included; `edit = "<key of [[user_permissions]]>"` lets the holders of that permission change it besides the Tenant Managers. The shell draws the settings of each app as a section of the Tenant Manager's settings (Apps); a secret is never given back to a page. The logic reads the value of the tenant that runs the command in `ctx.config` (`ctx.setting`). Values are kept in `core.plugin_settings` (migration 0030, SQLite 0028); a key that leaves the manifest is ignored but kept, and the default applies where a stored value no longer fits the kind. Every change is written to the Log with the keys, never a secret.
- Plugins: `[ui] settings_page = "<place>"` shows a page of the plugin as a section of the Tenant Manager's settings, in a frame with the same API as its other pages; `settings_edit = "<key of [[user_permissions]]>"` names the permission of its holders. The page reads and writes the settings with `msk.settings.get()` and `msk.settings.set({ values?, secrets? })`.
- The settings of the tenant are sensitive: the Administrator sees them in «What it asks» and in the requirements of the plugin at install. The settings of the platform page of Plugins > Configuration lists only `scope = "platform"` keys.

## 1.1.2

- Plugins: a page or the logic can mark as read the notifications of the person that concern an item or a place, so that the red dot goes off when the work is done elsewhere: `msk.notifications.markRead({ resource?, at?, plugin? })` and `ctx.notify_done(&NoticeRef::resource(id).at(place))`. Their own plugin's notifications are always allowed; another plugin's need `[permissions] notify_done = ["plugin.id"]`. One of `resource` or `at` is required; only the person's own notifications are touched.

## 1.1.1

- Files: a share of a file or a folder can limit the **download**. The Documents app declares `actions = ["download"]` for `file` and `folder`; the kernel checks it when the content or the zip is served. Only a share made with a list of actions limits: the shares made before, and the plain ones, keep downloading; whoever has write, and the owner, always download. The grants API tells which with `actions` as before.
- Plugins: a `[[resources]]` with no fields and with `actions` names a kind the kernel keeps itself (no table is created), so that its shares can carry actions.

## 1.1.0

- Plugins: a share can carry **actions** besides the level. `[[resources]] actions = ["download", "run"]` declares them per resource type; the grants API (`PUT /resources/{id}/grants`) takes `actions` next to `level` and lists them; `resource.shares` returns them; manage implies all. The logic asks `ctx.can_on(id, "download")`, and `resources().list_with_action(plugin, "download", ...)` / `resources.list` with `with_action` keeps the items the caller may act on. A grant on a folder reaches what is inside, like the level. A plugin that declares nothing sees no change.
- Plugins: a page writes shares itself: `msk.shares(id)`, `msk.setShare(id, { principal, level, actions? })`, `msk.removeShare(id, principal)`, and the logic `ctx.resources().set_share(...)` / `remove_share(...)` (host ops `resource.share_set`, `resource.share_remove`), with the rules of the dialog (manage the item, `share` permission, declared actions) and the same notifications.
- Plugins: `[[tables]] write_actions = ["edit_metadata"]` lets a person who holds that action of a share write the table although they only read the resource (`core.can_action(resource_id, action)` in the policies, in SQLite triggers and in plugin SQL); `insert_for` is then optional.
- Plugins: `msk.pickPrincipals({ kind?, exclude?, multiple?, title? })` opens a picker of the people and groups of the tenant and returns what the person chose.
- Plugins: `[ui] share_page` replaces the share dialog of the shell with a page of the plugin (or of another one, `<plugin id>/<place>`) for its resources: the Share button and `msk.share` open it with `?resource=<id>`. A distribution sets it for an official app with `[[plugin_labels]] share_page` (the `label` is then optional).
- Shell: the cards of "For you" stay inside the page, no horizontal scroll; the totals of the groups in the sidebar are badges with the number centred; an app with unread notifications has a red dot in the sidebar, the flyout and the drawer; the label of a collapsed group keeps its style when the group has unread notifications.
- Development: `cargo xtask dev --dist` finds the official plugins in `MOSAIKIT_PLUGINS_DIR` or in `mosaikit-plugins` next to the checkout.

## 1.0.17

- Plugins: the rows of the plugin's own list and of a single record (`msk.crud(...).list()` and `get()`) carry `visibility` (`private`, `shared`, `organization`, `public`), next to `shared` and `my_level`, the same state as `resources.list`; no call per row is needed to show the exact badge. A public link does not carry it.
- Distributions: `[[plugin_labels]]` in `distribution.toml` gives an official app another name in the sidebar, the page title and the search, in every language, with an optional `[plugin_labels.i18n.<lang>] label` for a language; the manifest of the plugin is not touched. `mosaikit-product validate` checks it.
- The developer profile refuses to start on a database that holds tenants other than `dev` (it would seed demo data into real data); `developer_profile_allow_remote` lifts it.

## 1.0.16

- Sharing with everybody: every organization has the built-in group **All members**, kept by the platform (people who join are added, people who leave are removed; it cannot be edited or deleted). The sharing dialog has a button «Share with all members», and `msk.share(id, { principals: [{ type: 'all' }] })` suggests it to the person.
- Plugins: `ctx.resources().shares(id)` (host operation `resource.shares`) reads who an item is shared with and its public links (never the token), for a person who manages it; `resources.list` entries carry `visibility` (`private`, `shared`, `organization`, `public`), the platform's own state, so a catalog needs no second flag. `Directory::groups` marks the group (`all_members`).

## 1.0.15

- The sidebar of the default distribution groups the official apps in four groups: Information, Work, Com, People (`[[nav_groups]]` of `distribution.toml`, labels in eight languages; no change to the kernel).
- Administrator: the table of the people shows the name of the organization, not its slug; the cards of the plugins show a «Signed» pill instead of the signature line (the signer is in its tooltip, and in the list and the page of the plugin) and are wide enough for all their badges; the filters of the log no longer overlap.
- Tenant Manager: the overview no longer opens with the list of the apps (the sidebar has them); the lines of «My recent activity» stay inside their card.
- Sharing: a public link can be made without an expiry when the organization does not limit the lifetime, and the dialog says that the link does not expire (or until when it works) and that it works on every visit; transferring the ownership no longer ends with an error message when the former owner loses the access: the dialog closes.
- A plugin page shows a spinner with its name until the page is loaded.
- Plugins: `ctx.directory().users_with(permission, q, limit)` lists the people of the tenant who hold a permission of the plugin (`[[user_permissions]]`) and `msk.share(id, { principals, level })` opens the share dialog with people and groups ready to be shared with: a review flow can offer «share with the reviewers» and the owner confirms in one step. Same rights as the directory (`[permissions] directory = true`, Tenant Manager or `share`).
- Developer profile: once somebody is signed in, the full-width banner is a round orange button with the bug icon («Developer profile» as its name and in the tooltip) in the top bar, next to the tenant switcher; it is on every page and cannot be closed, its tooltip and a small panel carry the whole warning and the button of the developer tools. The sign-in page keeps the full banner. Nothing changes outside the developer profile.
- Development: `cargo xtask dev` creates the Administrator `admin` with the password `mosaikit` (it was `admin-sviluppo`); it applies to a new database. The desktop release already starts with `mosaikit` for `admin` and the work tenant user (`initial_password`).
- The Home of a person who is not a Manager is called Overview, like the one of the Managers and the Administrator, with the same icon.
- Loading: the spinner of the host covers a plugin page only until the plugin has started (`hello`); then the plugin shows the standard spinner of the kit (`msk.busy(on)`, `msk.loading(promise)`, used by `mountCrud` for its first load) while it asks for its data, so nobody waits at a blank page. A plugin that forgets to turn it off is never stuck: it goes off at an unhandled error.
- Navigation, more: the active item of the sidebar has an accent bar at its left edge; a group of the closed sidebar has a red dot when an app of the group has unread notifications; in Settings › Navigation apps, groups and subgroups can be dragged (the arrows stay for the keyboard); the Administrator can mark a group «Keep this group in every tenant» (a tenant that sets its own groups still has it, first); a Tenant Manager can look at the groups of the platform, read only, next to its own.
- Navigation: the Administrator (System › Identity and appearance › Navigation) and a Tenant Manager (Tenant settings, same place) set the groups of the sidebar: groups and subgroups (one level) with an icon and a name in every language, and the order of the apps. Without a value the tenant uses the platform's groups, and the platform the ones of the distribution (`[[nav_groups]]`, which can now have `[[nav_groups.children]]`). In the open sidebar a group is a heading with its icon and the number of apps, the subgroups are indented; in the closed one a group is an icon with a menu of all its apps. Product policy: `[locked] keys = ["nav.layout"]` freezes it.

## 1.0.14

- Brand of a product: `tagline`, `login_message` and `footer` of `branding/brand.toml` can be written per language, as a table (`[login_message]` with `en = "..."` and `it = "..."`) in place of one string. The sign-in page shows the text of the language of the page, then the plain text, then `en`; a footer set in the platform settings still wins. `validate` accepts both forms.

## 1.0.13

- Desktop of a product: the configuration file takes the name of the executable (`acme.exe` reads `acme.toml`, and the release ships `acme.example.toml`); `mosaikit.toml` is still read when there is no file with the new name, so an installation made earlier works. `START.txt` and the comments of the file name it. Not renamed (internal names the data depends on): `data/logs/mosaikit.log`, `data/database/mosaikit.db`, the PostgreSQL database `mosaikit`, the files of the Docker and Kubernetes releases (`mosaikit.toml` inside the image).

- Desktop (Windows): no console window flashes at start or stop any more: every helper process of the program (`initdb`, `pg_ctl`, `pg_dump`, `icacls`) runs hidden. The sidecars were already started hidden.
- Desktop: only «Open» of the icon menu (and a click on the icon) opens the browser; choosing another item (Quit, Data folder...) no longer opens a tab.
- The file with the initial credentials of the first start is `initial-credentials.txt` (it was `credenziali-iniziali.txt`); the icon menu still opens the old file of an installation made earlier.
- One mechanism for the texts inside the pages of the plugins: a language plugin brings `lang/ui/<plugin id>.json` (English phrase to translation), the server sends it with the texts of the language (`ui` in `GET /api/languages/{code}`), the shell hands the part of a plugin to its page in the `context` (`texts`) and the plugin API has `msk.t(phrase, vars?)` and `msk.ownTexts(tables)`. Additive and opt-in; plugin API 1 unchanged.
- Public commands that write: `[[public_commands]]` takes `write = true` and `[[tables]]` takes `insert_for = "visitor"`; a visitor of a public link can then add rows (an answer to a form, a vote) to the tables made for visitors, only for the item of the link and never change or delete one; 10 calls a minute for a link, shown to the Administrator as «adds data».
- Languages written from right to left: the page takes its direction (`dir`) from the language (Arabic, Hebrew, Persian, Urdu). The official language plugins now are Spanish, Portuguese, French, Dutch, Arabic, Chinese and Russian.
- Real-time channels: a plugin with `permissions.realtime` opens a channel on a resource with `msk.realtime.open` (presence, messages to everyone or to one person, a small state per person, over SSE and POST); the kernel only relays, nothing is stored.
- `permissions.media`: the frame of the plugin may pass the camera, the microphone and the screen to a service it embeds (with `frame_src`).
- `mountCrud` has the view kind `custom`, the option `sort` and a handle with `reload()`; the plugin API has a UI kit (toast, dialog, menu, popover, tag input, person picker, date field, timeline, kanban, Markdown) and `MockHost::hook_with_previous` for hook tests.

## 1.0.12

- Fix: `mosaikit-product build k8s` without `--base-k8s` (1.0.11) wrote the Kubernetes manifests with their `{{id}}`, `{{image}}`... placeholders unresolved and without the `initdb` script, so `kubectl kustomize` failed. The manifests are now rendered with the id, name, version, image and PostgreSQL image of the product, and the result is checked with `kubectl kustomize` in the tests.

## 1.0.11

- `mosaikit-product build k8s` no longer needs `--base-k8s`: the Kubernetes manifests of the Base are built into the kit, so they always match its version. `--base-k8s <folder>` still replaces them. `[[sidecars]]` have no effect on Kubernetes (a warning says so).

## 1.0.10

- `[[sidecars]]` in `distribution.toml` now work for products built with the kit: `mosaikit-product build desktop` copies the executables into `sidecars/<name>/` and writes `sidecars.toml`, so the desktop application starts a Node service, a map server... before the kernel and stops it after. Keys: `command`, `args`, `env`, `health`, `port`, `depends_on`, `restart`, `kind = "oneshot"`, `files`. `validate` warns about a missing executable; `build docker` and `build k8s` print a warning (use `[docker] compose_files`).

## 1.0.9

- `mosaikit-plugin dev`, `mosaikit-product dev` and `mosaikit-product test` take `--database postgres://…` (or `MOSAIKIT_DEV_DATABASE_URL`): the development server runs on a PostgreSQL database of this computer instead of SQLite, for plugins with `[requires] database = "postgres"` (PostGIS). The recipe is in `docs/devkit/data.md`.

## 1.0.8

- `mosaikit-plugin validate --strict` no longer says that `files_read` is unused when the page of the plugin calls `msk.files.*` (a plugin whose page alone reads the Files area of another plugin is accepted).
- `mosaikit-product test --run "<command>"` runs a command of the product (its own HTTP or browser tests) against the running product, with `MOSAIKIT_APP` and the test users in the environment: no crate of the kernel is needed to test a product.
- `[docker] compose_files` and `copy` in `distribution.toml`: the Docker release takes compose files of the product (services next to it) and merges them with the generated `compose.yml` through `.env`; `validate` checks the paths.

## 1.0.7

- A plugin with `files_read` can read the content of a file of another plugin's Files area: `msk.files.blob(id, source)` (the route `GET …/files/{id}/content?source=`), as it already could list it, ask its size and get a ticket.

## 1.0.6

- The log of the Docker kit no longer shows an `ERROR` for the empty development plugin folder: it says there is nothing to load.
- The plugin made by `mosaikit-plugin new` has a list page with the form of an item in a dialog (it opens with «New» and when you select a row), the status as a coloured chip and the illustrated empty state. `mountCrud` has the options `form: 'modal'` and `cell` for the plugins that want the same.
- The Docker release of a product has a `README.md` with what the folder is, the default credentials of a new installation, how to recover the second factor and the password, and where to read more.
- The sign-in page of Keycloak in that release has the look of the sign-in page of the product: a band with the name, the line and the logo of the brand, the form on the right, the colours of the brand.
- The button of the sample tenant reads "Sign in with SSO" (it read "Sign in with Sign in with Keycloak").
- A sign-in through an identity provider started at another address of the app than the one in `MOSAIKIT_URL` (for example `127.0.0.1` instead of `localhost`) now says so, instead of "started in another browser".
- `mosaikit-product validate`, `dev` and `test` take the Base of the Dev Kit by themselves when the product keeps official plugins.

## 1.0.5

- `mosaikit-product build desktop` and `build docker` no longer need `--base`: without it the Base is the version of the Dev Kit you run, which is released together with it. `--base` stays for another version, a folder or a `.zip`.
- `cargo xtask docs` makes the PDF manuals (user, installation, developer, architecture), in English, and a PowerPoint presentation of Mosaikit, with its advantages, a measured footprint and an estimate of the time and cost saved against starting from zero. Every release attaches them.

## 1.0.4

- The sign-in page of Keycloak in the Docker release of a product shows the logo once, a readable title and a card at full width.

## 1.0.3

### The platform

- A product can make a sample tenant that signs in through an identity provider at the first start: `[bootstrap.idp_demo]` in `distribution.toml` (tenant, issuer, client id, groups of the Tenant Managers and of the Users; the client secret is read from an environment variable, never from the file). Nothing happens in the developer profile or when the tenant exists.

### The development kit

- The Docker release of a product can also run Keycloak (`[docker] keycloak = true`, the default of `mosaikit-product new`): a realm named after the product, a sign-in page with the logo and the colours of the brand, three test people and the sample tenant `idp-demo`, to try the integration with an identity provider through OpenID Connect at once. It is a demonstration, and it needs a base from 1.0.3: `validate` says so.

## 1.0.2

### The development kit

- `mosaikit-product` takes the Base by itself: `--base 1.0.2` (or `MOSAIKIT_BASE=1.0.2`) downloads the desktop kit of that release once, checks it against the signed `SHA256SUMS` and keeps it in a cache (`MOSAIKIT_CACHE` moves it). A product now needs only the Dev Kit, like a plugin. With `--base <version>` the Docker base image is `ghcr.io/mosaikit/mosaikit:v<version>` by itself.
- The release signs the desktop kit of the Base together with the Dev Kit, which is what makes that check possible (earlier releases do not list it: use their zip by hand).
- `mosaikit-plugin new` takes the SDK and the UI package from the kit the tool is in: no `--kit`. A failed build of a plugin that asks the registry for the SDK says what to change.
- `mosaikit-product build` says clearly when a plugin of `include` is neither in the roots nor in the base.
- The documents are revised for the shortest way to a plugin and to a product: what to download (only the Dev Kit), the brand of a product (logo, favicon, icon, colours, texts) and the public base image.

## 1.0.1

### The platform

- The first update of the platform after 1.0.0, made so that a product can be tried on one base and then moved to the next one with its data. It changes no behaviour of the kernel, the plugin API or the shell: a product built for `>=1.0, <2` runs on it as it is.

## 1.0.0

### Distributions

- A distribution can group the apps of the sidebar (`[[nav_groups]]` in `distribution.toml`: id, label, icon, the plugins in order, labels in other languages). The open sidebar shows a collapsible heading per group; the closed one shows the group icon and a menu with its apps and their pages. Apps no group lists stay at the bottom. Other layouts keep the flat list.
- A distribution can ship sidecars (`[[sidecars]]` in `distribution.toml`): extra processes next to the app. The desktop app starts them before the kernel (with a progress message, a timeout and a clear error if one cannot start), restarts them according to their policy, logs their output and stops them after the kernel; the Docker and Kubernetes releases add a service for each. Their addresses are allowed for the plugins' fetches automatically.
- A sidecar can be a one-time task (`kind = "oneshot"`, for example a database initialisation): it runs to completion before the sidecars that depend on it start, and a failure or a timeout stops the start with the end of its log. A sidecar can also receive files of the distribution (`files`, for example a configuration) where it expects them, on the desktop, in Docker and in Kubernetes.

### The shell

- The sidebar has a calmer style: no separator lines and no lines around the selected item (it has a soft background and the accent colour instead); in a group the apps are indented under the heading and their pages one level deeper; the icons of the closed sidebar are equally spaced; the menus of the closed sidebar show the icon of each entry; Overview and Settings keep their short name when the sidebar is open; in the closed sidebar the menus also open when the mouse rests on an icon (those icons show no tooltip over the menu; a menu opened this way never takes the keyboard focus, and clicking an entry does not pop its menu up over the page).
- Public pages (public links) can now be embedded by default by the static sites of the same installation, with no setting; the sites listed in Settings › Embedding are added on top, and nobody else may embed them.

- The lists and cards that were left with a bare line when empty (the two lists of Manage › Pending, Home without apps, usage, backups, log and overview widgets, members of a group) now show an illustration with a title and the action, in a small version inside a widget or a section.
- The Overview tab of a plugin fits the screen: the pictures at the left, the information at the right (it scrolls by itself only if it is longer than the screen). Every official plugin now ships two realistic pictures.
- A new interface for every role, in English and Italian, with light, dark and automatic mode.
- The top bar is decided by the Administrator: logo and name, search, language, help and mode.
- Themes: Mosaikit, Italia and Tessera, plus the themes made with the theme editor, checked for
  contrast (WCAG 2.1 AA). High contrast for whoever reads with effort.
- Search everywhere: pages, apps and the items of the apps you can see (Ctrl K).
- Help: a guided tour of the main pages, the guide, what is new and the keyboard shortcuts.
- Overviews of widgets for every role: the apps as a compact strip, fast figures, notifications, recent activity, due dates and, for the Administrator, the tenants by storage, requests and recent errors.
- The overviews fill the page without gaps (a dense grid of four, two or one columns). The Administrator sees one card per app, with small charts of items and space, and a chart of the space by app.
- Headers, filters and tabs stay in place. Pages that are a list or a table do not scroll as a whole: the list fills the page and scrolls inside, with its header row in sight, and loads more as you scroll. The pages of the apps have the same header as the pages of Mosaikit, and a page with subsections (System, Monitoring, Settings, Usage, Account, Manage) shows both the page and the selected subsection in its header. The list of sections of a page stays in place and scrolls by itself. A layout you save is used at once, without reloading the page. The sidebar scrolls, closed or open, and shows its scrollbar only under the mouse.
- Long lists and tables load a page at a time, with a count and «Load more» (or as you scroll), including the Log.
- In the long lists that load a page at a time (Tenants, People, Items, Invitations, Trash, the Log and the lists of the apps) the titles of the columns sort the whole list, not only the rows already loaded: the first row is the first or the last of everything. A column that cannot be sorted by the server (a count, a computed value) is plain text.
- Every table works the same way, in the shell and in the apps: the header row stays in place and only the rows scroll, the titles of the columns sort, a filter box in the header searches every field, and more rows load as you reach the end. The installed plugins also show as cards (the default) or as a table. The same table is used inside cards and dialogs (the data under the charts, the CSV import and its results, the items of a backup, the extensions of a plugin); the permission matrices, the notification kinds and the quota capacity keep their grid but with the same look, header row and first column in sight.
- In Contacts, Tasks and Notes the panel with the details appears only when you open an item or create a new one; otherwise the list uses the whole width.
- Notes are coloured post-its: eight colours (readable in light and dark mode), chosen in the editor or from a small menu on the note, slightly turned, straight under the pointer. Drag the folded corner, or press Alt and the arrow keys, to resize a post-it; its size is kept. The List view is still there.
- Notes have tags of your own, each with its own colour: create, rename, recolour and delete them from the Tags button (deleting a tag removes it from your notes), and filter the notes by tag.
- Pages and lists with nothing in them show an illustration with a title, a short line and the buttons of what to do, the same in the shell (Tenants, Plugins, Groups, Access requests, Shares, Trash, Notifications) and in the apps; a filter that matches nothing shows a small message with a link to clear it.
- Documents: the list and the details panel are one flat block; the bar of the selected files shows only icons (the name appears as a tooltip); the panel no longer scrolls sideways; PDF files are shown in the panel and in the viewer by the app itself, so they work in every browser. Scrollbars are as thin as those of Mosaikit in every app.
- Documents: a folder with many files opens at once: the list and the grid draw 100 items at a time and the next ones come as you scroll (the foot reads «N of N items» at the end). Ctrl+A, Shift selection and the arrow keys work on the whole folder.

### People and tenants

- Settings on three levels: the platform, the tenant and each person. Each setting says whether it is
  inherited, customized or managed by the platform.
- People and permissions: permission profiles, groups, invitations of people of other tenants, and
  requests to see or edit an item, decided by its owner or a Tenant Manager.
- A forgotten password is replaced with a link that works once. On the sign-in page, **Forgot your password?** sends that link to the email address of the account.
- Every local account has an email address (required when it is created or imported).
- Your own name and picture: you change them in Account › Profile (the name comes from the identity
  provider in the tenants that use one).
- Sign-in through the identity provider of a tenant (OIDC), next to local accounts; the groups of the
  provider can become groups of the tenant.
- Quotas of the tenants with the usage, the trend and the alerts.

### Your work

- Notifications in the bell, by email and in a daily digest.
- Shares and public links of every item, the trash for 30 days and the log of what happened.
- Plugins on and off per tenant, with extensions that add fields, actions and tabs to the apps.
- Keys of outside services: the plugins say which services they use, and only those are listed.
- Static sites can show a web address inside Mosaikit (a site that forbids framing opens in a new tab), as cards or as a list with thumbnails.
- Contacts show as cards with the initials of each person and a reading panel, Tasks as a list or a board (overdue, open, done) with status chips and a checkbox, Notes as note cards that open in a reading pane before you edit them; on a phone the panel covers the list.

### For plugin authors

- Public link pages can do more. A plugin can mark a setting `public = true` in `[[config]]` and the page reads it with `msk.publicConfig()` (never a secret: the manifest is refused), and it can declare `[[public_commands]]`, commands that anyone who holds a public link may run with `msk.publicCall(name, args)`. They run read only, with no user, on the shared item alone, with no secrets in the settings, with the tenant's or the platform's key and never a personal one, within a limit of calls (30 a minute for a link, 300 for a tenant) and a smaller computing budget. The Administrator sees them when the plugin is installed, and the Tenant Manager must turn on the new policy «Public commands» (off by default) in Manage › Settings. The plugin author must still never return a secret or take the item from the arguments: see the Security page of the dev kit. These are additions to API 1 (no new version); a plugin that uses them needs `[requires] mosaikit = ">=1.0"`.
- A distribution can call a plugin on behalf of a background run. The person who starts the run mints a **run ticket** (`POST /api/t/{t}/run-tickets`) for one plugin, a list of its commands, a short time (15 minutes by default, 60 at most), a number of calls and, if wanted, a list of resources; the service redeems it on every call (`POST /api/run/{ticket}/call/{plugin}/{command}`) with no session. A plugin lists the commands a run may call in `[permissions] run_commands` (shown to the Administrator when the plugin is installed); the command runs as the person with their rights at the time of the call, sees `ctx.on_behalf()`, and with a list of resources the database itself shows it nothing else. The token is never stored, a ticket can be revoked by the person, a Tenant Manager or the service, and every mint and call is in the Log. The plugin author must still never return more than the run needs: see the Security page of the dev kit. An addition to API 1 (no new version); a plugin that uses it needs `[requires] mosaikit = ">=1.0"`.
- A run can reach other plugins. A plugin lists them in `[permissions] run_targets` (shown to the Administrator); the same ticket then names those plugins with their own commands (only what each declares in its `run_commands`), a schedule names them in `[[schedules]] targets`, and the command that starts a run can ask for the ticket with `runs.mint`. Every check is made again on every call: the target must still be declared, on in the tenant and used by the person, whose rights are the only ones in play. Uses, rate and lifetime are shared by the whole ticket, and a ticket cannot mint a ticket.
- A plugin can search the people and groups of the tenant. `[permissions] directory = true` gives it `ctx.directory().users(q, limit)` and `.groups(q, limit)` in the logic and `msk.directory.search({ kind, q, limit })` in the page, for a picker of its own (an assignee, a reviewer). Only a Tenant Manager or a person who may share in the plugin can use it; the answer is `{ id, username, name }` of the active members of the current tenant (never an email) or `{ id, name }` of its groups, at most 50 rows; it is refused in public links and in runs, rate limited, and the Log gets one event a minute with no query and no rows. The Administrator sees it when the plugin is installed. The plugin must not store or forward the list beyond what the editor on screen needs: see the Security page of the dev kit. An addition to API 1 (no new version); a plugin that uses it needs `[requires] mosaikit = ">=1.0"`.
- A plugin can change the top band for a resource on the full page. `msk.band.set({ search, mode, presence, comments })` asks the shell for no search bar, a View | Edit switch (or «Read only» when the person cannot edit), the people connected (three avatars and «+N») and a comments button; the shell checks everything the page sends, never lets a plugin hide the tenant, the bell, the help or the person menu, and gives the band back when the page closes. No permission is needed. An addition to API 1 (no new version); a plugin that uses it needs `[requires] mosaikit = ">=1.0"`.
- The plugin API has a version: **API 1**. The manifest declares what a plugin was built for: `[requires] mosaikit = ">=1.2, <2"` (the versions of Mosaikit it works with) and `[requires] api = 1`. A plugin outside the range, or built for another API, is not installed: one clear message names the range and the version of Mosaikit, and Plugins › Updates shows the same reason beside the version that cannot be installed. The old keys `abi` and `min_kernel` still work for one major version (a plugin loaded from its folder in development logs a warning); `[contribution]` is optional. Release this Mosaikit before the first plugin that uses `[requires]`: older ones reject the table.
- The UI of a plugin and the shell agree on the API version when the page opens (`msk.api`, `API_VERSION`): a plugin built for a newer API than the shell speaks is refused with the code `incompatible_api` and the person is told to update Mosaikit.
- An error of the logic can carry a code of its own (`Error::coded("invoice_locked", "...")` in the SDK); it reaches the UI of the plugin as `BridgeError.code`, and the codes are typed (`ErrorCode`).
- `mosaikit-plugin-sdk` and `@mosaikit/plugin-api` have their own version (1.0.0), changelog and README. The UI package lists its exports one by one and keeps its internals private; the SDK hides its plumbing (`Ctx` is `#[non_exhaustive]`). The `theme` event is deprecated in favour of `context`. Deprecation rule: a deprecated item stays for one major version, is marked and logged in development, and is removed in the next. The features that no official plugin uses yet are marked experimental in the architecture document.
- New manifest permission `[permissions] script_eval = true` (default false): the UI of that plugin alone gets `'unsafe-eval'` and `'wasm-unsafe-eval'` in `script-src` and `worker-src`, for engines that compile code at run time. The shell, the contents, the public links and every plugin that does not declare it keep the strict policy; the Administrator sees it in the plugin's «What it asks» as a sensitive permission.
- A plugin can call an outside service with the key an Administrator set: `http.fetch` takes a `key` (a service of `[[service_keys]]`) and the host adds it as a bearer token; the address may be the one set in Keys of outside services (`address = true`). Requests of plugins go through the same guard as the page probe (public addresses only). The SDK has `ctx.http().fetch_with_key(...)`.
- Notes translates a note with a translation service (Translate note, under the note), as the example.
- The destructive buttons of the plugins (Delete) keep a readable contrast in the dark mode, as in the shell. Notes 0.5.0 shows the page that is open in its header (Notes › Mine).
- The manifest brochure (details, pictures, author, licence, link) shows as a full page in the plugin detail; the official plugins now come with pictures and texts.

- `mountCrud` can draw the items itself (`views`: list, cards or board, with a switch) next to a detail panel and a reading pane (`reader`); `avatar`, `chip` and `el` are shared helpers.
- The logic of a plugin knows the groups of the person who calls it (`ctx.groups`).
- The logic can notify the person who calls it, or the people who can see one of its items, with the
  new `notify` host operation (`[permissions] notify = true`, `ctx.notify` in the SDK).

### The platform

- A deployer can open a service on the private network to the plugins that declare it: `allow_private_fetch_hosts = ["host:port"]` in `mosaikit.toml` (exact entries only). Everything else stays guarded.
- A distribution can seed the settings of plugins (secrets included) and the platform keys of outside services with `[[plugin_settings]]` and `[[service_key_values]]`, from `env:NAME` or `file:PATH`. They are applied once, only while unset, and never overwrite what an Administrator chose.

- Administrators have a required, unique email. They change their own from Account (current password and second factor) and the name and email of another Administrator from System › Administrators.
- System › Email says what is missing and how to set it up, with a preset for a local test server (Mailpit in the development setup).

- Tenants with a trial period, archived or deleted, exported and imported again.
- Backups every day, with the restore of a whole tenant or of one item.
- Maintenance mode, also planned in advance, with a notice for everybody.
- Monitoring of the services, the performance, the errors and the capacity, with alerts.
- A new language is a plugin: once installed it appears in the language menus. The Spanish plugin now translates the whole interface and the texts of every official plugin.
