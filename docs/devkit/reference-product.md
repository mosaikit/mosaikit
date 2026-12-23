# Reference product

A small, complete product, made step by step with the tools of the kit: a brand, three official plugins, defaults and a first
start. Each step is a command you can run; the checks of the manual catalog (DK-27 to DK-31) repeat them.

You need the Dev Kit (`mosaikit-plugin`, `mosaikit-product`, `mosaikit-server`) and Docker: nothing else to download. The Base (Mosaikit compiled, with the
official plugins) comes by itself, in the version of your Dev Kit; [Building an application](building-an-application.md) says where it is kept.
With the kit on the PATH, the commands below need no option on Windows: `mosaikit-product` finds the `mosaikit-server` of the kit next to itself. On Linux and macOS set `MOSAIKIT_SERVER_BIN` to a `mosaikit-server` (see [Getting started](getting-started.md)).

## 1. Make it

```text
mosaikit-product new acme-maps
cd acme-maps
```

## 2. Say what it is

Open `distribution.toml` and `branding/brand.toml`. Keep three official plugins, leave the roots empty, add defaults and a first tenant:

```toml
[plugins]
roots = []
include = ["com.mosaikit.notes", "com.mosaikit.tasks", "com.mosaikit.contacts"]

[defaults]
"identity.welcome" = "Welcome to Acme Maps"

[locked]
keys = ["identity.name"]

[languages]
enabled = ["en", "it"]
default = "en"

[bootstrap]
tenant = "main"
tenant_name = "Acme Maps"
trial_days = 30

[about]
licence = "Proprietary"
changelog = "CHANGELOG.md"        # release notes for the About dialog (`## <version>`, `- ` items); optional
changelog_it = "CHANGELOG.it.md"  # the same in Italian; optional
```

### Give it a face

The brand is the folder `branding/`: put the files in it and name them in `branding/brand.toml`. Every property is optional.

```toml
name = "Acme Maps"                    # the name in the sign-in page, the title of the tab and the shell
tagline = "Maps for the field team"   # under the name on the sign-in page
login_message = "Sign in with the account your administrator gave you."
footer = "Acme Srl"
support_url = "https://acme.example/support"
logo = "logo.svg"                     # svg, png or webp, about 64 px high
favicon = "favicon.svg"               # the icon of the browser tab
icon = "icon.ico"                     # a real .ico (16 to 256 px): the desktop executable and the notification area
landing = "landing/index.html"        # optional: the page of the product at "/" when there are two or more organizations
tenant_directory = "opt_in"           # who the sign-in page lists: "all" (default), "opt_in" or "none"

[pages]                               # optional: the default sign-in page and Home of a tenant that composed none
login = "pages/login.json"            # { "options": {...}, "blocks": [...] }, as the pages of Tenant settings; pages/login.it.json is the Italian variant
home = "pages/home.json"

[colors]
accent = "#0b6e4f"                    # buttons, links, focus
bg = "#f6f8f7"                        # page
panel = "#ffffff"                     # cards
fg = "#16231e"                        # text
```

- **Logo, favicon, icon**: copy the files into `branding/` next to `brand.toml`; the names are relative to it. The `.ico` must be a
  real icon file, not a renamed PNG; the kit does not make one.
- **Colours**: `#rrggbb` only. The names are `accent`, `bg`, `panel`, `panel2`, `line`, `fg`, `dim`, `ok` and `err`; any other name is refused.
  The plugins receive the same colours.
- **Texts**: the strings of the sign-in page and the welcome text. Languages are chosen in `[languages]` above; a product default such as
  `"identity.welcome"` goes under `[defaults]`.
- **Landing page and directory**: with `landing`, the address of the product shows your page when the platform has two or more
  organizations (with one, the address leads to it). Put the page and its files in `branding/landing/` (served at `/landing/...`, with a strict
  content policy: own scripts and styles only). The shell is then also at `/app/`. Add `<script src="/picker.js"></script>` and
  `<mosaikit-tenant-picker app="app/"></mosaikit-tenant-picker>` to let people type the name of their organization and go to it.
  `tenant_directory` decides who is listed: `all` (every organization, the default), `opt_in` (only those whose Tenant Manager turned on
  *List this organization in the directory*) or `none`. An unlisted organization is found by typing its exact name or slug
  (`GET /api/auth/tenants/find?q=`, 30 tries per minute per address), so the list cannot be walked. With one organization, or none, the list is always shown.
- **Default pages**: `[pages]` gives a new organization a sign-in page and a Home built from blocks (heading, text, button, cards, divider, spacer; the same file the editor of Tenant settings › Identity and appearance › Pages produces: `{ "options": { "background": "soft" }, "blocks": [ { "type": "heading", "text": "Welcome", "level": 1 } ] }`). The files are checked at start (a wrong block or address stops the start and names the file). A variant `pages/<name>.<lang>.json` is shown to people of that language. A Tenant Manager who publishes a page of their own replaces the default.
- **Fonts**: `[fonts]` with `display` (headings) and `mono` (code and figures), each a `.woff2` file of `branding/` of at most 1 MB. The platform serves them itself (`/brand/font/display`, same origin, no outside request) and applies them to the shell, the sign-in page and the Home. A missing, oversized or non-woff2 file stops the start with a message.
- **Map**: `[map]` with `tiles` (an address with `{z}`, `{x}`, `{y}`, and `{s}` for a subdomain), `attribution` (the credit shown on the map) and `max_zoom` (default 18). Without it the map where an area is drawn uses OpenStreetMap (`https://tile.openstreetmap.org/{z}/{x}/{y}.png`). The origin of the tile server is allowed in the content-security policy of the shell (images); a product with an own tile server sets it here. The map needs the network: a product for a closed network points `tiles` at its own server.
- **Theme (light and dark)**: `[theme]` with a `name` and the tables `[theme.light]` and `[theme.dark]`: the variables of the themes of the shell, written with or without the `--` (`background`, `foreground`, `primary`, `primary-foreground`, `band`, `band-foreground`, ... the list of the theme editor), colours only. `background`, `foreground`, `primary`, `primary-foreground`, `band` and `band-foreground` are required in both. The contrast of the pairs that must read is checked at start, as the theme editor does (WCAG AA, 4.5:1): a palette that fails stops the start and names the pair. The theme is kept as the platform theme `brand`, replaced at every start (a new release updates it), and it is the theme of the platform until the Administrator chooses another. `[colors]` is not used by the shell: it only sets the legacy variables of the sign-in page.
- **Locked**: `[locked] keys = ["identity.name"]` stops the Administrator and the tenants from changing the name from Settings; leave a key out and they can
  change it (and the logos and the theme).
- **Check**: `mosaikit-product validate` tells whether the files exist and the colours are valid; `mosaikit-product dev` shows the result,
  and `mosaikit-product test --browser` looks at the sign-in page and the shell with your brand. [Building an application](building-an-application.md) (section 4)
  has the full list.

## 3. Check it

```text
mosaikit-product validate
```

It checks the brand, the range of the base, and (asking the server of the base) that every default, locked key and first-start entry is
valid. A wrong key stops it with the key named: try `"no.such" = 1` under `[defaults]`.

## 4. Run it

```text
mosaikit-product dev
```

The base starts in the developer profile with your brand and policy; the address and the test users (password `mosaikit-dev`) are printed.
The sign-in page shows *Acme Maps*; the setting *Name* is locked.

## 5. Add a plugin of its own

```text
mosaikit-plugin new parcels --into plugins --id com.acme.parcels
```

Set `roots = ["plugins"]` and add `"com.acme.parcels"` to `include`. `mosaikit-product dev` loads the plugin from its folder and reloads it when
its files change.

## 6. Prove it

```text
mosaikit-product test
mosaikit-product test --upgrade-from <older mosaikit-server>
```

The first starts the product and checks the brand, the About data, every test user and that the plugins are in the tenant. The second runs it on the
older base and then, on the same data, on the current one. A broken product fails: a plugin whose `[requires] mosaikit` does not include the base, a wrong
default, an unsigned package in the registry, `[database] extensions` on SQLite.

For the pages of the plugins in the browser, a Playwright spec with `@mosaikit/plugin-testing` does `signIn`, `openPlugin` and `expectAccessible`
(see [Testing](testing.md)).

## 7. Build it

```text
mosaikit-product build desktop
mosaikit-product build docker --build
```

Without `--base` the Base is the version of the Dev Kit you run, so the two always go together; give `--base <version>` (or a folder, or a `.zip`) only to build on another one.

The first gives `dist/acme-maps-<version>-desktop`: unzip anywhere and start `acme-maps.exe`. The second gives the image `acme-maps:<version>` and a
`compose.yml` with PostgreSQL; `docker compose up -d` starts it on `:8080`. Sign with your own key (`--key`) before you ship.

The Docker release also starts **Keycloak** (`[docker] keycloak = true`, the default of a new product): open the product, choose the tenant `idp-demo` and
press "Sign in with SSO" (`anna.manager` or `bruno.user`, password `change-me`) to see a tenant that signs in through an identity provider (OpenID
Connect). The Keycloak page has the logo and the colours of your brand. It is a demonstration: `keycloak/README.md` in the release tells how to remove it.
It needs a base from 1.0.3.
