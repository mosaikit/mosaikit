# Mosaikit — Guide for the Administrator

The Administrator runs the platform: tenants, the people of the installation, plugins, system settings,
backups, maintenance and monitoring. Administrators are accounts of the platform, separate from the people
of the tenants: they do not work inside a tenant, and never see the contents of the items. What the Tenant
Manager does is in [tenant-manager.md](tenant-manager.md); the work of everybody in [user.md](user.md).

## First start and signing in

At the first start Mosaikit creates the Administrator `admin`. Its password is the one given to the server
(`MOSAIKIT_ADMIN_PASSWORD`) or, if none was given, a generated one written in the file
`initial-credentials.txt` of the data folder (the desktop version may also create a first work tenant and
its Tenant Manager `user`, listed in the same file; installs made before this change keep their account
`utente`). Change the password at the first sign-in and delete the file.

To sign in: on the sign-in page **Administrator access** (or the address of Mosaikit followed by `#/admin`).

1. **Username** and **Password**.
2. **Second step**: the code of your authenticator app. The first time, **Register the app**: scan the QR
   code with Google or Microsoft Authenticator, FreeOTP or similar (or type the key by hand), enter the
   **Code shown by the app** → **Turn on and sign in**.
3. **Recovery codes**: ten codes, each works once if you lose the phone. **Copy the codes**, keep them
   safe → **I saved the codes: continue**. They are not shown again.

Administrators always sign in with their local password and the second factor, whatever the tenants use.

**Administrators** are managed in **System › Administrators**: **New Administrator** (they register the
second factor at their first sign-in), **Reset the password**, **Reset the second factor** (they register the
app again), **Disable** / **Reactivate**. **Edit name and email** is in the menu of every row: any Administrator
changes the name and the email of another Administrator. The email is required and unique (**New
Administrator** asks for it too). You change your own name there as well, but your own email from **Account ›
Profile › Email › Change email**: it asks for your current password and, if your second factor is on, a code of
the app. At least one Administrator always stays active.

While you work, the band shows **Platform**: you are on the platform, not inside a tenant.

## Your sidebar

**Platform overview**, **Tenants**, **People**, **Plugins**, **Monitoring**, **Log**, and **System** at the
bottom.

The **Platform overview** is the whole platform at a glance, with no personal week:

- a band with the greeting and *Here is how the platform is doing.*, and the buttons **Monitoring** and **Tenants**;
- the cards **Active tenants** (active out of all), **Active users** (with those of the last 30 days), **Administrators**,
  **Items** (with the **Storage**) and **Active plugins** (active out of installed); the tenants, administrators and plugins cards open their page;
- **Services** (their state) and **To do** (alerts, a failed backup, trials ending within a week, plugin updates), with
  links;
- **Tenants by storage used**, **Space by app**, **Requests** (with the errors of the last 12 hours), **Recent errors**
  (with a link to the **Log**) and, under *Apps, in every tenant*, one card for each app with its figures;
- the figures of every tenant come from a snapshot: *Figures of every tenant as of …* with **Refresh** to compute them again.

Search (`Ctrl K`) finds tenants and people besides the pages.

## Tenants

### Creating a tenant

**Tenants › New tenant** opens a dialog in four steps:

1. **Tenant**: **Name** and **Identifier** (lowercase letters, digits and hyphens: it goes in the address and
   does not change); optional **Trial period** with its **End of the trial**.
2. **Sign-in**: **Local accounts** or **Identity provider (OIDC)** (issuer, client id, client secret; roles,
   groups and the check are then on the **Sign-in** tab of the tenant).
3. **Tenant Manager** (with a provider, **Roles**): with local accounts, the first Tenant Manager, a local account with an **Email** (required) and an **Initial password**; they invite the
   others and choose the settings of the tenant. With a provider the tenant has no local account: choose
   **Groups of the identity provider** (the group of the Tenant Managers, the claim of the roles) or **Managed in
   Mosaikit**, naming the usernames that become Tenant Manager at their first sign-in.
4. **Summary**: what the platform prepares by itself (the *Standard* permission profile, the plugins
   available by default, the settings of the platform, its place in backups and Monitoring) → **Create the
   tenant**.

### The page of a tenant

Tabs **Details**, **People**, **Sign-in**, **Plugins**, **Quotas**; the status badge (active, on trial,
suspended, archived) next to the name; **⋯** with **Suspend the tenant** / **Reactivate the tenant**.

- **Details**: **Name** and **Identifier** (both editable: the identifier is what people choose at sign-in and
  it appears in addresses, so changing it changes those), the contact and registration data, the **Trial period** (**Update the trial**,
  **Remove the trial**), the **Logo of the tenant** (read only: its Tenant Manager chooses it), **Export**
  and the area **Archive or delete**.
- **People**: users and roles, never the contents — to appoint or replace a Tenant Manager (**New
  Tenant Manager**, change a **Role**) and to unlock a sign-in (**Reset the password**).
- **Sign-in**: see *Sign-in of a tenant* below.
- **Plugins**: which plugins are available and on in the tenant (read only; availability is decided on the
  page of each plugin, and the link **Go to the Plugins page** is next to the sentence that says so). Every
  row has a pill: *active*, or why it is not (*not available*, *turned off*, *off in the platform*…).
- **Quotas**: the quotas of the tenant (**Customize**, **Restore**). **Items** are everything the people
  create in the apps (notes, tasks, files, maps, sites): one note or one file is one item.

### Trial, suspend, archive, delete

| Action | What happens |
|---|---|
| **Trial period** | A week and a day before the end the Tenant Managers and the Administrators are told; at the end the tenant is suspended; the data stay. |
| **Suspend the tenant** | Its people can no longer sign in; nothing is deleted. **Reactivate the tenant** brings it back. |
| **Archive the tenant** | Nobody signs in, nothing is deleted; **Reactivate** brings it back. The confirmation lists what it holds. |
| **Delete the tenant** | Everything goes, for good: the people whose home is the tenant, guests lose access, items and contents, groups, settings and log. Items its people own in other tenants pass to the Tenant Managers there. Type the identifier to confirm. Export it first if you may need it. The tenant *System* cannot be deleted. |

### Export and import

- **Export the tenant** (Details): a zip with the data of the tenant, the rows of its plugins and its
  contents.
- **Tenants › ⋯ › Import a tenant** with that zip: the tenant comes back with its people, items and contents.
  If the tenant exists, Mosaikit asks before replacing it (everything it holds now is deleted). People of
  other tenants that no longer exist are left out.
- An export comes back only on the same kind of database (PostgreSQL or SQLite), and its encrypted secrets
  only with the same secret key of the server.

## Languages

English and Italian are built in: the shell, the sign-in page and every official app are available in both, with nothing to
install. Every other language is a **language plugin** (Plugins › kind **Language**): Spanish, French, Portuguese, Dutch,
Russian, Chinese and Arabic are the official ones. Once installed and on, a language is offered in every language menu (sign-in page,
person menu) next to the built-in ones, for the whole platform (unless **Languages offered** in
Settings leaves a built-in language out: then only the languages listed are offered); turn the plugin off
or uninstall it to withdraw the language (the people who chose it go back to English). It brings the texts of the shell and
the names and labels of other plugins and, for the plugins that read their texts through the platform, the texts inside their screens; a screen
with no translation stays in English.
Plugin authors: see the README of `mosaikit-plugins` (folder `lang/`).

## Sign-in of a tenant

Tenant page › **Sign-in**. One method per tenant, never both:

- **Local accounts**: username and password kept by Mosaikit; the Tenant Manager creates the people.
- **Identity provider (OIDC)**: the password is asked by the provider of the tenant; people are created at
  their first sign-in.

For the identity provider:

1. Register Mosaikit in the provider as a confidential client with the addresses shown: **Return address
   (redirect URI)**, **Back-channel logout address**, **Front-channel logout address**, **Address after the
   sign-out** (each with a copy button).
2. Fill **Address of the provider (issuer)**, **Client id**, **Client secret** (stored encrypted, then only its
   last characters show), **Scopes**, **Text of the button** (the sign-in page shows «Sign in with …»).
3. **Check the configuration**: one line per check (discovery document, PKCE, signing keys, sign-out,
   back-channel and front-channel logout), green, warning or red with the reason. **Test the sign-in** (after
   saving) opens the provider in a window of its own: sign in with a test person and Mosaikit shows the claims of
   the ID token as the provider sent them, the username, the role and the groups it would give. Nobody is signed
   in, no account is made and nothing is saved.
4. **Where roles come from**:
   - **Managed in Mosaikit**: the provider only says who the person is; the Tenant Manager gives roles.
   - **Groups of the identity provider**: the role is read from the groups of the token at every sign-in
     (the **Roles of the provider** table: each row is a value of the token, from the **Roles** claim or the
     groups, and the role it gives, Tenant Manager or User; with no User row everybody else is a User). A person
     with none of the User values is refused.
5. **Groups of the provider in Mosaikit** (optional, with **Only the groups starting with**): the groups of
   the token become read-only groups of the tenant, to share items with. A group the provider no longer
   sends empties, it is never deleted.

   In a tenant with a provider the people come from it: in the people tab the Administrator cannot add a local
   Tenant Manager or reset a password, and with the roles from the provider the role is read-only (also for the
   Tenant Manager). Suspending a person still works.
6. **Claims of the token**: which claims give username, full name, email and groups. A person is recognized
   by the issuer and the subject of the token, never by the email.
7. **Save**. With the identity provider the local accounts of the tenant can no longer sign in (Mosaikit asks
   for confirmation); guests of other tenants keep signing in from their tenant.

When the provider signs a person out (back-channel or front-channel logout), their Mosaikit sessions close.

Tip: with **Managed in Mosaikit**, after the first sign-in of the future Tenant Manager through the provider,
give them the role in **People**: the first local Tenant Manager cannot sign in any more.

## People of the installation

**People** lists every person (Administrators too), with pills **All**, **In several tenants**,
**Administrators**, filters by tenant, role and status, search.

- **New person**: a local account with its **Home tenant**, role and profile; **Initial password
  (optional)** — empty: you get a link the person uses to choose it; when you type one, a bar shows its **Password
  strength** (**Weak**, **Fair**, **Good**, **Strong**) as a hint, the minimum length is the rule.
- Select people for **Disable**, **Reactivate**, **Add to a tenant**, **Send the password link** (one link per
  person, **Copy all**).
- The page of a person: **Profile**, **Tenants** (role and profile in each tenant, suspend or remove — not the
  home —, **Add to a tenant**, **Move the home tenant**), **Sign-in** (password link, sessions), **Activity**
  (their events in every tenant).
- **Disable the account** / **Reactivate the account**: a disabled account cannot sign in anywhere.
- People change their own name and picture in Account › Profile; their email is changed here.

In tenants with an identity provider the password actions are not offered: the provider manages passwords.

## Plugins

**Plugins** has **Installed**, **Updates** and **Catalog**, a filter by kind (**Apps**, **Services**,
**Extensions**) and **Install from file** (a signed `.mskp` package).

- Select plugins for **Update**, **Turn off** (in every tenant) or **Uninstall** (their items are removed from
  every tenant; the confirmation says how many items, tenants and extensions are touched).
- **Updates** lists newer versions with their release notes; **Catalog** what the trusted registries offer.
- The page of a plugin, tabs:
  - **Overview**: the plugin as the brochure of an application: a header with its icon, name, version and
    licence; a gallery of pictures (click one to enlarge it, arrows or the keys ← → to move); **About** (its
    description); **Permissions and requirements** in short; the **Version history**; and at the side
    **Publisher** (**Author**, **Licence**, version, signature, link) and the technical details. A plugin
    declares author, licence, link, a longer text and its pictures in its manifest; what it does not declare
    shows as *not declared*.
  - **What it asks**: logic on the server, hooks, files, network, other plugins, database, and the
    **Permissions it brings** (besides use, create, delete and share).
  - **Tenants**: **Available to every tenant** (the default for new tenants and the ones without a choice of
    their own), and one row per tenant with **Available** and whether the tenant turned it on; **Restore**
    goes back to the default.
  - **Configuration**: the settings the plugin declares, for the whole platform; secrets are encrypted and
    never shown again.
  - **Extensions**: the extensions that add fields, actions or tabs to it.
- **Available** is your decision; turning it **On** is the Tenant Manager's. Tenant Managers are notified
  when availability changes. An extension works in a tenant only where its plugin is on.

## System

**System** groups the settings of the platform, for every tenant. Settings that tenants may customize have a
switch **Tenants may customize it**: turned off, tenants see the value with a padlock. Rules with a limit
(passwords, sessions) are minimums: tenants may only make them stricter. **Save** appears only after a
change.

| Section | What it holds |
|---|---|
| **Administrators** | Accounts of the platform (see *First start*). |
| **Email** | **Mail server** (**SMTP server**, **Port**, **Security**, **User**, **Password** stored encrypted), **Sender** and **Footer** with a preview, **Send a test**. Mosaikit sends no email by itself: it needs an SMTP server (the one of your organization or a mail service). Until a server and a sender are saved the page says **Set up email** and what is missing, and **Set up** takes you to the form; nothing is sent and the test is not available. To try it locally start the Mailpit container of the development setup (`docker compose -f deploy/compose.dev.yml --profile mail up -d mail`), press **Fill in for a local test server** (server `localhost`, port 1025, security **None**, no user), choose a sender, **Save**, **Send a test** and read the message at `http://localhost:8025`. |
| **Notifications** | The defaults of the emails (**Never**, **At once**, **One summary a day**) and the hour of the daily summary. |
| **Retention** | How long the trash (default 30 days), the log (default 365 days) and the notifications (default 90 days) keep their content. |
| **Passwords and sessions** | Minimum length of the password (never below 10), attempts before the lock, length of the lock, length of the session, «Remember me» in days (0: the option does not show). |
| **Quotas** | **Quotas of new tenants** (storage, people, items; empty: no limit), **Capacity of the platform** with what is given to and used by the tenants (a warning when more is given than the platform has), the tenants with their quotas. A tenant's own quotas are on its page (Details › Quotas: **Customize**, **Restore**). |
| **Keys of outside services** | Keys the platform pays for, for the services the installed plugins declare (each says which plugins use it; no plugin, no service: the plugins decide which keys exist, and none can be added by hand). A shared key is used by every tenant without one of its own. Only the last four characters show after saving. A key of a service no installed plugin uses any more is marked as not used: remove it. The keys are real: for example Notes declares the **Translation service** key and its **address**; with both set (and shared with the tenants) the **Translation** box of a note translates it with that service, sending the key itself with the request. |
| **AI assistant** | The language model behind the assistant and the MCP server (see *AI assistant* below). |
| **Embedding** | Sites that may show the public pages (public links) inside their own pages, besides the static sites of this installation, which always may. |
| **Backup and restore** | See *Backups* below. |
| **Maintenance** | See *Maintenance* below. |
| **Identity and appearance** | **Identity and texts**, **Theme and mode**, **Languages and formats**, **Top bar** (below). |

### Identity and appearance

- **Identity and texts**: **Name** (top bar, sign-in page, title of the browser), **Welcome text**, **Footer**,
  **Privacy notice**, **Legal notes**, **Guide** (an address opened by Help › Guide of Mosaikit instead of the
  guides built into the shell, in the language of the person), logos for
  light and dark backgrounds and **Browser icon** (SVG, PNG or WebP, at most 512 KB). Tenants inherit the texts.
- **Theme and mode**: **Default theme** (for the platform, the sign-in page and the tenants that do not
  choose one), **New theme** (the theme editor: main colour, top band, greys, contrast checks, **Fix it for
  me**; **Save the theme** stays off while something does not read), **Themes tenants may use**, **Tenants
  may choose their theme**, the default mode.
- **Layout**: where navigation, band, tenant switcher and actions sit, for everybody (there is no personal
  choice). Built in: **Teams** (rail of icons, the default) and **Console**; more from layout plugins
  (Workspace, Suite, Project, Tabs, in **Plugins** › Layouts). **Layouts the tenants may choose** limits what
  Tenant Managers are offered (none ticked: all; the layout of the platform is always allowed). Every layout
  keeps the landmarks, the «Skip to the content» link and the keyboard order. A layout plugin that is turned
  off or removed: the platform goes back to Teams.
- **Style**: **Corners**, **Density**, **Font**, **Tabs**, **Main buttons** and **Band image**, with every
  layout and theme; no value means the default of the layout. The page previews the change before **Save**.
  The band image is a PNG of at most 512 KB; the band colour darkens it as much as needed so the texts read
  at 4.5:1, and an image too bright even then is refused. Tenants may customize the style too.
- **Languages and formats**: **Languages offered** (with one language only, the language menu disappears),
  **Default language**, **Format of dates and numbers**.
- **Top bar**, the same for every tenant, with a preview: **Logo and name of the application**, **Search**,
  **Language**, **Help**, **Mode (light, dark, automatic)**. Turned off: the sidebar button takes the place of
  the logo; search and `Ctrl K` disappear; the language is chosen in Account; the items of Help (tour, guide, About and
  shortcuts) move to the person menu; the default mode applies. Bell, person menu and tenant switcher always stay.

### AI assistant

**System › AI assistant** chooses the language model behind the **AI Assistant** app of the tenants (the chat in the side
panel) and behind the MCP server that outside AI clients use. Nothing works until a provider is saved; the sparkles icon
shows in the top bar of a tenant only when the plugin is on there and a provider is set. The settings:

- **Assistant on**: a switch to stop the assistant everywhere without losing the settings.
- **Provider**: **Anthropic (Claude)**, **OpenAI**, or **OpenAI-compatible** for a server that speaks the OpenAI protocol (Ollama,
  vLLM, LM Studio, Azure, Mistral, Groq…). A *Test provider (no model)* shows only on a development server.
- **Address of the server**: asked for the OpenAI-compatible provider (a local Ollama starts as `http://localhost:11434/v1`);
  leave it empty for Anthropic and OpenAI. Only the Administrator can set an address.
- **Default model**: chosen from the list once the provider and the key are saved (or typed by hand, for example
  `claude-sonnet-5-5`, `gpt-4.1`, `llama3.1`); it is the one used when a person has not chosen another. With a server that needs
  tool calling, pick a model that supports it.
- **Models people may choose**: **Load the models** asks the provider for its list (save the provider and the key first), then tick the
  ones to offer (**All**, **None**, **Filter the models**; *N models allowed*). Tenant Managers may use every model of the provider; everybody
  else chooses among the default and the ones you ticked, in a chooser in the chat.
- **Key**: stored encrypted and never shown again (*A key is saved: write another to replace it*); **Remove the saved key**
  deletes it. A local server may need none.
- **Requests per person per hour**: past it the person gets a message that the limit was reached and tries again later
  (60 by default).
- **Tenants may bring their own key**: a Tenant Manager can then choose Anthropic or OpenAI with a key of their own for the
  tenant; the cost and the data go to that account and its key wins over the platform's. Off: every tenant uses yours.

**Save** appears after a change; a missing provider, model or address is said before saving. Every request runs with the rights of the
person who made it, writes are only proposed and confirmed by the person, and the chats are private to each person.

### Backups

**System › Backup and restore**.

- **Backups**: the database, the contents, the plugins and every tenant, in a zip in the data folder, with a
  `README.txt`. The key of the secrets is not inside: keep it apart. **Run now**; each backup shows when it
  started, its **Result** (**complete**, **tenants only** with the reason, **failed**), size and tenants;
  **Download**, **Delete the backup**.
- **Schedule**: **Scheduled backups** once a day at the **Hour (UTC)**, **Backups kept** (the older ones are
  deleted).
- **Restore a tenant**: from a backup, a tenant comes back as it was then (asks before replacing one that
  exists).
- **Restore an item**: choose the tenant, search by **Title**, **App** or **Owner**; the **State** says whether
  the item is still in the tenant. It comes back with what is in it and its files; tick **Also its shares
  with the people and groups that still exist** if you want them; public links never come back. If the item
  still exists, choose **As a copy** (a new item next to the current one) or **In place of the current one**
  (the current version is deleted for good). The owner gets a notification.
- **Restoring everything** is done with the server stopped: the `README.txt` inside each backup explains how.
- A backup is *tenants only* when no usable `pg_dump` matches the database version (PostgreSQL); the Docker
  image includes the client tools. A failed backup notifies every Administrator.

### Maintenance

**System › Maintenance**.

- **Maintenance mode** on: everybody sees the **Notice for everybody**, only the Administrators sign in and
  work, public links are closed. A yellow band reminds you that it is on.
- **Planned maintenance**: a **Start** and a **Notice in advance**, shown to everybody beforehand; at the time
  the maintenance mode turns on by itself. **Cancel the planned maintenance** removes it.

### Serving over plain HTTP

Mosaikit works on an address served without TLS, for example `http://10.0.0.5:49080` on a LAN, but browsers keep a few functions for secure pages (HTTPS, or `localhost`). Use HTTPS for any installation reached from other machines. Over plain HTTP:

- sign-in, the shell, the apps, copying a link or a text work (the shell falls back to a hidden field when the browser has no clipboard API);
- the **Maps** app cannot locate the person (`geolocation`);
- the `Secure` flag of the session cookie is off, because the cookie follows the scheme of `public_url`; set `public_url` to the real address, `http://...` or `https://...`;
- single sign-in through an OpenID Connect provider needs the provider to accept an `http://` redirect address, which most providers refuse outside `localhost`.


### Running as a Windows service

The desktop program (`<product>.exe`) normally shows an icon in the notification area and stops from its "Quit" item. As a service (session 0, no desktop, nobody signed in) start it with `--headless` (or `MOSAIKIT_HEADLESS=1`):

- no icon, splash window, message box or browser; errors go to the log (`<data folder>\logs\mosaikit.log`) and to the exit code: 1 after a failed start or an error at the stop, 0 after a clean stop;
- the sidecars of `sidecars.toml` start before the server, as usual;
- Ctrl+C, Ctrl+Break, closing the console, logoff and shutdown stop the server, then the database and the sidecars in reverse order, as "Quit" does; connections of browsers still open 8 seconds after the stop are closed, and every step is a line of the log; the process leaves when it is done (30 seconds at most);
- the program opens a hidden console of its own to receive these events, so a service manager that stops a console program with Ctrl+C or Ctrl+Break works (give it a stop timeout of at least 30 seconds); a manager that only kills the process leaves the database to recover at the next start;
- a second copy on the same address ends with exit code 1 instead of opening the browser.

The account of the service must be able to write the data folder; PostgreSQL started as a sidecar refuses to run as an administrator, so use a limited account such as `NetworkService`.

## Monitoring

**Monitoring**, sections:

The figures are real measures of the server: collected every minute and kept for 8 days. The page says
when it was last updated and refreshes by itself every minute.

| Section | What |
|---|---|
| **Status** | Each service (database, storage of the contents, emails, background work, plugin runtime, backups, the identity providers of OIDC tenants) with its state, version and response. |
| **Performance** | Requests and errors, response time (p50, p95, p99), sessions and emails waiting over **1 hour**, **12 hours**, **7 days**; **Show as a table**. |
| **Errors** | Server errors and error rate; the latest refused operations with **See in the log**. |
| **Tenants** | Requests, people, items, space and the **Nearest quota** of each tenant. |
| **Capacity** | Disk of the data, memory of the server, database, contents, memory of Mosaikit. |
| **Alerts** | **Alerts now** and the **Conditions**: free disk under a percentage, server errors over a percentage, emails failed in an hour, a backup failed, a service does not answer; **Who receives them** (nobody chosen: every Administrator). A crossing is notified once, until the condition clears. |

## Log

**Log**: the events of every tenant, with the column **Tenant** and its filter, the same filters, side pane
and CSV export as the log of the Tenant Manager. The **Activity** of a person shows them everywhere.
