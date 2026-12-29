# Mosaikit — Manual tests

Manual checks of what each phase of [ui-plan.md](ui-plan.md) delivers, to run by hand in the development
environment at the end of a phase. The automated tests (Rust, vitest, Playwright e2e) cover the same flows;
these checks are for a person looking at the product: what it looks like, how it reads, whether it does
what the mockup ([docs/mockup](mockup/README.md)) promises.

The document grows with the plan: every phase adds its section when it is committed.

**Every check is automated too.** Each id has its twin in `tests/manual/checks` (one Playwright test per
id, titled with the id), run on a new installation seeded like the development environment:

- The automated suite runs only on an explicit release request (about one hour); while working run one area, e.g. `cargo xtask manual-tests --area P3-`.
- `cargo xtask manual-tests` runs them all; `cargo xtask manual-tests -- --grep P3-12` runs one;
- `cargo xtask manual-tests --check` (not part of `cargo xtask ci`; run it when you add checks) fails if an id of this document has
  no automated test or an automated test has no id here, so a new check needs both;
- screenshots go to `tests/results/raw/manual-screens/<id>.png`, the results to the report of the
  automated tests; a check that cannot run automatically (Docker, an outside crawler…) is reported as
  skipped with the reason, and a known defect as an expected failure with its finding in
  [reports/qa-walkthrough.md](reports/qa-walkthrough.md).

Running them by hand stays useful: the automated checks see what can be measured, a person sees how it
looks and reads.

## Setup

1. From the `mosaikit` folder: `cargo xtask dev` (development PostgreSQL, plugins, server, Vite). Wait for
   the line `app: http://127.0.0.1:5173`.
2. Open **http://127.0.0.1:5173** in Edge or Chrome. A private window starts from a clean browser
   (no remembered language, theme or tenant).
3. After a change in `crates/**` the server is rebuilt and restarted: for a few seconds the page says
   that the server is not responding and retries by itself.

### Accounts of the development environment

| Who | Sign-in | Password | Email | Role |
|---|---|---|---|---|
| Administrator | `#/admin`, user `admin` | `mosaikit` | `admin@example.test` | platform administrator (second factor at the first sign-in) |
| Elena Ricci | tenant *Comune di Roma*, `e.ricci` | `password-prova-1` | `e.ricci@example.test` | Tenant Manager |
| Marco Esposito | *Comune di Roma*, `m.esposito` | `password-prova-1` | `m.esposito@example.test` | Tenant Manager |
| Sara Greco | *Comune di Roma*, `s.greco` | `password-prova-1` | `s.greco@example.test` | User |
| Luca Bianchi | *Comune di Roma*, `l.bianchi` | `password-prova-1` | `l.bianchi@example.test` | User |
| Davide Conti | *Comune di Roma*, `d.conti` | `password-prova-1` | `d.conti@example.test` | User, guest in *Regione Lazio* |
| Luca Verdi | *Regione Lazio*, `l.verdi` | `password-prova-1` | `l.verdi@example.test` | Tenant Manager |

Every account has an email address (it is required). `cargo xtask dev` gives the first Administrator
`admin@example.test` (`MOSAIKIT_ADMIN_EMAIL`); an Administrator created before this change adds it from
Account › Profile. The other accounts are created by you or by the automated seed with the addresses above.

On the sign-in page the **Username** field suggests these users and fills in the password (development
only). The Administrator needs an authenticator app (Google or Microsoft Authenticator, FreeOTP…): the first
sign-in shows a QR code, then 10 recovery codes; keep one, it replaces the app if needed.

If a test changes a password, a theme or a setting, put it back at the end so the next tests start from the
same state.

### How to report a problem

For each failed check write: the **id** of the check (e.g. `P1-07`), the account, what you did, what you saw
(a screenshot helps), what you expected. Text in the wrong language, a raw error code or something that
differs from the mockup counts as a problem too.

---

## Phase 0 — The new shell is the product

| Id | Check | Expected |
|---|---|---|
| P0-01 | Open http://127.0.0.1:5173 | Sign-in page: on the left the brand panel in the colours of the band, tiles in the top right corner (a few yellow), the official Mosaikit symbol (negative), the version at the bottom; on the right language, mode, the form, the legal links at the bottom right |
| P0-02 | Look at the browser tab | Favicon: the Mosaikit symbol (burgundy tiles, yellow tile) |
| P0-03 | Narrow the window under 1024 px (or a phone) | The brand panel disappears, the symbol and name stay above the form; no horizontal scroll |
| P0-04 | Sign in as `s.greco` | Home of *Comune di Roma*; sidebar: Home and the apps; top bar: sidebar button, tenant, search, language, mode, help, bell, person menu |
| P0-05 | Person menu | Account, Notifications, Access requests, Trash, Sign out |
| P0-06 | Open an app (e.g. Notes) from the sidebar | The app opens inside the shell; create an item |
| P0-07 | On that item: **Share** | Share dialog: people and groups with a level, public link, transfer of ownership |
| P0-08 | Create a public link, open it in a private window | The item read-only, without signing in |
| P0-09 | Help menu (?) | Guided tour of this page, Guide of Mosaikit, What is new, Keyboard shortcuts, version; each item opens (tour over the page, the guides, the notes of the version, the list of shortcuts) |
| P0-10 | Sign out, sign in as `e.ricci` | Sidebar with Tenant overview, the apps, Tenant management (Manage, Plugins, Shares, Usage) and Tenant settings at the bottom |
| P0-11 | Manage › People: tick a person | The action bar appears only with a selection |
| P0-12 | Manage › People › a person › Remove from the tenant | If the person owns items, asks who gets them (new owner); then removes |
| P0-13 | Shares | All the shared items of the tenant, filter by owner, app and title; Public filter; Revoke a public link |
| P0-14 | Usage | Figures of the tenant and the KPIs of the plugins |
| P0-15 | Sign in at `#/admin` as `admin` (second factor) | Platform overview with the KPIs; a stable "Platform" badge in the band |
| P0-16 | Sidebar of the Administrator | Platform overview, Tenants, People, Plugins, Monitoring, Log, System |
| P0-17 | Tenants › *Comune di Roma* | Breadcrumb, status badge, "⋯" menu with suspend/reactivate, tabs |
| P0-18 | Plugins | Installed, Updates, Catalog; activate, deactivate, Install from file |
| P0-19 | Dark mode (mode button), then light | Every page reads well in both modes; no white-on-white or invisible text |
| P0-20 | Stop the server (or wait for a rebuild) and reload the sign-in page | "The server is not responding. Trying again…", no "HTTP 502", no "No tenant available"; the form comes back by itself |

## Step 0b — English by default

| Id | Check | Expected |
|---|---|---|
| P0b-01 | Private window with the browser in English (or any language but Italian) | Sign-in and shell in English |
| P0b-02 | Language menu (top bar or sign-in): Italiano | Everything in Italian at once, including the apps; reload: the choice is kept |
| P0b-03 | Browser set to Italian, private window | Italian by default |
| P0b-04 | Sign in with a wrong password, in English and in Italian | A clear message in the chosen language, never a code |
| P0b-05 | Open `#/login/comune-roma` | Sign-in with the tenant already chosen, in the theme of that tenant if it has one (P1-10) |
| P0b-06 | Share a link to the sign-in page in Teams or a chat (needs an address reachable from outside; skip in pure local development) | A preview card with the Mosaikit image |

## Phase 1 — Settings on three levels

As Administrator (`#/admin`) unless said otherwise.

| Id | Check | Expected |
|---|---|---|
| P1-01 | System | Sections: Administrators, Passwords and sessions, Keys of outside services, Embedding, Email, Identity and appearance |
| P1-02 | System › Identity and appearance › Identity and texts: change the welcome text, upload a light and a dark logo (SVG or PNG), save | The save bar appears only after a change; the sign-in page shows the new text and logo |
| P1-03 | Upload a file that is not an image, or a big one (> 512 KB) | Refused with a clear message |
| P1-04 | Theme and mode: choose **Tessera**, save | Burgundy band and accent for the Administrator; the sign-in page in a private window uses Tessera too |
| P1-05 | Languages and formats: offer only English | The language menu disappears for everybody; put Italian back afterwards |
| P1-06 | Top bar: turn off search and help | For every tenant: no search box, Ctrl K does nothing, the help items move into the person menu; logo off: the sidebar button takes the corner. Put everything back on |
| P1-07 | Passwords and sessions: minimum length 12 | As `s.greco`, Account › Sign-in and security › Change password: the hint reads «At least 12 characters»; with a 10-character password **Update password** stays disabled |
| P1-08 | Tenants may customize it: turn off for the theme | As `e.ricci`, Tenant settings: the theme row is locked ("Managed by the Administrator") |
| P1-09 | Put the minimum back to 10 | — |
| P1-10 | As `e.ricci`: Tenant settings › Identity and appearance › Theme: choose a theme other than the platform one (Mosaikit if the platform is on Tessera after P1-08; switch of P1-08 on again) | Marked **Customized**, the whole tenant in that theme; **Restore** goes back to the platform theme (**Inherited**) |
| P1-11 | As `e.ricci`: Passwords and sessions | Values with "Platform minimum: N"; a value below the platform minimum is refused, a stricter one is accepted |
| P1-12 | As `e.ricci`: Managed by the platform | Sign-in method and the other platform rules shown read-only with a padlock |
| P1-13 | As `e.ricci`: Identity and texts: tenant name and logo | They show in the band (tenant switcher) and on `#/login/comune-roma` |
| P1-14 | As Administrator: Keys of outside services: add a key, mark it shared with tenants | After saving only the last four characters show; the switch «Shared with every tenant» appears on the saved key; Change and Remove work |
| P1-15 | As `s.greco`: Account › Keys: add a personal key | Saved and masked; the Administrator has no Keys section in Account |
| P1-16 | As Administrator: Embedding: add a site | Accepted; as `e.ricci` the tenant can choose only among the platform's sites |

## Step 1b — Plugins in English and Italian

| Id | Check | Expected |
|---|---|---|
| P1b-01 | As `s.greco`, English | Sidebar and pages of the apps in English (Notes, Tasks, Contacts, Documents, Maps, Sites) |
| P1b-02 | Switch to Italiano | Names in the sidebar ("Note", "Attività"…), fields and choice values ("personale", "lavoro") in Italian, without signing in again |
| P1b-03 | Notes: create a note with a tag, switch language | The same note, the tag shown in the language of the moment |

## Phase 2 — Notifications

| Id | Check | Expected |
|---|---|---|
| P2-01 | As `l.verdi` (*Regione Lazio*): invite `s.greco` of *Comune di Roma* (Manage › Pending › Invite: type her address, Home tenant shows *Comune di Roma*) | — |
| P2-02 | In another window signed in as `s.greco` (no reload) | The bell gets a badge by itself |
| P2-03 | Open the bell panel | The invitation with Accept and Decline, "Mark all as read", a gear, "See all" |
| P2-04 | Accept | `s.greco` can switch to *Regione Lazio* from the tenant switcher; `l.verdi` gets a notification of the answer |
| P2-05 | Share an item with another person | That person gets a notification with a link that opens the item |
| P2-06 | Create a public link on your item while someone else owns it, or vice versa | The owner is notified |
| P2-07 | See all | The Notifications page: filters (Unread, kind, period, search), selection with mark read / delete |
| P2-08 | Mark all as read | The badge disappears |
| P2-09 | Gear (or Account › Notifications) | Emails: off / immediately / daily digest; for each kind the checkboxes In the app and Email; saved after reload |
| P2-10 | As Administrator: System › Email | SMTP server, port, TLS, user, password (masked after saving), sender, footer, test message. Without a mail server in the development environment the test message fails with a readable message; with a local catcher (e.g. Mailpit on port 1025) the message arrives |
| P2-11 | Dark mode on the panel and the page | Readable, unread dot visible |

## Phase 3 — People and permissions

As `e.ricci` (Tenant Manager of *Comune di Roma*) unless said otherwise.

| Id | Check | Expected |
|---|---|---|
| P3-01 | Manage | Sections People, Groups, Permission profiles, Pending; the people table shows role and profile, groups, status, last sign-in |
| P3-02 | Permission profiles | The profile *Standard* (Default) with its people and, for each plugin, what it gives |
| P3-03 | New profile «Reader» | It appears; in its menu: Edit the permissions, Duplicate, Use for new invitations, Delete |
| P3-04 | Plugins › Notes › Access and permissions | What each permission means (Use the app, Create items, Delete items, Share items); a row per profile with check boxes; Groups and people empty |
| P3-05 | Untick Create, Delete and Share for «Reader», Save | The save bar appears only after a change; «Permissions saved» |
| P3-06 | Manage › People › Sara Greco (click the name) | Her page: tabs Profile, Sign-in, Permissions, Activity; breadcrumb back to Manage |
| P3-07 | Profile tab: Permission profile → Reader | «Profile updated»; in People her profile reads Reader |
| P3-08 | Permissions tab | Notes: Use the app ✓ (Profile Reader), Create items — ; the other plugins still from her profile |
| P3-09 | As `s.greco`, open Notes and try to create a note | Refused: «Your permission profile does not allow it» |
| P3-10 | As `e.ricci`, Plugins › Notes › Access and permissions › Add a group or person › Sara Greco, tick Create items, Save | As `s.greco` creating a note works again; her Permissions tab shows Create items from «Personal» |
| P3-11 | People: tick two people, «Change profile», «Add to a group», «Suspend» | The action bar appears only with a selection; each action applies to all of them |
| P3-12 | A suspended person (e.g. `l.bianchi`) signs in | The tenant is not offered to them any more; reactivate from their page («⋯» › Reactivate in the tenant) |
| P3-13 | Groups: click a group | Group page: Members (add, remove), Shared items, Plugins (what the group adds) |
| P3-14 | As `e.ricci`, create a note in Notes and copy its address; take the identifier after the last `/` | — |
| P3-15 | As `s.greco` open `#/t/comune-roma/item/<identifier>` | «You cannot see this item» with Access (See, Edit) and a message; Send the request; «Request sent» |
| P3-16 | As `e.ricci`: the bell | «Sara Greco asks to see «…»»; Manage › Pending lists it under Access requests with Approve and Refuse (Forward to the owner only when the manager is not the owner of the item) |
| P3-17 | Approve | `s.greco` gets «… gave you access to …»; the same address now opens the note in Notes |
| P3-18 | Sara's page › Permissions › «Why can't they see an item?» with an identifier | The steps (account, membership, use of the app, owner, shared) with ✓ or — |
| P3-19 | Sara's page › Sign-in | Send the password link: a dialog with the link to copy («it works once, until <date>»); her open sessions, Close and Close every session |
| P3-20 | Open the link in a private window | «Choose a new password» with the rule of the tenant; after saving, «Done: sign in with the new password.»; the link does not work a second time |
| P3-21 | A guest (`d.conti` seen from *Regione Lazio* as `l.verdi`) › Sign-in tab | It says that the home tenant handles password and sessions |
| P3-22 | As Administrator: the sidebar | A new item People |
| P3-23 | People | Every person (Administrators too), pills All / In several tenants / Administrators, filters by tenant, role, status, search; the Administrators link to System › Administrators |
| P3-24 | New person (home tenant, role, profile; no password) | Created; a dialog with the link to choose the password |
| P3-25 | A person › Tenants | Role and profile per tenant, suspend or remove (not the home), Add to a tenant, Move the home tenant (the person then signs in from the new one) |
| P3-26 | Select people › Send the password link | One link per person, Copy all |
| P3-27 | Italian | Every new page and message in Italian |
| P3-28 | Dark mode on the new pages | Readable, check boxes and badges visible |

## Phase 4 — Plugins

The dev environment loads the plugins of `mosaikit-plugins` from their folders (development mode), among them the sample extension *Note review*. Plugins in development mode cannot be uninstalled and there is no catalog: P4-03 and P4-20 need an installation (Docker or desktop release) or `cargo xtask e2e`, which installs them from a registry.

| Id | Check | Expected |
|---|---|---|
| P4-01 | As Administrator: Plugins | Every plugin with its icon, kind (App, Service, Extension) and version; *Note review* is an Extension; the filter Apps / Services / Extensions narrows the list |
| P4-02 | Tick two plugins | The selection bar appears only now: Update (when an update exists), Turn on, Turn off, Uninstall, Deselect |
| P4-03 | Updates and Catalog | Updates lists only newer versions with what they bring (release notes); Catalog what is not installed yet |
| P4-04 | Click *Notes* | Its page: breadcrumb to Plugins, status badge, tabs Overview, What it asks, Tenants, Extensions; the header has the buttons Turn off (Turn on when it is off) and Uninstall |
| P4-05 | What it asks | What the plugin uses: logic on the server, hooks, files, network, other plugins, database (the permissions it brings are listed in Access and permissions, not here) |
| P4-06 | Extensions tab | *Note review* (active); a link opens its page, whose What it asks lists the field «Reviewed» and the action «Mark as reviewed» |
| P4-07 | Tenants tab | One row per tenant: Available switch, whether the tenant turned it on, Restore when the tenant has its own choice; the switch «Available to every tenant» on top |
| P4-08 | Turn off «Available to Regione Lazio» | «Availability updated»; Tenants › Regione Lazio › Plugins tab: Notes «not available» |
| P4-09 | As `l.verdi` (Tenant Manager of Regione Lazio) | Notes is gone from the sidebar and from Plugins; the bell says «Notes is no longer available to the tenant»; *Note review* says «Turn on Notes first» |
| P4-10 | As Administrator: Restore for Regione Lazio | Available again; `l.verdi` gets «Notes is available to the tenant» |
| P4-11 | As `e.ricci`: Tenant management › Plugins | The plugins available to Comune di Roma with kind, version, an On switch, Access and permissions, Open for the apps |
| P4-12 | Turn Tasks off | «Turned off for the tenant»; Tasks leaves the sidebar of everybody in the tenant (as `s.greco`, after a reload: no Tasks) |
| P4-13 | Turn Notes off | A confirmation names the extensions that go off with it (*Note review*); after it, *Note review* says «Turn on Notes first»; turn Notes and Tasks on again |
| P4-14 | As `s.greco`: Notes, open a note | A column «Reviewed», and in the detail a box *Note review* with Reviewed, Reviewed by and the button «Mark as reviewed» |
| P4-15 | Mark as reviewed | The box ticks, «Reviewed by» shows Sara Greco, the column shows ✓ |
| P4-16 | A note shared with `s.greco` read only | Fields of the extension read only, no button |
| P4-17 | Switch to Italiano | «Revisionata», «Segna come revisionata»; kinds App / Servizio / Estensione in the pages of the plugins |
| P4-18 | A public link to a note, then turn Notes off in the tenant | The link stops working; on again, it works again |
| P4-19 | As Administrator: a plugin with settings (`[[config]]`), Configuration tab | A field per setting; secrets show «Saved: type to replace» and never their value; the save bar appears only after a change (none of the official plugins has settings yet: try with a package of your own) |
| P4-20 | Uninstall *Note review* (the Uninstall button of its page) | The confirmation says how many items and tenants are touched; the extension disappears, Notes keeps working; reinstall it from Catalog (Install): it comes back in the state it had before (on, with the tenants that had it), the platform remembers it |
| P4-21 | Dark mode on the new pages | Readable; switches and badges visible |

## Phase 5 — Shares, Trash, Log

As `e.ricci` (Tenant Manager of *Comune di Roma*) unless said otherwise. Notes from the Notes app are
enough as items.

| Id | Check | Expected |
|---|---|---|
| P5-01 | As `s.greco`: create a note, share it with `l.bianchi` and create a public link (Share) | — |
| P5-02 | As `s.greco`: Home | Section **Shared by me** with the note, «with Luca Bianchi · 1 public link», buttons Share and Revoke all |
| P5-03 | Revoke all, Confirm | The note leaves the section; the public link opened in a private window says it is not valid; `l.bianchi` no longer sees the note |
| P5-04 | As `s.greco`: share the note again with a public link; as `e.ricci`: Shares › pill **Public and links** | The note of Sara Greco with 1 public link; a check box on the rows that have shares or links |
| P5-05 | Tick it (or several) › **Revoke shares and links**, Confirm | «Revoked: 0 shares, 1 public links»; the row leaves the list; Sara Greco still owns the note |
| P5-06 | As `s.greco`: delete the note in Notes | It disappears from Notes and from the Home figures |
| P5-07 | Person menu › **Trash** | The note with app, when it was deleted and by whom, size, the day it will be deleted for good (30 days later) |
| P5-08 | Restore | «Restored»; the trash is empty; the note is back in Notes with its shares and links (if it had any) |
| P5-09 | Delete it again, then in the Trash the bin icon of the row › Confirm | «Deleted for good»; it cannot be restored any more |
| P5-10 | Delete two notes; Trash: select both › Restore; again › Delete for good | The bar of the selection appears only with a selection; both restored, then both gone |
| P5-11 | Empty the trash (with something inside) | Confirmation; what Sara owns or deleted is deleted for good |
| P5-12 | As `e.ricci`: Trash | The whole trash of the tenant, with the column Owner; Restore works on the items of others too |
| P5-13 | As `l.bianchi`: Trash, while Sara's note is in the trash | Not shown: only what one owns or deleted |
| P5-14 | In the Documents app: delete a folder with files, then Trash | One row for the folder (its size counts the files); Restore brings back the folder and its files |
| P5-15 | Sign out, sign in as `s.greco` with a wrong password, then as `e.ricci`: **Log** (sidebar, Tenant management) | The events of the tenant, the latest first: when, who, what (in words), on what, result |
| P5-16 | Pill **Only failures** | «Sign-in refused» for Sara Greco, result Failed |
| P5-17 | Filters Who = Sara Greco, What = Items, period Last 24 hours, search «note» | Only her events on items: Created, Moved to the trash, Restored from the trash, Deleted for good |
| P5-18 | Click an event | Side pane: who, result, app, item, event name, address, browser, details; buttons «Only Sara Greco» and «Only this item» |
| P5-19 | Only this item | A filter chip «Only this item» with its ×; the table shows the history of that note |
| P5-20 | Tick two events › Export the selected; then «Export everything as CSV» | Two CSV files: the selected events, then all the events of the filters (opens in a spreadsheet, accents included) |
| P5-21 | Older events (with more than 50 events) | The next 50 below |
| P5-22 | Manage › People › Sara Greco › Activity | Her events, the same descriptions as the Log, «See everything in the log» |
| P5-23 | Manage › Groups › a group › Activity, after adding and removing a person | «Added a person to a group», «Removed a person from a group» |
| P5-24 | As `s.greco`: open `#/t/comune-roma/log` | «Reserved to Tenant Managers» |
| P5-25 | As Administrator: **Log** (sidebar) | Every tenant, column Tenant; filter Tenant = *Comune di Roma* shows only its events; a person's page › Activity shows the person everywhere |
| P5-26 | As Administrator: System › **Retention** | Trash kept (30) and Log kept (365) days; values outside 1–365 / 30–3650 refused |
| P5-27 | Italian, and dark mode, on Trash, Log, the side pane and Shares | Everything translated (events too) and readable |

## Phase 6 — Quotas and usage

Quotas are off until the Administrator sets them: put every quota back as it was at the end (Restore,
or empty fields in System › Quotas). Storage is in GB (1 GB = 1024 MB).

| Id | Check | Expected |
|---|---|---|
| P6-01 | As Administrator: System › Quotas | «Quotas of new tenants» (Storage, People, Items, empty = no limit), «Capacity of the platform» with what is given to the tenants and what they use, the tenants with their usage and quotas |
| P6-02 | Capacity: People 1, save | The save bar appears only after the change; a warning «More is given than the platform has: people» and «Over the capacity» (tenants without a limit while a capacity is set); empty it again |
| P6-03 | Tenants › Comune di Roma › Details | A Quotas box: each quota «Of the platform: …» with Customize; Used: … |
| P6-04 | Items: Customize, type a number a little above what Comune di Roma has, save | «Of this tenant», «Quotas of the tenant saved»; System › Quotas shows it in the tenant row with «of this tenant» |
| P6-05 | As `e.ricci` (Tenant Manager): Usage | Sections Quotas, Trend, Who uses the most, Activity, Alerts; Quotas read only with «Managed by the Administrator», a bar per quota, «At the limit: …» and, when growing, «At the pace of the last 30 days the limit arrives in about N days» |
| P6-06 | Create notes until the quota of items is reached | Above 80 % an alert appears at the bottom of the sidebar (also for `s.greco`); the bell of `e.ricci` gets «Items of Comune di Roma: N% of the quota» (within a few seconds); at 100 % «the quota is used up, additions stop» |
| P6-07 | One more note | Refused; the plugin says the quota of the tenant is used up; nothing is created |
| P6-08 | Delete two notes, create one | Still refused: the notes in the trash count until they are deleted for good (Usage › Activity shows «of which in the trash»); restoring one works; empty the trash, then a new note is created; the 80 % alert comes again only after the usage went below 80 % and back above |
| P6-09 | As Administrator: Comune di Roma › People quota equal to its people today | As `e.ricci`: Manage › New user → «The tenant has reached one of its quotas…» (Italian: «Il tenant ha raggiunto una delle sue quote…»); an invitation to a person of Regione Lazio is refused the same way |
| P6-10 | Suspend a person, then create the user again | Works (a suspended membership does not count); reactivating the suspended person is refused while the tenant is full |
| P6-11 | As Administrator: Storage quota 0.001 GB (about 1 MB) for Comune di Roma | As `s.greco`: upload a file of a few MB in Documents → refused; a smaller file replaces a bigger one without problems |
| P6-12 | As `e.ricci`: Usage › Trend | A chart per quota with the line of the limit and «Show as a table»; the history grows by one day a day (on a new installation only today) |
| P6-13 | Usage › Who uses the most | By person, by group (a person in two groups counts in both), by app: items and storage |
| P6-14 | Usage › Alerts | Switches at 80 %, at 100 %, Forecast; recipients: the Tenant Managers and chosen people and groups; save; only the chosen recipients get the next alert |
| P6-15 | Tenant settings › Managed by the platform | A Quotas row (Storage …, People …, Items …) with the padlock and a link to Usage |
| P6-16 | Tenant overview of `e.ricci` | A Usage panel with the bars and Details |
| P6-17 | As `s.greco`: Account › Usage | Their items and space; «What is left in the tenant» with the quotas of storage and items; without quotas «The tenant has no quotas…» |
| P6-18 | Italian, dark mode | Everything translated («Quote», «Consumi», «Andamento», «Chi consuma di più», «Avvisi»); bars and alerts readable in dark mode |
| P6-19 | As Administrator: Restore every quota of the tenants and empty System › Quotas | No limit again; the sidebar alert disappears |

## Phase 7 — Lifecycle of the tenants and operations

As Administrator (`#/admin`) unless said otherwise. The checks create and delete a test tenant (*Test
Town*, address `test-town`): Comune di Roma and Regione Lazio are only read.

| Id | Check | Expected |
|---|---|---|
| P7-01 | Tenants › New tenant | A dialog in four steps (Tenant, Sign-in, Tenant Manager, Summary) with the bar of the steps; Next is disabled until the step is complete |
| P7-02 | Step 1: Name *Test Town* | The identifier fills in by itself (`test-town`); Trial period: turn it on and choose a date 10 days ahead (the date is empty until chosen) |
| P7-03 | Step 2 | Local accounts chosen; Identity provider (OIDC) asks issuer and client id and says that roles and the check are on the Sign-in tab |
| P7-04 | Step 3 and 4: Tenant Manager `boss` with a password, Summary, Create the tenant | The summary lists what the platform prepares by itself; the page of the tenant opens with «on trial until …» |
| P7-05 | Details of Test Town | Below the details and the quotas: Trial period (date, Update the trial, Remove the trial), Logo of the tenant (read only, or «No logo»), Export, the red area Archive or delete |
| P7-06 | Export the tenant | A link `test-town-<date>.zip` with its size; it downloads a zip with `manifest.json`, `core/…`, `plugins/…` |
| P7-07 | Archive the tenant (confirm) | The confirmation lists what it holds; the badge becomes «archived»; signing in as `boss` is refused |
| P7-08 | ⋯ › Reactivate the tenant | Back to «on trial until …»; `boss` signs in again |
| P7-09 | Tenants › ⋯ › Import a tenant, choose the zip of P7-06 | «The tenant of this export exists. Replace it?»; confirming, the tenant comes back as it was at the export |
| P7-10 | Delete the tenant | A dialog with what goes away and «Type test-town to confirm»; Delete for good stays disabled until the address is typed; then the tenant disappears from the list |
| P7-11 | Import the zip of P7-06 again | Test Town comes back with `boss` (the same people, items and files); delete it again at the end |
| P7-12 | System › Maintenance: Maintenance mode on, notice «Upgrade, back at 10», Save, confirm | A yellow band «Maintenance mode is on · only the Administrators can work» on every page of the Administrator |
| P7-13 | In a private window: the sign-in page | The notice «The platform is under maintenance» with the text; signing in as `s.greco` is refused with «The platform is under maintenance: only the Administrators sign in»; a public link answers with the maintenance page |
| P7-14 | A session of `e.ricci` opened before | At the next action it goes back to the sign-in page with the notice |
| P7-15 | Maintenance off, Save | The band disappears; `s.greco` signs in again |
| P7-16 | Planned maintenance: a start 5 minutes ahead and a notice, Save | Everybody (also `s.greco`, in the shell) sees «Maintenance planned on …» within a minute; at the time the mode turns on by itself (wait, then turn it off) |
| P7-17 | System › Backup and restore › Run now | A row «running», then «complete» (PostgreSQL with a `pg_dump` of the same version in the PATH, or SQLite) or «tenants only» with the reason (no usable `pg_dump`); size and number of tenants; Download gives the zip with `README.txt` |
| P7-18 | Restore a tenant on a backup | The tenants inside; restoring one that exists asks to replace it |
| P7-19 | Schedule: hour and backups kept, Save | Saved; with «Backups kept» 1 and another Run now only the last backup stays |
| P7-20 | Monitoring › Status | Database, Storage of the contents, Emails (off without a mail server), Background work, Plugin runtime, Backups, and the identity providers of OIDC tenants, each with its state; a row opens its detail |
| P7-21 | Performance, period 1 hour / 12 hours / 7 days | Charts of requests and errors, response time (p50, p95, p99), sessions and emails waiting; «Show as a table» gives the same numbers; a new installation says «No data yet» for the first minute |
| P7-22 | Errors | Server errors and error rate; the latest refused operations (e.g. a wrong password) with «See in the log» |
| P7-23 | Tenants | Requests in the last hour and day, people, items, space and the nearest quota of each tenant |
| P7-24 | Capacity | Disk of the data and memory as bars with what is free; database, contents, backups, memory of Mosaikit |
| P7-25 | Alerts: Free disk under 99 %, Save, wait a minute | «Alerts now» shows «Disk almost full»; the bell gets «Alert: …» once (not every minute); put the threshold back to 10 |
| P7-26 | Platform overview | The panels Services and To do (alerts, a failed backup, trials ending within a week, plugin updates) with links |
| P7-27 | Italian, dark mode, phone width | Every new page translated («Monitoraggio», «Backup e ripristino», «Manutenzione», «Archivia o elimina»); charts and badges readable in dark mode; the wizard usable on a phone |
| P7-28 | New tenant, step 2 Identity provider (OIDC), step 3 | The step is called Roles: no username, email or password of a Tenant Manager. Managed in Mosaikit asks only the usernames of the first Tenant Managers, no groups (Next refuses while it is empty); Groups of the identity provider asks the claim of the roles and the groups of the Tenant Managers and of the Users; the summary names them |

## Phase 8 — Sign-in through the identity provider of a tenant (OIDC)

**Test identity provider.** In a second terminal, from the `mosaikit` folder:
`cargo run -p mosaikit-server --bin mosaikit-fake-idp` (it prints `test identity provider:
http://127.0.0.1:5556`). Client id `mosaikit`, client secret `fake-secret`. Its people, without
passwords (a button each):

| Person | Username | Groups |
|---|---|---|
| Anna Rossi | `anna.rossi` | `mosaikit-managers`, `staff` |
| Bruno Neri | `bruno.neri` | `mosaikit-users`, `staff` |
| Carla Bassi | `carla.bassi` | none |

Use a tenant made for the test (P8-01), not *Comune di Roma*: with the provider on, its local accounts
cannot sign in. At the end put it back to local accounts (P8-14).

| Id | Check | Expected |
|---|---|---|
| P8-01 | As Administrator: Tenants › New tenant `prova-oidc` «Prova OIDC», then its page › tab **Sign-in** | Two choices, Local accounts (chosen) and Identity provider (OIDC); Accounts: 1 local account |
| P8-02 | Choose Identity provider (OIDC); issuer `http://127.0.0.1:5556`, client id `mosaikit`, client secret `fake-secret`, text of the button «Test provider» | The addresses to register appear (return, back-channel logout, after the sign-out) with a copy button |
| P8-03 | **Check the configuration** | Every line green: discovery document, PKCE (S256), signing keys, sign-out at the provider, back-channel logout |
| P8-04 | Same check with issuer `http://127.0.0.1:1` | A red line with the reason, no raw code |
| P8-05 | Where roles come from: Groups of the identity provider; Roles of the provider table: `mosaikit-managers` → Tenant Manager, `mosaikit-users` → User (Add a role twice); Save | A confirmation says the local account can no longer sign in; then «Sign-in saved»; the secret shows only its last four characters |
| P8-06 | Sign out; open `#/login/prova-oidc` | A button «Sign in with Test provider», no username and password |
| P8-07 | Click it, then «Sign in as Anna Rossi» on the page of the provider | Back in Mosaikit, in *Prova OIDC*, as Tenant Manager (Manage in the sidebar) |
| P8-08 | Account › Sign-in and security | «Identity provider of the tenant (OIDC)», no Change password |
| P8-09 | Manage › People | No «New user»; in the menu of a person no password link nor password reset |
| P8-10 | Sign out | The browser passes through the provider and comes back to the sign-in page |
| P8-11 | Sign in as Bruno Neri | User (no Manage) |
| P8-12 | Sign in as Carla Bassi | Back on the sign-in page: «Your account of the provider is not in a group allowed in this tenant» |
| P8-13 | Back-channel logout: with Anna signed in, run in a terminal `curl -X POST http://127.0.0.1:5556/_admin/backchannel -H "content-type: application/json" -d "{\"url\": \"<back-channel logout address of P8-02>\", \"sub\": \"anna.rossi\"}"` | The answer says 1 session or more; Anna's next action in Mosaikit asks to sign in again |
| P8-14 | As Administrator: tab Sign-in › Local accounts › Save | `#/login/prova-oidc` shows username and password again |
| P8-15 | As the Tenant Manager of a tenant with the provider: Tenant settings › Managed by the platform | Sign-in method «Identity provider of the tenant (OIDC)» with the padlock |
| P8-16 | Italian, and dark mode, on the Sign-in tab and on the sign-in page | Everything translated and readable |

## Phase 9 — Search, help and themes

| Id | Check | Expected |
|---|---|---|
| P9-01 | As `e.ricci`: Notes › a new note «Quarterly inspection» with the text «The pump of the north well needs a new seal» | Saved |
| P9-02 | Home, press `/` (not in a field) and type `north well` | The search opens; a pill **Notes 1** next to All, Pages, Apps; the note with a piece of its text around «north well» |
| P9-03 | Type `insp` | The note is found by the beginning of a word of its title |
| P9-04 | Arrows down to the note, Enter | The note opens in Notes |
| P9-05 | Ctrl K again, with the field empty | «Recent searches» lists `north well` (searches are remembered when one of their results was opened); choosing it searches again |
| P9-06 | As `s.greco` (same tenant): search `north well` | «No results»: the note of Elena is not shared with Sara |
| P9-07 | As `e.ricci`: share the note with Sara (read); as `s.greco` search again | Now found |
| P9-08 | As `e.ricci`: delete the note, search it | Not found (it is in the trash); restore it from the Trash: found again |
| P9-09 | As Administrator: search `roma`, then the name of one of its people (e.g. `greco`) | Pill Tenant: *Comune di Roma*; with the name, pill People: the person; a result opens the tenant or the person |
| P9-10 | As Administrator: System › Identity and appearance › Top bar: search off | No search box, `/` and Ctrl K do nothing; put it back on |
| P9-11 | As `s.greco`, on the Home: the help button (?) | A small dot: a guided tour of this page is waiting |
| P9-12 | Help › Guided tour of this page | The page darkens around the sidebar, a card «Step 1 of 5»; Next, Back, Skip the tour; Esc works, the arrow keys once the focus is in the card |
| P9-13 | Go to the end (Done), reload the page, sign in again from another browser | The dot is gone everywhere (the tour is remembered with the person) |
| P9-14 | As `e.ricci`: Manage, Plugins, Tenant settings; as Administrator: System | Manage and Plugins have their tour; System too (Administrator); Tenant settings has none (the item is greyed) |
| P9-15 | Help › Guide of Mosaikit | A dialog with the short guide; as Administrator, Identity and texts › Guide = an address: the item opens that address in a new tab (put it back empty) |
| P9-16 | Help › What is new in version 1.0.0 | The notes of version 1.0.0 (from `CHANGELOG.md`), in groups |
| P9-17 | Press `?` | Keyboard shortcuts: Ctrl K, `/`, `?`, `G H`, `G N`, `G A`, `G T` |
| P9-18 | Press `g` then `n`; `g` then `h`; `g` then `t` | Notifications, Home, Trash |
| P9-19 | Account › Appearance and language › High contrast on | Darker secondary texts and borders, thick focus ring, links underlined; the same from the mode menu (sun/moon) of the top bar |
| P9-20 | Reload, sign in from another browser | High contrast stays on; open an app: the plugin follows it; put it off |
| P9-21 | As Administrator: System › Identity and appearance › Theme and mode › **New theme**: name «Lagoon», main colour `#8fd8c8` | Two previews (light, dark); «Does it read?» lists the checks with their ratios, some in red; **Save the theme** is off |
| P9-22 | Fix it for me | «Everything reads»; Save the theme; the card «Lagoon» appears |
| P9-23 | Choose Lagoon as theme of the platform | The whole platform in the new colours, also the sign-in page in a private window |
| P9-24 | Put Mosaikit back; «Themes tenants may use»: Every theme off, Lagoon unticked | — |
| P9-25 | As `e.ricci`: Tenant settings › Identity and appearance › Theme and mode | Lagoon is not offered; **New theme** makes a theme of the tenant («made for this tenant»), editable and deletable |
| P9-26 | Choose the theme of the tenant, then delete it | The tenant uses it; after the delete it goes back to the theme of the platform |
| P9-27 | Italian and dark mode on the search, the help dialogs, the tour and the theme editor | Everything translated and readable |


## Phase 10 — Layouts and style

| Id | Check | Expected |
|---|---|---|
| P10-01 | As Administrator: System › Identity and appearance › Layout | Six cards: Teams, Console (built in), Workspace, Suite, Project, Tabs (plugins), each with a thumbnail |
| P10-02 | Choose **Console**, Save | The whole platform changes at once: sidebar as a card, breadcrumb in the band, tenant switcher in the navigation |
| P10-03 | Press Tab once on any page, then Enter | «Skip to the content» shows first; Enter moves the focus to the content |
| P10-04 | Repeat P10-02 and P10-03 with Workspace, Suite, Project and Tabs | Each arranges the frame as its card shows; the skip link, header, navigation and content are always there |
| P10-05 | In Suite open the grid button in the band | «All apps and pages» lists every app and page; a tile opens it |
| P10-06 | Narrow the window to a phone (400 px) in each layout | A menu button opens a drawer with the full tree (the grid in Suite); no horizontal scroll |
| P10-07 | Light, dark and High contrast in each layout | Everything reads |
| P10-08 | As `e.ricci`: in the navigation, Notes shows its pages (All notes, Mine, Shared, Tags › Personal, Work, Urgent) | A page opens the app on it; the breadcrumb shows app and page; a person without the permission of a page does not see it |
| P10-09 | With the rail closed (Teams) use the small arrow next to Notes | A flyout lists its pages |
| P10-10 | System › Layout: tick only Console and Teams under «Layouts the tenants may choose» | Tenant Managers are offered only those two |
| P10-11 | As Tenant Manager: Tenant settings › Layout | Inherited; **Customize**, choose another layout, Save: only that tenant changes; **Restore** goes back |
| P10-12 | Look for a layout choice in Account or the person menu | There is none: the layout is not personal |
| P10-13 | System › Style: set Corners Round, Density Compact, Font Humanist, Tabs Pill, Buttons Outline | The page previews each change before Save; after Save the whole shell and the sign-in page follow |
| P10-14 | Tenant settings › Style: customize Corners | Only the tenant changes; the other styles stay inherited |
| P10-15 | Top bar › Band image (platform and organization settings): upload a dark PNG | It shows under the band, texts readable |
| P10-16 | Upload a very bright PNG | Refused with the message about the contrast (WCAG 4.5:1) when even the strongest darkening cannot make the band texts read; with the light texts of the default theme the band darkens any image and it is accepted |
| P10-17 | Upload a medium bright PNG | Accepted, the band darkens it as needed |
| P10-18 | In Project (image from the package) set a band image in Style | The image of the Style wins; remove it: the one of the layout returns |
| P10-19 | Plugins › Layouts › open Tabs › What it contains | Arrangement of the slots, the package contents, what a layout may not do |
| P10-20 | Uninstall Tabs while it is the layout of the platform | The platform goes back to Teams |
| P10-21 | Plugins › Install from file with the Tabs package | Installed; it can be chosen again |
| P10-22 | Install a layout whose CSS has `position: fixed` or `url(https://…)` | Refused with the reason |
| P10-23 | Look for layout plugins in the plugin list of a tenant | They do not appear: the tenant chooses them in Layout |
| P10-24 | Italian and dark mode on the Layout and Style pages | Everything translated and readable |
| P10-25 | In Console, inspect an app entry of the navigation (browser tools) | `.msk-nav-item` has `data-icon` (the icon of the manifest `[[nav]]`, or the plugin id) |
| P10-26 | In Console and Workspace with a distribution that declares navigation groups, click a group heading | The apps fold and unfold like the default sidebar, the state is kept after a reload; the heading has `data-group` |
| P10-27 | Switch light and dark in the person menu in any layout | `data-mode` of `.msk-shell` follows (`light`/`dark`), and `data-theme` of `<html>` too |

## Follow-ups A — Docker backups, errors in the plugins, OIDC logout and groups

The OIDC checks use the test identity provider and a tenant set up as in Phase 8 (P8-01 … P8-05).

| Id | Check | Expected |
|---|---|---|
| FU-A-01 | (Release, with Docker) `cargo xtask release docker`, start the compose, System › Backup and restore › Run now | The backup is «complete»: the zip has `database/mosaikit.pgdump` (the image has the PostgreSQL 17 client) |
| FU-A-02 | As `s.greco`, Notes, with the Tenant Manager having removed «create» from Sara's profile (P3): create a note | The message in the app is the translated one («Your permission profile does not allow it»), in Italian too; never a code |
| FU-A-03 | Contacts: save a contact with the email `x` | The message of the plugin itself («invalid email: x»), not «Invalid request» |
| FU-A-04 | As Administrator, the OIDC tenant › Sign-in | The addresses include **Front-channel logout address** (`…/frontchannel-logout`); Check the configuration has a green line «Front-channel logout» |
| FU-A-05 | Sign in as Anna Rossi through the provider; in another tab open `http://127.0.0.1:5556/logout` | The page of the provider «Signed out» shows a small frame «Signed out of Mosaikit.»; back on the Mosaikit tab, a reload shows the sign-in page |
| FU-A-06 | Sign-in tab › **Groups of the provider in Mosaikit** on, «Only the groups starting with» empty, Save | Saved |
| FU-A-07 | Sign in as Bruno Neri, then as Anna Rossi; Manage › Groups | `staff`, `mosaikit-managers`, `mosaikit-users` marked «From the identity provider»; `staff` has Anna and Bruno; no Add, no delete, no × on the members |
| FU-A-08 | Open `staff`: its page | The badge «From the identity provider»; no «Add a member», no «Delete the group», no Remove |
| FU-A-09 | As Anna: a note in Notes › Share… › search `staff` › Share | Shared with `staff`; as Bruno (through the provider) the note is in Notes |
| FU-A-10 | Prefix `mosaikit-`, Save, sign in again as Bruno | Bruno leaves `staff` (it stays, with its shares, and Anna until her next sign-in); he stays in `mosaikit-users` |
| FU-A-11 | In another OIDC tenant: as its Tenant Manager create a Mosaikit group `staff` first, then turn the mirror on and sign in as Bruno | The group of the provider is «staff (identity provider)»; the group of Mosaikit stays as it was |
| FU-A-12 | Italian and dark mode on the Sign-in tab and on Manage › Groups | Translated and readable |

## Follow-ups B — Tabs of an extension, one item from a backup

The sample extension *Note review* (`com.mosaikit.note-review`) adds a **Review** tab to the notes.

| Id | Check | Expected |
|---|---|---|
| FU-B-01 | As `e.ricci`: the sidebar and the Home | *Note review* is not an app: not in the sidebar nor among the apps of the Home |
| FU-B-02 | Notes: open a note | Above the detail two tabs: **Detail** and **Review**; the columns and the fieldset of Note review as before |
| FU-B-03 | Review | The page of the extension inside the detail: «Review of «title»», «Not reviewed yet», a comment field, **Mark as reviewed**, the history |
| FU-B-04 | Write a comment, Mark as reviewed | «Reviewed by Elena Ricci», the comment in the history with the date; the column *Reviewed* of the note shows ✓ at once |
| FU-B-05 | Scroll the page of Notes, make the window narrower, reload | The tab stays in its place over the detail and grows with its content; nothing overflows the page |
| FU-B-06 | Arrows left and right on the tabs; Detail | The tabs move with the keyboard; on Detail the tab closes and the fields come back |
| FU-B-07 | Share the note with `s.greco` read only; as `s.greco` open it, Review | The history is there; no comment field and no button: «only who can edit the note reviews it» |
| FU-B-08 | Italian, dark mode, high contrast on the tab | Translated («Revisione», «Segna come revisionata»), readable, the colours of the shell |
| FU-B-09 | As Administrator: System › Backup and restore › Run now; when it is listed, as `e.ricci` delete the reviewed note and empty the Trash | — |
| FU-B-10 | As Administrator: **Restore an item** on that backup; tenant *Comune di Roma*, title of the note, Search | The note, its owner, «No longer in the tenant» |
| FU-B-11 | Restore, then Restore | ««title» restored»; the state becomes «In the tenant»; `e.ricci` gets a notification and finds the note with its review history |
| FU-B-12 | Restore it again | It is still in the tenant: choose **As a copy** (a second note next to the current one) or **In place of the current one** (red button: the current version is deleted for good) |
| FU-B-13 | A folder of Documents restored the same way | The folder comes back with the files in it, contents included; a file whose folder no longer exists comes back at the top |
| FU-B-14 | With «Also its shares…» ticked | The shares come back for the people and groups that still exist; public links never come back |


## Security follow-ups

The open items of the security review (docs/reports/security-review.md). SEC-08 to SEC-10 need a second
start of the development server with a wildcard `plugin_url` (below); the others work as usual.

| Id | Check | Expected |
|---|---|---|
| SEC-01 | As Administrator: System › Identity and appearance › Identity and texts: upload an SVG logo with `<script>`, with `onload=`, with `<image href="https://…">` or with `<style>` | Refused: «SVG with scripts or external references: not accepted»; a plain drawing (shapes, paths, text, gradients) is accepted |
| SEC-02 | Make a public link to a note and open `…/p/<token>/api` | Only the fields the plugin shows; fields a plugin declares `hidden = true` never appear (no official plugin has one on its own resources: covered by an automated test) |
| SEC-03 | As Administrator: in `xtask/mosaikit.dev.toml` set `[archives] max_entries = 5`, restart, import the export of a tenant | Refused: «the archive unpacks to more than the limits of the installation»; remove the setting afterwards |
| SEC-04 | Upload a static site whose zip has a file `con.txt`, `nul`, `a.` or `name ` | Refused: unsafe path |
| SEC-05 | As `e.ricci`: a password link for `s.greco` (Manage › People › Sara Greco › Sign-in); open it in two tabs and send both | One sets the password, the other says the link is not valid any more |
| SEC-06 | Look at the permissions of `<data_dir>/secret.key` (Windows: `icacls`; Linux/macOS: `ls -l`) on a new data folder | Only the owner (and SYSTEM on Windows), no inherited entries; mode `-rw-------` on Unix |
| SEC-07 | With the test identity provider (Phase 8): sign in to an OIDC tenant, sign out | The provider's logout page receives `id_token_hint` (visible in its address) and signs the person out |
| SEC-08 | Start a second server with `MOSAIKIT_PLUGIN_URL=http://*.localhost:47081/mosaikit cargo xtask dev` (or the same line in `xtask/mosaikit.dev.toml`); open Notes | The frame of Notes comes from `http://com-mosaikit-notes.localhost:47081/…`; the plugin works as usual |
| SEC-09 | In the browser, open `http://com-mosaikit-notes.localhost:47081/mosaikit/ui/com.mosaikit.tasks/` | 404: the UI of Tasks is served only on its own host |
| SEC-10 | Make a public link | Its address starts with `http://public.localhost:47081/…` and opens there |
| SEC-11 | As Administrator open Plugins › Notes › What it asks; then fetch the UI of Notes (`…/mosaikit/ui/com.mosaikit.notes/`) and look at its `Content-Security-Policy`. With a test plugin that declares `[permissions] script_eval = true`, open its What it asks and fetch its UI | Notes shows «Runs code compiled at run time: nothing» and its CSP has no `unsafe-eval` or `wasm-unsafe-eval`; the test plugin shows the permission in bold (sensitive) and only its own CSP has `'unsafe-eval' 'wasm-unsafe-eval'` in `script-src` and `worker-src`; the host page and the other plugins keep the strict policy |

## UX follow-ups — labels, keys of the plugins, own profile, guides

| Id | Check | Expected |
|---|---|---|
| UX-01 | As Administrator, the sidebar and the list of the tenants | The entry and the page title say **Tenants** (plural); the tabs of a tenant are **Details**, **People**, **Sign-in**, **Plugins** |
| UX-02 | Share an item, then open an access request and the **Permissions** tab of a person | The levels are named the same everywhere: **View**, **Edit**, **Manage** (Italian: Visualizzazione, Modifica, Gestione) |
| UX-03 | As `s.greco`, person menu | **Access requests** opens *Requests to see or edit your items* |
| UX-04 | As `e.ricci`, Manage › People | **Invite people** is the main action (and **New user** next to it in a tenant with local accounts); **Pending** has **Invite people** too |
| UX-05 | As Administrator, System › Retention | Trash, log **and notifications** kept, in days; System › Notifications no longer has the retention |
| UX-06 | As Administrator, System › Keys of outside services | Only the services the installed plugins declare (in development: *Translation service*, used by Notes); each says **Used by …**; a key stored for a service no plugin declares (if any) says *Not used by any installed plugin* and can only be removed |
| UX-07 | Add a platform key for *Translation service*, share it; as `s.greco` Account › Keys | *In use: the key of the platform*; add a personal key: *In use: your key*, masked |
| UX-08 | As `s.greco`, Account › Profile: change **Display name**, **Save** | The name changes in the band at once; as `e.ricci`, Manage › People shows the new name |
| UX-09 | Account › Profile: **Add a picture** (PNG or SVG under 512 KB), then a text file | The picture shows in Profile and in the band; the text file is refused with a clear message |
| UX-10 | As `e.ricci`, the page of `s.greco` | The picture shows on the **Profile** tab; as `l.verdi` (other tenant) it does not |
| UX-11 | **Remove the picture** | The initials come back |
| UX-12 | In an OIDC tenant (Phase 8, fake provider), Account › Profile | The name is read-only (it comes from the provider); the picture can be changed |
| UX-13 | Help › **What is new**, in English and in Italian | The notes of the version in the language of the interface |
| UX-14 | Help › **Guide of Mosaikit** as User, as Tenant Manager, as Administrator | A wide dialog with the guide of the role, tabs for the other two, in the language of the interface; links to another guide switch tab |
| UX-15 | System › Identity and texts › **Guide** set to an address | Help › Guide of Mosaikit opens that address instead |
## Performance follow-ups — Paging, KPI snapshot, Log search, SQLite writers

Needs many rows: the data of the load test (`cargo xtask perf --scale probe`, then the server of
`.dev/perf`), or create a few hundred notes and people with the API. Pages of 50 rows in the shell,
100 in the plugin lists.

| Id | Check | Expected |
|---|---|---|
| PERF-01 | As Administrator: People, with more than 50 people | 50 rows, «50 of N» and **Load more** under the list; Load more adds the next 50 without repeating rows; the counts of the filters (all, in several tenants, administrators) are those of everyone, not of the page |
| PERF-02 | People: type part of a username in the search, then a tenant or role filter | The list is searched on the server (people not loaded yet are found); clearing the search brings back the first page |
| PERF-03 | People: tick the box of the header (every shown row) | «Select all N» appears; click it: «N selected»; a bulk action (e.g. Disable, then Reactivate) applies to all N, the system administrators excluded; changing the search clears the selection |
| PERF-04 | Administrator: Tenants, with more than 50 tenants | First 50 by name, Load more, the search and the status filters on the server |
| PERF-05 | Administrator: Overview | The totals (items, space, active people) and below them «Figures of every tenant as of <time>» with **Refresh**; Refresh updates the time (on a small installation the time is always now: the figures are computed live) |
| PERF-06 | Administrator: KPIs page | The same time and the same totals as the Overview |
| PERF-07 | As Tenant Manager: Manage › People, with more than 50 members | Paged like PERF-01, searched on the server; the count of the tab is the number of every member; «Select all N» and a bulk role change apply to all; **Remove** a member still offers every member as the new owner of their items |
| PERF-08 | Manage › Groups, with more than 50 groups | Search box above the cards; the groups are searched on the server and paged with Load more; editing the members of a group still lists every member |
| PERF-09 | Manage › Shares (shared, public, all items) | Paged with Load more; the counts of the three views are those of the whole tenant; «Select all N» then Revoke removes the shares of all N items |
| PERF-10 | Notes (any plugin list of `mountCrud`), with more than 100 rows | «100 of N items» and **Load more**; the filter box searches on the server a moment after typing (rows not loaded yet are found); creating or editing a row reloads the first page |
| PERF-11 | Manage › Log: search a word of the details, an IP, a username | The matches as before (substring, any case); on PostgreSQL with `pg_trgm` the search answers in milliseconds on a large Log |
| PERF-12 | Desktop (SQLite): two windows of the same person saving notes at the same time, while a third lists them | Every save succeeds (no «database is locked»), the list keeps answering while the others write |
| PERF-13 | Share a folder with a group read only; as a member of the group: the notes of the folder, open one, try to edit it | Listed and readable, the edit refused (read access through the set rule, write checked per row); the same in the trash: not listed |

## QA follow-ups — what the QA walkthrough found, and the gaps of the mockup

| Id | Check | Expected |
|---|---|---|
| QA-01 | As Tenant Manager suspend a person who belongs to no other tenant; try to sign in as them | Refused with «Your access to this tenant is suspended: ask its Tenant Manager»; no shell, no raw server error. A person who is also a guest of another tenant signs in and lands there. Reactivate them afterwards |
| QA-02 | `anna` open in a second window, then suspend her; reload that window | A page «Your access to the tenant is suspended» with Sign out |
| QA-03 | Dark mode, Account (or any page with a list of sections at the left) | The selected section reads clearly (contrast at least 4.5:1) in every theme |
| QA-04 | As `s.greco` search for a word of a note she cannot see: no results. As the owner share the note with her; search the same word again in her window | The note is found now, without reloading; the pill «Tenants» is not offered to a User |
| QA-05 | System › Email, set a port where nobody listens, **Send a test** | A readable message in the page language («The mail server refuses the connection (host:port)»), shown on the page and in a toast; «Ready» is not red |
| QA-06 | Monitoring › Status, click **Emails**, then **Search index** | A side panel with state, version, response time and details (queue, last delivery, items waiting); the mail row is «down» while the port is closed |
| QA-07 | Plugins › *Note review* › ⋯ › Uninstall | The confirmation counts its values and the tenants where it is on, and says that installing it again brings back the choices. Install it again: it is on and off in the tenants as before |
| QA-08 | While a window is open as a user, turn on maintenance (System › Maintenance); act in that window | The sign-in page with the maintenance notice, not a bare sign-in |
| QA-09 | Home as `s.greco` | Greeting by hour; «Pick up where you left off» (items she created or changed), «Due soon» (tasks with a due date within 7 days, late ones in red; done ones are not listed), «For you» (latest notifications, link to all) |
| QA-10 | Manage › People › **Import from CSV**: a file with a header `username,name,email,role,profile,groups` and one wrong row | A preview shows the problem of the wrong row; only the good rows are created, each with a link to choose a password (emailed if there is an address); the report says «N done, M not done» |
| QA-11 | Manage › People › **Invite several people**: `username@tenant` per line, one wrong | One outcome per line; the right ones become invitations |
| QA-12 | System › Tenants › a tenant › Details | Contact person, email, phone and registration data, with the save bar only after a change |
| QA-13 | Tenant Manager › Plugins › **Ask for a plugin**; the State filter | The Administrators get a notification with the text; the filter shows On or Off plugins |
| QA-14 | Log: suspend and reactivate a person | «On what» names the person; the Activity tab of that person lists those events |
| QA-15 | Tenant › Plugins: an extension | No «Open» button; its «Use» permission says «Use the extension» |
| QA-16 | Tab through System › Identity and texts › the logos | One tab stop per action (Upload, Remove), names tell the images apart |
| QA-17 | Start the tour of a page; press the arrow keys without clicking the card | They move between the steps |

## Review round 1 - lists

| Id | Check | Expected |
|---|---|---|
| R1-L-01 | Administrator › Tenants (or People) with more than one page; scroll down | The page header (title, selection bar, actions) and the filter column stay in sight under the top bar |
| R1-L-02 | Any page with a scrolling area | Scrollbars are thin |
| R1-L-03 | Sidebar with more entries than fit | Its scrollbar shows only while the mouse is over the sidebar |
| R1-L-04 | Look at the first and at the last icon of the sidebar | No extra empty space above the first and below the last |
| R1-L-05 | Close the sidebar to icons | One uniform step separates every icon, also between the groups (Apps, Management…), with no separator line; the entries of the footer (Settings for the Tenant Manager, System for the Administrator) are anchored at the bottom of the bar |
| R1-L-06 | Administrator › Tenants: use the filter column (search, Status, Reset) | The list follows the filters; Reset brings back all; the button of the header hides or shows the column |
| R1-L-07 | Tenants: tick one row, then the box of the header | «1 selected» and the actions (Suspend, Reactivate) appear in the header; the header box selects every loaded row |
| R1-L-08 | Administrator › System: the list of sections | The sections under a heading are indented |
| R1-L-09 | A list with more than 50 rows (Tenants, People, Shares): scroll to the end | The next rows load by themselves; the count reads «N of N» at the end; Load more still works with the keyboard |
| R1-L-10 | Manage › People: click on a row (not on the checkbox, the name link or the menu) | The person opens |
| R1-L-11 | Tenant › Plugins | The button of the permissions says «Permissions» |
| R1-L-12 | Tenants list | Every tenant has its logo, or its initials on the accent colour when it has none |
| R1-L-13 | Administrator › People and Manage › People | Every person has an avatar (their picture, or the initials) |
| R1-L-14 | Administrator › a tenant | The logo (or the initials) is next to the name in the header |
| R1-L-15 | Language Italian, then English, as Administrator | Italian says «Organizzazione» / «Organizzazioni» (the role stays «Tenant Manager»); English says «Tenants» |
| R1-L-16 | Sidebar of an app with pages (Notes › Mine), open, then closed to icons | Open: the pages are indented under the app. Closed: the small arrow on the icon opens a menu with the pages and their sub-pages |
| R1-L-17 | Mockup `docs/mockup`, Home of the User, Overview of the Tenant Manager and of the Administrator | The overview is a set of widgets: fast figures, notifications, recent activity, due dates and problems, a trend; the apps are a compact strip (verified: built, see Review round 1 - overview) |

---

## Review round 1 - overview

Automated twin of every check: the test «Review round 1, overview» of `tests/e2e/specs/12-review-round1-platform.spec.ts` (the steps carry the ids). The figures come from cheap sources: counters of the overview, the snapshot of the platform figures, pages of five rows.

| Id | Check | Expected |
|---|---|---|
| R1-O-01 | Home of a User | The apps are chips in a strip under the title; then fast figures (items, unread notifications, shared by me, shared with me), «Pick up where you left off», «Due soon», «For you», «My recent activity» and «Shared by me» |
| R1-O-02 | Overview of a Tenant Manager | Chips of the apps; figures of the tenant; «Waiting for you» (access requests, invitations, public links, each with its button), «Active people» with a trend, «Recent activity» (five events of the Log), «For you», usage; then «Your space» with the personal lists |
| R1-O-03 | Platform overview (Administrator) | Figures, Services, To do, «Tenants by storage used» (top five, from the snapshot), «Requests» with a trend, «For you», «Recent errors»; the time of the figures and Refresh are still there |
| R1-O-04 | The three overviews at phone width (390 px) | One column, no horizontal scroll |
| R1-O-05 | Italian | Every widget title is translated (for example «Errori recenti», «Organizzazioni per spazio usato», «In attesa di te») |
| R1-O-06 | The three overviews in light, dark and high contrast | No serious accessibility problem (axe) |
| R1-O-07 | Tenant Manager › Manage | The sections (People, Groups, Permission profiles, Pending) are the «Show» group of the filter column; People has the search in the column and, with a row ticked, «1 selected» and the actions in the header |
| R1-O-08 | Tenant Manager › Shares and Trash | Filter column (Show, Apps, search) and selection bar in the header (Revoke shares and links; Restore, Delete for good) |
| R1-O-09 | Trash, Shared by me (Home) and Invitations (Manage › Pending) with more than one page | The next rows load while scrolling; the server answers a page (`?limit=`) with the total and the cursor |

## Review round 1 - tenant and people

Automated twin of every check: the test «Review round 1, tenant and people» of `tests/e2e/specs/12-review-round1-platform.spec.ts`.

| Id | Check | Expected |
|---|---|---|
| R1-T-01 | Administrator › Tenants › a tenant | Tabs Details, People, Sign-in, Plugins and **Quotas**; Details no longer holds the quotas; the Quotas tab has them (Customize, Restore, Used) |
| R1-T-02 | Details of a tenant: change **Name** and **Identifier**, Save, reload; put them back | The new values stay after the reload and appear in the list and in the sign-in page; an identifier already taken or with capitals and spaces is refused with a readable message |
| R1-T-03 | Quotas tab, and System › Quotas | Under **Items** a sentence says what is counted (what the people create in the apps: notes, tasks, files, maps, sites; one note, one item); Storage and People have theirs too |
| R1-T-04 | Tenant › Plugins | Every row has a pill in the last column: *active*, or why not (*not available*, *turned off*, *off in the platform*), also for a plugin not available to the tenant |
| R1-T-05 | Same page | After the sentence on availability the link **Go to the Plugins page** opens the list of the plugins |
| R1-T-06 | Plugins › *Notes* | A brochure: gallery of pictures (click the thumbnails; click the picture to enlarge it), a description in paragraphs, **Publisher** with **Author** and **Licence**; a plugin without these fields says *not declared*; in Italian the description is in Italian; the technical details are in their own card (see FC-04 for the whole page) |
| R1-T-07 | Monitoring | A line says the figures are real, collected every minute and kept for 8 days, and **Last update** with the time; after a minute the time changes by itself |
| R1-T-08 | System › Email | A paragraph says that Mosaikit needs an SMTP server and mentions the optional Mailpit container for local tests; **Send a test** is there (FC-05 for the page with no server set) |
| R1-T-09 | System › Keys of outside services (and the same page in Tenant settings and Account) | A paragraph says that the plugins declare which keys exist; with no plugin that uses keys the page says so |
| R1-T-10 | System › Administrators, menu of your row, then of another Administrator's row | **Edit name and email** is in both menus; the new name shows in the list (and in the person menu for your own; your own email is changed in Account, FC-01); the other actions (password, second factor, disable) stay absent on your own row |
| R1-T-11 | Tenant Manager › Manage › Permission profiles | A clear description of what a profile is; each card says «Access to N of M plugins» and lists them with plugin names and permission names in your language (never a plugin id like `com.mosaikit.notes`); **Rename** changes name and description; **Edit the permissions** is one compact row per plugin, with a filter when there are more than 6 |

## Feedback C - accounts, brochure, email, translation

Automated twin of every check: `tests/manual/checks/fc.ts` (and the test «14-feedback-c» of `tests/e2e/specs/14-feedback-c.spec.ts`).

| Id | Check | Expected |
|---|---|---|
| FC-01 | As Administrator: Account › Profile | The email shows (`admin@example.test` in development); **Change email** opens a dialog asking the new address, the current password and, with the second factor on, a code of the app; a wrong password is refused with a readable message; with the right password and a fresh code the new address shows |
| FC-02 | System › Administrators › **New Administrator** (name, **Email**, password), then the menu of the new row › **Edit name and email** | The email is required; one already used by another account is refused («already used by another account»); another Administrator's name and email change and the list shows them; the form does not send an empty email; in the menu of your own row the dialog has the name only and says the email is changed in Account |
| FC-03 | Account of a Tenant Manager | The text under **Details** says that the Tenant Manager of the home tenant changes the email; no **Change email** button |
| FC-04 | Plugins › each official plugin (Notes, Tasks, Maps, Sites, Documents, Contacts, Note review, the five layouts, Spanish) | A brochure: a header with icon, name, version and licence; a gallery with a picture that loads; the text under **About**; **Permissions and requirements**; **Publisher** with author, licence, version, signature and link. A click on the picture opens it large, the arrows or ← → show the next one, Esc closes. At 390 px wide nothing scrolls sideways; light and dark are both readable |
| FC-05 | System › Email with no server saved | A card **Set up email** says what is missing («the SMTP server, the sender»); **Set up** puts the cursor in **SMTP server**; **Fill in for a local test server** fills `localhost`, port 1025, security None and a sender, with the line that starts Mailpit; **Send a test** is off with «Available once the mail server is saved.»; after saving the card is gone and the badge says *Ready* |
| FC-06 | As a Tenant Manager: Notes › a note › **Translate note**; then, as Administrator, set the keys **Translation service** and **Translation service address** (shared) in System › Keys of outside services and try again | Without a key: «No translation key is set. Ask your Administrator…», nothing sent. With both: the translated title and text appear under the button; the service received the key as a bearer token; the key is never in the page. (A translation service of the test answers; no real service is called) |
| FC-07 | The development accounts of the table in Setup | Every account has an email address (`<username>@example.test`) |

---

Every phase of the plan has its section. New work adds its checks here when it is committed.

## Review round 1 - Docker

Run from `deploy/` with Docker (the build agent could not run Docker, so these are manual).
Use a copy of `.env` with new passwords. Never run them against a stack that holds data you need:
`docker compose -p mosaikit-r1 ...` uses its own project and volumes; remove them at the end with
`docker compose -p mosaikit-r1 down -v`. The static part (files, variables, realm, templates) runs in
`cargo test -p xtask deploy_check`.

| Id | Steps | Expected |
|---|---|---|
| R1-G-01 | `docker compose -p mosaikit-r1 -f compose.yml up -d`; `docker compose -p mosaikit-r1 ps` | `db` and `app` healthy; no keycloak, mail or proxy container; port 5432 not published on the host |
| R1-G-02 | `docker compose -p mosaikit-r1 exec db psql -U postgres -c "\du"` and `\l` | Role `mosaikit_app` (CREATEROLE, no superuser) and database `mosaikit` owned by it |
| R1-G-03 | Change `POSTGRES_PASSWORD`, `up -d` again without removing volumes | Database password does not change (documented: used at volume creation); app still healthy |
| R1-G-04 | Backup: `exec db sh -c 'pg_dump -U postgres -Fc mosaikit > /backups/t.dump'`, then `cp db:/backups ./b` | `./b/t.dump` exists and is not empty; `pg_restore -l` lists the tables |
| R1-G-05 | Restore the dump with the README command into an emptied database | Restore ends without errors; the app lists the same tenants |
| R1-G-06 | `--profile mail up -d`; in the app System › Email host `mail`, port 1025, no TLS; send the test message | Message appears in Mailpit `http://localhost:8025`; no mail leaves the computer |
| R1-G-07 | `--profile keycloak up -d`; open `http://localhost:8180`, sign in to the console | Realm `mosaikit` exists with client `mosaikit` (PKCE S256), groups, 3 users; Realm settings › Login: user registration off |
| R1-G-08 | Open `http://localhost:8180/realms/mosaikit/account` signed out | Login page with the Mosaikit look (card, logo, blue button), no "Register" link |
| R1-G-09 | Tenant › Sign-in with the table of the README; *Check the configuration* | Check passes (issuer reachable from the app, PKCE S256 reported) |
| R1-G-10 | Sign in to the tenant as `anna.manager` / `change-me`, then sign out, then `bruno.user`, then `carla.noaccess` | anna is a Tenant Manager, bruno a User; carla is refused (`oidc_no_role`); signing out ends the Keycloak session |
| R1-G-11 | `--profile proxy up -d` with `MOSAIKIT_URL=http://localhost`, `MOSAIKIT_PLUGIN_URL=http://plugins.localhost`, `MOSAIKIT_TRUST_PROXY=true`; open `http://localhost` | App loads through nginx; plugin UIs load from `plugins.localhost`; `docker compose logs proxy` shows no errors |
| R1-G-12 | Through the proxy upload a file of about 200 MB and run an export that lasts over a minute | Both complete (no 413, no 504) |
| R1-G-13 | Base path: `NGINX_BASE_PATH=/mosaikit`, `MOSAIKIT_URL=http://localhost/mosaikit`; recreate; open `http://localhost/mosaikit/` | App works under the path |
| R1-G-14 | Wildcard: `MOSAIKIT_PLUGIN_URL=http://*.plugins.localhost`; open a plugin UI | Its URL is `http://<plugin>.plugins.localhost/...`; each plugin on its own host |
| R1-G-15 | TLS: self-signed certificates in `nginx/certs`, enable `20-https.conf.template`, recreate; `curl -kI https://localhost` | 200 with `Strict-Transport-Security`; session cookie is `Secure` with https URLs; Notifications live update still works (websocket/stream) |
| R1-G-16 | Upgrade drill: back up, change `MOSAIKIT_VERSION` to a newer image, `up -d` | Migrations apply (`logs app`), data intact; `docker compose down -v` of the test project cleans up |

## Development tooling

Run from any checkout of the kernel. The pure logic (names, ports, slots, staleness) runs in `cargo test -p xtask`.
Use a throwaway name such as `devcheck`; never run these where a worktree with that name holds work.

| Id | Steps | Expected |
|---|---|---|
| DEV-01 | `cargo xtask worktree add devcheck`, then `cargo xtask worktree list` | `mosaikit-temp\devcheck\mosaikit` and `mosaikit-plugins` exist, branches `work-devcheck` and `devcheck-plugins`; `.worktree.env` has a port from 18200 and `MOSAIKIT_DB_SUFFIX=wt_devcheck`; the list shows them |
| DEV-02 | `cmd /c dir /AL mosaikit-temp\devcheck\mosaikit` and the same for `mosaikit-plugins` | `node_modules` (root, `ui\host`, `ui\plugin-api`, `e2e` where the main checkout has them) are `<JUNCTION>` to the main checkout |
| DEV-03 | Add a second worktree `devcheck2` | Another port, another suffix |
| DEV-04 | In `devcheck`: `cargo xtask e2e -- tests/auth.spec.ts` (any one file; add `-g "text"` for one test) | Only that file runs, on that worktree's port, in database `mosaikit_e2e_wt_devcheck` (`cargo xtask db url` + `psql -l`); `tests/results` untouched |
| DEV-05 | Start `cargo xtask e2e` in `devcheck`; start another in `devcheck2` | The second prints `waiting for a heavy-run slot 'e2e' (1 at once); held by: xtask e2e (pid ..., ...)` and starts when the first ends |
| DEV-06 | Kill the first run's `xtask.exe` from Task Manager while a second waits | The second prints `removing stale lock` and starts |
| DEV-07 | `MOSAIKIT_HEAVY_SLOTS=e2e=2` with two runs | Both run at once |
| DEV-08 | `cargo xtask clean-temp` | Sizes of every folder of `mosaikit-temp` and its `target` folders; nothing deleted |
| DEV-09 | `cargo xtask clean-temp --days 0` while a run holds a slot | The `target` of the running worktree says `in use`, others `would delete`; nothing deleted. With `--yes` they are deleted, the worktrees stay |
| DEV-10 | `cargo xtask worktree remove devcheck` and `devcheck2` | Folders gone, `git worktree list` and `git branch` do not show them (unmerged branches are reported and kept), main `node_modules` still full, database `mosaikit_e2e_wt_devcheck` gone |

## Plugin host additions

Groups in the context of the logic and the host operation `notify`. Automated twins: `cargo test -p
mosaikit-kernel --test host_ops` (PostgreSQL, and SQLite with `MOSAIKIT_TEST_BACKEND=sqlite`) and the
tests of `crates/plugin-sdk`. By hand you need a plugin that uses them (a development plugin whose
manifest has `[permissions] notify = true` and whose command calls `ctx.notify` and reads `ctx.groups`).

| Id | Steps | Expected |
|---|---|---|
| HOST-01 | As a person who is in the groups Field and Office, run a command that returns `ctx.groups` | `[{"id":…,"name":"Field"},{"id":…,"name":"Office"}]`, by name |
| HOST-02 | The same as a person in no group; then take someone out of a group and run it again | `[]`; the change shows at the next call |
| HOST-03 | Run a command that notifies the caller (title, text, place `items/1`) | One notification in the bell, from the plugin; its link opens the plugin at that place; nobody else gets one |
| HOST-04 | Share an item with Bruno (read) and not with Carla; the owner runs the command with that item | Bruno gets it, Carla and the owner do not |
| HOST-05 | Bruno (read only) runs the same command | The command succeeds; no notification is sent |
| HOST-06 | Remove `notify = true` from the manifest and run again | The command fails saying the plugin does not declare `notify` |
| HOST-07 | Notify with a place such as `<script>` or an empty title | Refused with a clear message; nothing is sent |
| HOST-08 | Notify 31 times in a minute | The 31st fails with «too many notifications» |
| HOST-09 | As a person of another tenant, name the id of an item of the first tenant | Nothing is sent to anyone, in either tenant |
## Review round 1 - auth and plugins

Sign-in, accounts, sites by address and languages (items C3, C4, D9, H1, H2, I1 and I2 of the
[review round 1](ui-plan.md)). Each check has an automated twin: the ones of the type *e2e* are in
`tests/e2e/specs/13-review1-auth-plugins.spec.ts` (same id), the ones of the type *Rust* in `crates/kernel/tests/review1.rs`.

| Id | Check | Expected | Twin |
|---|---|---|---|
| R1-A-01 | `cargo xtask dev`, open the app as **http://localhost:5173** (not 127.0.0.1) and sign in; open Files, Maps, Sites, Tasks and Notes | Every app opens in its frame: no «refused to connect». Before the fix the browser blocked the frame of every plugin when the app was opened by a name other than the one in `url` | e2e |
| R1-A-02 | As Tenant Manager, Manage › **New user**: leave **Email** empty; then fill it. Do the same in **New person** (Administrator › People), in **New tenant** (step Tenant Manager), in **New Tenant Manager** (tenant page) and with a CSV without the `email` column | The **Email** field is marked required in every form; the CSV preview says «Email required» for those rows; the server answers `email_required` if the form is bypassed. In a person without an email (made before the rule) a red note says «Email missing…» and nothing is saved until one is given | e2e + Rust |
| R1-A-03 | Sign-in page, pick the tenant, **Forgot your password?**, write `manager` (then `nobody-here`), **Send the link** — with no mail server in System › Email | The same message for both: «This installation cannot send email. Ask the Tenant Manager…». In a tenant with an identity provider the link is replaced by a note that the password is managed by the provider | e2e |
| R1-A-04 | Sites › **New site** | The form asks only for a name, a description, the zip and an optional thumbnail: there is no «Web address» choice any more (links to outside sites are made in Bookmarks, BKM-13 to BKM-16); the cards are the default view | Manual |
| R1-A-05 | Sites › **New site** with a zip that has an `index.html` | It works as before; its card has a placeholder (initial on a colour) as thumbnail until you upload one; **Open** shows the site | e2e |
| R1-A-06 | Install the plugin **Spanish** (`com.mosaikit.lang-es`) from Plugins; open the sign-in page in a private window; open the language menu | **Español** is listed with English and Italian; choosing it translates the sign-in page (the texts the plugin does not have stay in English); the choice is kept after reload. Turn the plugin off: the language disappears from the menu and a person who had chosen it goes back to English | e2e + Rust |
| R1-A-07 | Sites › **New site** with a zip whose `index.html` redirects with a meta refresh into a subfolder (`./app/main/`) that loads `../../css/x.css` and `../../js/x.js`, and whose script does `fetch('../../data.json')`; **Open** it | The css applies, the script runs and shows the content of `data.json`: every file of the site loads (no `Cross-Origin-Resource-Policy` or CORS block in DevTools) | e2e |
| R1-A-07 | With a mail server set (System › Email; in Docker `--profile mail` and Mailpit), **Forgot your password?** for `anna` (by username, then by her email address); open the message; use the link; try the same link again | One message per request with a link; the link opens **Choose a new password** and works once (then «the link is not valid any more»); a newer request cancels the older link; more than 3 requests in 15 minutes for the same person send nothing more, with the same answer on screen | Rust |
| R1-A-08 | New install (empty data folder), desktop or server with `initial_tenant`: sign in to the work tenant | The account is called **user** (not `utente`); an install made before keeps its `utente`. The account has no email: it is flagged as in R1-A-02 | Rust |
| R1-A-09 | Bookmarks › New bookmark with `http://127.0.0.1:8080`, `http://localhost`, `http://169.254.169.254/` or `http://10.0.0.1`, then Open it in the page | The bookmark is saved (an address is only looked at to fill in a title and a picture: the host name is the title, no picture); the host refuses to look at a private address: «This address is not allowed (only sites on the public Internet can be looked at)» (this installation does not allow private addresses; only the tests do); an exact `host:port` listed by the deployer in `allow_private_fetch_hosts` (e.g. `http://10.100.208.140:8301`) is looked at, the same host on another port is still refused | Rust (`the_page_probe_accepts_only_the_hosts_the_deployer_listed`) |
| R1-A-10 | Sites › open a site uploaded as a zip that has `index.html`, a `.css`, a `.js` and an image; open DevTools › Network | The page and every file of the site load with status 200; none shows `(blocked:CORP not "same-site")`, also with the app on `http://localhost:5173` and the server on `127.0.0.1` | Rust |

## Review round 2 - overviews and lists

Dense overviews, app cards with charts, pinned headers, the sidebar scrollbar and paging of every list. Each check has an automated twin in `tests/manual/checks/r2.ts` (same id).

| Id | Check | Expected | Twin |
|---|---|---|---|
| R2-01 | As Administrator open the **Platform overview** at 1440, 820 and 390 px wide, in light and dark | The counters, the services, the to-do list and the widgets share one dense grid (four columns, two, one): no big empty gaps, the widgets of a row have the same height. **Apps, in every tenant** shows one card per app (Maps, Notes, Static sites, Tasks…) with items, space, bars by kind and the figures of the plugin; **Space by app** is a donut with a legend. Nothing scrolls sideways on the phone | Playwright |
| R2-02 | As Tenant Manager and as a User open the Overview / Home at the same widths | Waiting for you, active people, recent activity, notifications, usage, pick up, due soon, my activity and shared by me fill the grid side by side; no widget leaves a hole beside it | Playwright |
| R2-03 | Open a page whose main part is a list (Tenants, People, Groups, Trash, Log, Plugins, Manage) at 1440 and 390 px; scroll the list; open the Overview and scroll | The page itself does not scroll: the header, the filters and the selection bar stay, the list fills the rest of the height beside the sidebar and scrolls inside, the header row of the table stays on top of it, and the next rows load as the end of the list comes into view. Pages that are not list-first (Overview, Account, settings) scroll as a whole | Playwright |
| R2-04 | Make the window short so that the sidebar does not fit, then move the mouse over the sidebar and away from it; scroll with the wheel and with Tab; open the app on a touch screen | The sidebar (open or closed to icons) scrolls: its scrollbar shows only while the mouse is over it (or the focus is inside, or on a touch screen) and is hidden otherwise; the wheel and the keyboard scroll it | Playwright |
| R2-05 | Open Maps, Static sites, Files and Notes (a list made by the plugin API) and compare their header with the one of a page of Mosaikit (Manage); scroll the list of each | The header of the plugin page looks the same as the Mosaikit one (height, spacing, type, border; title and line at the left, actions at the right, filters in a bar under it) and never scrolls; only the list scrolls, with the header row of its table in sight; Notes loads more rows as the end of the list comes into view | Playwright |

## Review round 2 - layout of Contacts, Tasks and Notes

The three apps follow the rules of the shell: header and filters pinned, the list scrolls inside the page, a detail panel next to it (over the list on a phone). Each check has an automated twin in `tests/manual/checks/pui.ts` (same id) and the scenario is also in e2e `15-plugin-layouts.spec.ts`.

| Id | Check | Expected | Twin |
|---|---|---|---|
| PUI-01 | Open **Contacts**, add a contact with an email and a kind of company; click its card, then **Edit**, then **Cancel** | Cards with the initials of each person in a coloured circle, the kind as a chip; the reading panel shows the name, the address as a link and **Edit**; Edit shows the form, Cancel goes back to reading; the header stays at the top while the cards scroll | Playwright |
| PUI-02 | Open **Tasks**, add an overdue task with high priority and one due next week; switch **List** / **Board**; tick the box of the overdue one | Status chips (priority), due dates (the overdue one in red); the board has Overdue, Open and Done; the ticked task moves to Done, struck through, without opening it; the view you chose is kept after a reload | Playwright |
| PUI-03 | Open **Notes**, add a note (it starts with the tag personal) and a text of several lines; open it, **Edit**, change the title, **Save**; try **Share…** | Post-its with the tag chip and the first lines; the open note is read in the panel before editing; Save shows it again; Share and the actions of the extensions still work | Playwright |
| PUI-04 | At 390 px wide (phone), in light and in dark, open each of the three apps, then an item, then press Escape | Nothing scrolls sideways; the list alone, the detail covers it when an item is open, Escape (or Close) goes back to the list with the focus on the item; the colours follow the mode | Playwright |

## Notes as post-its

Notes are coloured, slightly turned post-its with a soft shadow and a folded corner (the corner is the grip to resize). Each tag has its own colour. Twins in `tests/manual/checks/npi.ts` (and `tests/e2e/specs/17-notes-postits.spec.ts`).

| Id | Check | Expected | Twin |
|---|---|---|---|
| NPI-01 | Open **Notes**, **New note**, write a title and a text, pick a colour, add a tag, **Save**; then open the round button of the post-it and pick another colour | Post-it in the chosen colour with the title, the first lines and the tag chip in the colour of the tag; the quick menu changes the colour at once and the choice is still there after a reload; the post-it is straight under the pointer and when it has the focus | Playwright |
| NPI-02 | Drag the folded corner of a post-it; focus another post-it and press Alt and the arrow keys (Shift for bigger steps); reload the page | The post-it follows the pointer and the keys, never goes below or above the limits (160 x 120 and 480 x 480 pixels), the new size is there after the reload, the others wrap around it, nothing scrolls sideways | Playwright |
| NPI-03 | Press **Tags**: add a tag with a colour, rename a tag, change its colour, delete a tag and confirm | The tag appears in the editor of the notes with its own colour (not the colour of the note); renaming and colour show in all the notes at once; deleting asks first and removes the tag from every note; the filter by tag lists the tags that exist | Playwright |
| NPI-04 | In light and in dark mode, and at 390 px wide, look at the post-its of every colour; switch **Post-its** / **List** | Text readable on every colour in both modes (contrast of at least 4.5 to 1), the list view shows the same notes with their tags, the layout wraps on a phone | Playwright |

## Spanish coverage

Every shipped plugin carries its own translations (`lang/<code>.json` and `lang/<code>.toml` in its folder), the language plugins only the shell. The language plugin `com.mosaikit.lang-es` translates the whole shell (same keys as the Italian locale) and the manifests of the shipped plugins; the keys are compared by `ui/host/src/app/langpack.test.ts` and `crates/kernel/tests/lang_es_coverage.rs`. The texts inside the iframe of a plugin are covered only for the plugins that read them through `msk.t` (Documents, Maps, Static sites, Note review so far): `lang/ui/<plugin id>.json`, compared by `crates/kernel/tests/lang_es_coverage.rs`.

| Id | Steps | Expected | Twin |
|---|---|---|---|
| LANG-01 | Choose **Español** in Account › Appearance and language, as Administrator and as Tenant Manager; visit Home, Overview, Manage, Plugins, Shares, Usage, Log, Settings, Account and, as Administrator, System | No English text is left in the shell (apart from names, brands and technical terms); the plugin names and the labels of the fields come in Spanish; the texts inside the iframe of a plugin may stay in English | e2e `14-lang-es-coverage.spec.ts` + manual |
| LANG-02 | Open the language menu of the top bar and choose, one after the other, Español, Português, Français, Nederlands, العربية, 中文 and Русский; open Account | Every language is offered by its own name; the page takes the language (`lang`) and, for Arabic, the direction right to left (`dir`); the title of the page is in that language; no accessibility violation in any of them; going back to English restores left to right | e2e `22-languages.spec.ts` + manual |
| LANG-04 | With the settings of the languages never changed, install a language plugin (Plugins › Registry) and reload | The language is in the language menu of the top bar and is ticked in Settings › Languages and formats, at platform and tenant level, with no further step; a list saved by hand (or set by the distribution) is not changed and the new language stays off until ticked | manual |
| LANG-05 | Open the language menu of the top bar (and the language lists of Account › Appearance and of the sign-in page) in English, then in Italian | Each language shows its name in the current language (Spanish, Italian, Chinese; in Italian: spagnolo, inglese, cinese) and, below it in the menu of the top bar (beside it in the lists), its own name in a smaller serif italic (Español, Italiano, 中文); nothing is repeated when the two names are the same (English in English) | manual |
| HLP-ABOUT | Open the Help menu (?): there is one entry «About Mosaikit <version>» (no separate «What is new» and no line with the version below); open it, with Mosaikit alone and then with a distribution that has `[about]` | Mosaikit alone: title Mosaikit and under it «Version 1.4.1». A product: its name as the title and, under it, one line «Version 2.0, based on Mosaikit 1.4.1» (the base is not repeated when the product is Mosaikit itself), then licence and text of `[about]`; both show the notes of the version in a scrollable area of the dialog (no button); the person menu has no «About»; with the Help button off in the top bar the entry is in the person menu | manual + e2e `20-plugin-testing-helpers.spec.ts`, `10-search-profile-qa.spec.ts` |
| ORG-REQ | Admin › Tenants › New tenant: on every step press Next with empty fields; on the Tenant Manager step type a wrong email, a short password, then different passwords | Required fields carry «*» and a note says so; Next with missing data does not go on: it shows a red message under each missing or wrong field (required, identifier format, email format, minimum length, «The two passwords are not the same») and focuses the first; a field shows its error only after leaving it; the password has a repeat field and a 4-step strength bar (Weak, Fair, Good, Strong) | manual + e2e `09-lifecycle.spec.ts` (fills the repeat field) |
| ORG-REQ-2 | Admin › People › New person, Admin › Administrators › New Administrator, Tenant › Members › New user, and the Tenant Manager of a tenant (New Tenant Manager): press the button with empty fields, then a wrong email, a short password, different passwords; also the reset of a password | Same as ORG-REQ: «*» on required fields, red message under each wrong field and focus on the first, repeat field and strength bar on every new password (also on the reset) | manual + e2e `01-admin-and-manager.spec.ts`, `13-review1-auth-plugins.spec.ts`, `14-feedback-c.spec.ts` |
| SITES-CARDS | Sites: cards view, then List | Card: framed picture, logo and name, tags, owner pill and icon actions (edit, share, delete by permission), a light that follows the pointer, neutral layered shadow; a site with no picture gets a colour mesh of its name; clicking the picture or the name opens it; List: full-width rows with logo, name, description, size and date, the owner pill in full and icon actions | manual |
| SITES-PW-LINK | Share a static site with a public link with a password; open the link in another browser (also a private window), type the password | The site opens and loads its css, scripts and images (the address becomes `/p/<token>/~<key>/`); without the password the page asks for it; a link without password opens as before | manual |
| ICON-IMG | Choose the Studio layout; look at the sidebar and the groups | Every app of the official plugins shows its own illustrated icon (served from the plugin: `icon_image`, `media/icon.webp`), the pages of the platform keep the sprite of the layout; with another layout, or an app without the field, the line icon stays | manual |
| LANG-03 | Choose **Español**, then **العربية**, and open Documents, Maps, Static sites and, in a note, the **Review** tab | The texts inside the page of each plugin are in that language (from `lang/es.json` of the plugin: «Nueva carpeta»); a text with no translation stays in English; in Arabic the page is written from right to left; Italian and English are as before | e2e `22-languages.spec.ts` + manual |
| R2-06 | Open System and Monitoring as Administrator, and Settings, Usage, Account and Manage as Tenant Manager, at 2000 and 390 px; pick another subsection of each | The header shows the page and the selected subsection, «System › Administrators» (the page in a lighter weight, the subsection in bold, on one line, pinned like the rest of the header; the description line follows); picking another subsection changes the second part and the list at the left agrees. On the phone the page part shortens first and the subsection stays readable. A plugin page with a sub-navigation does the same through `pageHead({ section })` of plugin-api | Playwright (e2e `14-layout-apply`, and the check) |
| R2-07 | As Administrator open System › Identity and appearance at 1440 and 390 px, in light and dark, and go through its tabs (Identity, Theme, Layout, Style, Languages, Top bar); scroll the page; choose another layout and **Save** (and the same as a Tenant Manager in Settings) | Nothing overflows, overlaps or is cut at either width or in either theme; the tabs stay under the header while the page scrolls; after **Save** the shell is drawn with the new layout at once, without reloading the page | Playwright (e2e `14-layout-apply`) |
| R2-08 | Open System (or Settings, Account) with a short window and scroll the page; hover the list of sections | The list of sections stays where it is, does not scroll with the page, and has its own scrollbar when it does not fit, shown only under the mouse; the wheel scrolls it | Playwright (e2e `14-layout-apply`) |
| R2-09 | As Tenant Manager open Log, People, Groups, Trash, Shares and Plugins in a very large window (2000 x 1194) and on a phone | The header sits right under the top bar (no empty band), the filters under it are fully visible and pinned, the page has no scrollbar of its own: only the table scrolls, with its header row pinned | Playwright (e2e `14-layout-apply`, and the check) |
| R2-10 | As Tenant Manager, send a Chat call (a message such as `Chiamata avviata: [entra nella chiamata](https://meet.jit.si/mosaikit-0123456789abcdef0123456789abcdef)`, or an item whose title has a very long word without spaces); open the Overview at 1440 and 390 px | In «Recent activity» (and in «For you», «My recent activity» and the Log page) the title shows only the text of the link, with no `[...](...)` and no URL; a long word wraps or is cut inside the card, nothing leaves it | Unit test `plaintext.test.ts` |

## Tables

Every list of the host and of the plugins is drawn as the same table: the page does not scroll, the header row stays where it is and only the rows scroll, with their scrollbar under the header row; a filter box in the header of the page searches every visible field; the titles of the columns sort (first click ascending, second descending, third the order of the server); more rows load as the end of the rows comes into view (the button **Load more** stays for the keyboard). The installed plugins also have a card view, the default.

| Id | Check | Expected | Twin |
|---|---|---|---|
| TBL-01 | As Administrator open Tenants and People at 1440x900, 1280x600 and 390x844; scroll the rows; click a column title twice | The page does not scroll; the header row stays; the scrollbar of the rows starts under it; nothing of the rows shows above the header row; the first click sorts ascending, the second descending, and on a list of several pages (Tenants) the sort acts on the WHOLE list: the first row is the first (or, descending, the last) of all the tenants, not of the rows already loaded, and a column of counts is plain text, not a button; on a phone the columns scroll sideways inside the table, never the page. Then open System › Quotas (the capacity grid) and a Profiles page: the matrix has the same header style and border, its header row and first column stay in sight when it scrolls, and its scrollbars show only when it does not fit | Playwright (e2e `15-layout-contract` R-11 and R-12, and the check) |
| TBL-02 | As Tenant Manager open Files, then Maps and Static sites (table layout); as Administrator open a plugin's Extensions tab, then Manage › People › Import from CSV with a file of some rows, and Monitoring › Show as a table under a chart | The same table: fixed header row, rows scrolling under it, filter in the header, sortable titles; inside a card or a dialog it is as high as its rows up to a limit and then scrolls, with its own filter box above it and no scroll of the page | Playwright (the check) |
| TBL-03 | As Administrator open Plugins; use the switch next to the filter (grid / list); reload; filter; pick a sort in the menu of the cards; tick a card | The cards are shown first and look like the Overview of a plugin (picture, name, kind and version, description, author, signature, status); the choice of view is remembered; the filter, the sort menu (keys of the columns plus a direction) and the selection bar work in both views; a click on a card opens the plugin; Updates and Catalog have the same two views | Playwright (e2e `07-plugins`, and the check) |
| TBL-04 | Open Tenants with many tenants; scroll to the end of the rows | Only the first page of rows is loaded; the next page loads when the end comes into view, not before; after sorting by a column the list restarts from its first page (scrolled to the top) and the next page continues the same order | Playwright (e2e `15-layout-contract` R-11, and the check) |
| TBL-05 | Open the Log, scroll it past the first page and wait a few seconds | The rows and the scroll position stay as they are (the list is not reset by the clock) | Playwright (e2e `12-review-round1-platform`, and the check) |
| TBL-06 | Open a page or app with nothing in it (Plugins › Installed, Updates and Catalog, Tenants, a fresh tenant's Documents, Maps, Sites, Contacts, Tasks, Notes, Groups, Access requests, Trash, Shares, Notifications; also Manage › Pending, a group without members); then type something that matches nothing in the filter of a list | An illustration of soft tiles with a title, a short grey line and the buttons of what to do (the primary action of the page is repeated), centred in the content area, without a scrollbar (in Manage › Pending each list keeps its heading and shows a small version of the illustration with its title, one line and **Invite people**); with a filter that matches nothing only a small message and **Clear filters** | Playwright (e2e `15-layout-contract` R-10, and the check) |
| TBL-07 | Open Notes, Tasks and Contacts with some items; look at the page; click a card (or row); click another; press **Cancel** or Escape; press **New**; resize to a phone | The list takes the whole width while nothing is open; the panel appears only for a new item or the selected one (with its name read by screen readers, the focus inside it and, when it closes, back on the item); another item switches the panel; on a phone the panel is a sheet over the list; saving closes the panel for Tasks (Notes and Contacts show the saved item for reading) | Playwright (e2e `15-plugin-layouts`, layout contract R-3, and the check) |
| TBL-08 | Open Documents (as `s.greco`), upload an image, a PDF and a text file; click each in turn; click **Open** in the panel; select one file and look at the bar; hover a button of the bar | The panel shows the picture, the text and the first page of the PDF (drawn by the app, not a blank frame); **Open** shows the whole PDF page by page; the bar has only the icons (a tooltip with the name on hover or focus) next to «1 item selected»; list and panel are one flat block with one border and no gap; the panel never scrolls sideways (**Open in tab** fits); the scrollbar of the table appears only with many files | Playwright (e2e `17-documents-preview`, and the check) |
| TBL-09 | Open Documents (as `e.ricci`) in a folder with more than 100 files (upload 120 small files); look at the list, scroll to the end, press Ctrl+A, switch to the grid | Only the first 100 rows are drawn and the foot says «100 of N items» with **Load more**; scrolling to the end draws the rest and the foot reads «N of N items» without a button; Ctrl+A selects all N files (also those not drawn yet) and the bar says «N items selected»; the arrow keys move on past the drawn rows; the grid view also draws 100 cards at a time; a folder of 5000 files opens at once | Playwright (e2e `17-documents-preview`, the check, and the unit test of the file manager) |

## Sidecars of a distribution

`[[sidecars]]` in `distribution.toml` (architecture §14): extra processes or services a distribution ships next to the kernel. The desktop launcher starts them before the kernel and stops them after it; the Docker and Kubernetes releases generate a service per entry. A sidecar with a `port` is added to `MOSAIKIT_ALLOW_PRIVATE_FETCH_HOSTS` (`127.0.0.1:<port>` on the desktop, `<name>:<port>` in containers).

| Id | Steps | Expected | Twin |
|---|---|---|---|
| SC-01 | Write a distribution with two sidecars (one depends on the other) and run `cargo xtask --dist <folder> sidecars`; then break it in turn: duplicate name, unknown `depends_on`, a cycle, a port out of range or used twice, a `health` that is neither `tcp` nor a path, an entry with neither `command` nor `image` | The valid file prints the sidecars and the two address lists; every broken file is refused with a message that names the sidecar and the problem | Playwright (the check, runs xtask) |
| SC-02 | Look at the generated `compose.sidecars.yml` (`cargo xtask --dist <folder> sidecars` prints it, `release docker` writes it with `COMPOSE_FILE` in `.env`) and at `sidecars.yaml` of `release k8s` | One service (Deployment and Service on Kubernetes) per sidecar with image, env (`env:NAME` as `${NAME}` or a secret key), volumes, healthcheck or probes; the app service depends on them and gets the allowed hosts | Playwright (the check; the Docker run itself is not exercised) |
| SC-03 | Build the desktop release of a distribution with a sidecar and start the app; then rename the sidecar executable and start again; then make its health fail | Splash window: «Starting <name> (1/1)», then «Waiting for <name>»; the app opens after the sidecar is healthy; its output is in `data\logs\sidecar-<name>.log`; a killed sidecar restarts according to `restart`; Quit stops the kernel first and then the sidecars; a missing executable or a health timeout stops the start with a message that names the sidecar and the log | Playwright (the check runs the launcher tests with a fake sidecar; the splash window is not driven) |
| SC-04 | Write a distribution with a `kind = "oneshot"` sidecar (no port) and a service that `depends_on` it; run `cargo xtask --dist <folder> sidecars`; then give the oneshot a `port` or a `health` | The valid file is accepted: the oneshot is not in the address lists; the Compose output has `restart: "no"` for it and `condition: service_completed_successfully` in `app` and in the dependant; a oneshot with `port` or `health` is refused with a message that names the sidecar | Playwright (the check, runs xtask) |
| SC-05 | Add `files = [{ source, target }]` to a sidecar: first valid, then break it in turn: a missing source, a source with `..`, a duplicate target, a bad `mode` | The Compose output has a read-only bind mount per file from `sidecar-files/<name>/`; every broken file is refused with a message that names the sidecar and the file | Playwright (the check, runs xtask) |
| SC-06 | Start the desktop app of a distribution whose oneshot sidecar fails (exit code other than 0), then one whose oneshot exceeds `start_timeout_secs`, then a working one with a dependant and a `files` overlay | Splash: «Running <name> (1/2)»; a failing or too slow oneshot stops the start with a message that names the sidecar and shows the last lines of `data\logs\sidecar-<name>.log`; the dependant starts only after the oneshot succeeded; the overlay files are in `sidecars/<name>/` and are replaced at each start; the Kubernetes output (Job, initContainer that waits, ConfigMap, 512 KiB limit) is covered by the xtask unit tests | Playwright (the check runs the launcher and xtask unit tests; the splash window is not driven) |

## Deployer allow-list and seeded settings

A deployer can let plugins reach an internal service (`allow_private_fetch_hosts`) and a distribution can seed plugin settings and platform keys (`[[plugin_settings]]`, `[[service_key_values]]`, read from `plugin_settings_file`). The twins need a server started with the fixture `tests/fixtures/seed-check.toml` (`MOSAIKIT_PLUGIN_SETTINGS_FILE`, and `SEED_CHECK_TOKEN=seed-check-1234` in the environment); with a plain run they report NOT VERIFIABLE.

| Id | Check | Expected | Twin |
|---|---|---|---|
| SEED-01 | Start the server with `MOSAIKIT_ALLOW_PRIVATE_FETCH_HOSTS=127.0.0.1:9` and a plugin that lists `http://127.0.0.1:9` in its network permission and one that lists `http://127.0.0.1:10`; let each call its origin; also try `MOSAIKIT_ALLOW_PRIVATE_FETCH_HOSTS=10.0.0.0/8:80` | The first plugin passes the guard (the connection is attempted); the second, the same host on another port, is refused with «this address is not allowed»; a plugin that does not list the origin is refused by the permission check; a malformed entry stops the start with a message naming `allow_private_fetch_hosts` | Playwright (NOT VERIFIABLE: the harness server runs with `allow_private_fetch`; the cases are covered by the kernel test `deployer_allow_list_of_private_destinations`) |
| SEED-02 | Start the server with `plugin_settings_file` pointing at the fixture, `SEED_CHECK_TOKEN` set and a plugin that declares the service `translate`; as Administrator open System › Keys of outside services | The platform key of «translate» shows as set (only its last four characters), it was not typed by anyone; the page and the API answers never contain the whole value | Playwright (the check, with the fixture) |
| SEED-03 | As Administrator replace the seeded key of «translate» with another, then remove it; restart the server with the same fixture | After the restart the key is still the Administrator choice (replaced, then absent): the seed is never applied a second time and never overwrites | Playwright (the check cannot restart the server: it checks the replace and the removal; the restart is the kernel test `a_deployment_seeds_settings_and_keys_without_overwriting_the_administrator`) |
| SEED-04 | Put in the seed file an unknown plugin, an unknown setting key and a reference `env:NOT_SET_ANYWHERE`; start the server | The server starts; the log has one warning per entry naming the plugin, key or variable and never a value; the Administrator sees nothing changed | Playwright (NOT VERIFIABLE: needs a restart with a changed file; kernel test `a_seed_never_overwrites_a_value_set_before_it`) |
| SEED-05 | Add a `[[plugin_settings]]` with an unknown field, or `value = "env:"`, to `distribution.toml` and run `cargo xtask ci` (or any xtask command) | The command fails before doing anything, naming the file and the entry | Playwright (NOT VERIFIABLE: it is an xtask check, covered by `dist::tests`) |

## Plugin API 1

Phase 1 of [plugin-devkit-plan.md](plugin-devkit-plan.md): the manifest declares the versions of Mosaikit and the plugin API a plugin works with (`[requires] mosaikit`, `api`), the shell and the plugin UI agree on the API when a page opens, and an error of the logic keeps its own code up to the plugin UI (architecture §8.2 and §8.11).

| Id | Check | Expected | Twin |
|---|---|---|---|
| API-01 | As Administrator open Plugins › Installed and the brochure of a plugin (Overview tab, Permissions and requirements); then read `GET /api/admin/plugins` | Every plugin tells the range of Mosaikit it accepts and the plugin API it was built for (1); the brochure shows «Needs Mosaikit …» only for a plugin that names a range; the old `min_kernel` is gone | Playwright (`tests/manual/checks/api.ts`) |
| API-02 | As Administrator open Plugins › Updates with a catalog whose newest version of a plugin asks for another version of Mosaikit (a registry index whose entry has `"mosaikit": ">=99, <100"`) | The row shows, in the language of the interface, why it cannot be installed («Works with Mosaikit >=99, <100; this is …») and its Update button is off | Playwright (same file, the catalog answer is replaced in the page) |
| API-03 | Open an app (Contacts) and watch what the page does when it opens: the plugin sends its API in `hello`, the shell answers with its own; then, from the console of the plugin frame, send `hello` with an API newer than the shell speaks | The shell answers with API 1; a plugin that announces nothing is still served; one built for a newer API is refused with the code `incompatible_api` and a message tells the person to ask the Administrator to update Mosaikit | Playwright (same file) |
| API-04 | In Contacts try to save a contact with an invalid email; open a contact that does not exist | The logic's refusal reaches the plugin UI with its own code (`email_invalid`) and its message; the missing item keeps the code of the platform (`not_found`) | Playwright (same file) |
| API-05 | Install from a file a package whose `[requires] mosaikit` excludes this version, then one with `[requires] api = 2`, then one that still uses `abi` and `min_kernel`; load a plugin folder that uses the old keys in development | The first two are refused with one message that names the range (or the API) and the version of Mosaikit, the same in every language; the third installs; the folder logs a deprecation warning for each old key | Not automated by the browser: needs signed packages and a folder in development; kernel test `range_and_api_of_the_plugin_are_checked` and the manifest tests |
| API-06 | Install a plugin whose logic reads files (`[permissions] files_read = true`); as Administrator open its «What it asks» and its brochure; then with a plugin that does not declare it, make the logic call `files.list` | The permission shows as «Reads the files of the person who uses it» (sensitive, red) and as the chip «Reads the files you can see»; the plugin without it is refused with the code `permission_denied` | Not automated by the browser: needs a signed package with logic; kernel tests `files_ops_need_the_permission_in_the_manifest`, `files_ops_follow_the_visibility_of_the_caller`, `files_read_is_capped_and_leaks_no_path` |
| API-07 | As Anna upload a file in Documents and share it with Bruno (read); Carla gets nothing. Use a plugin with `files_read` that lists, describes and reads files | The logic sees for Anna her files, for Bruno only the shared one (level read), for Carla nothing; a file she cannot see answers `not_found`; a read of a big file is cut (`truncated`) and no answer shows a path on disk | Not automated by the browser (same kernel tests as API-06) |

## Plugin dev kit: the command-line tool

Phase 2 of [plugin-devkit-plan.md](plugin-devkit-plan.md): `mosaikit-plugin` (crate `mosaikit-plugin-cli`) does the whole loop of a plugin developer without `xtask` and without the `mosaikit` repository: `new`, `build`, `pack`, `test`, `sign`, `keygen`, `validate`, `install --server`, `doctor`. The checks run the executable in a temporary folder. Phase 3 adds the standalone templates, the six variants and the three examples (DK-08..11). Phase 4 adds the developer profile of the server, `mosaikit-plugin dev`, the developer tools of the shell and the Docker kit (DK-12..16). Phase 5 adds the conformance suite `validate --strict`, the recipes of `MockHost` and the package `@mosaikit/plugin-testing` (DK-17..20).

| Id | Check | Expected | Twin |
|---|---|---|---|
| DK-01 | In an empty folder run `mosaikit-plugin new demo --id com.test.demo --no-logic --no-ui`, `mosaikit-plugin keygen --out k.key`, then in `demo`: `validate`, `pack --no-build --key ../k.key`, and `validate dist/com.test.demo-0.1.0.mskp` | The folder is made; the new plugin validates with 0 errors and 0 warnings; the package `dist/com.test.demo-0.1.0.mskp` is made and its sha256 printed; the package validates and says its signature is valid | Playwright (`tests/manual/checks/dk.ts`, runs the executable) |
| DK-02 | Run `mosaikit-plugin doctor` | It lists the tool and plugin API version, `rustc`, `cargo`, the `wasm32` target, `node` and `npm`, each as ok, warn or FAIL with what to do; it exits with 1 only if a required one fails (Node is only a warning) | Playwright (same file) |
| DK-03 | In the plugin of DK-01 add `migrations/002_bad.sql` with `drop table core.users;` and run `validate`, then `pack --no-build`; remove it and replace the `[requires]` block of `plugin.toml` with `min_kernel = "1.0.0"` | The bad migration is an error that names its file and `validate` exits with 1; `pack` stops and makes no package; the old key and the missing `[requires]` are warnings, not errors | Playwright (same file) |
| DK-04 | Make two keys (`keygen --out a.key`, `keygen --out b.key`), run `keygen --out a.key` again, pack with `a.key`, then `sign <package> --key b.key` and `validate` it | `keygen` refuses to overwrite a key; after `sign` the package has the publisher key of `b.key` and still validates | Playwright (same file) |
| DK-05 | Pack a plugin and run `mosaikit-plugin install <package> --server <url> --user admin --password ... [--totp code]` against a running instance; run it again without `--user` | The package is installed as an Administrator would from Plugins › Install from a file, or the server's own refusal (for instance a key it does not trust) is shown with its status; without an Administrator nothing is sent | Playwright (same file, against the instance of the run) |
| DK-06 | Run `mosaikit-plugin dev` where no server executable can be found (no `--server`, no `MOSAIKIT_SERVER_BIN`, none next to the tool), then with `--server` pointing at a file that does not exist | It builds nothing and exits with 1; the message says where the server comes from (`--server <path>`, `MOSAIKIT_SERVER_BIN`, or next to the tool); a wrong path is named | Playwright (same file) |
| DK-07 | With a Rust that has no `wasm32` target, run `mosaikit-plugin new weather --no-ui --sdk-path <sdk>`, then `build --release`, `pack --release --no-build` and `test` in `weather` | `build` installs the `wasm32-unknown-unknown` target by itself, builds `logic.wasm`; the package validates; the tests of the logic pass | Not automated by the browser: it needs a toolchain without the target; the crate test `new_build_pack_validate_with_logic` runs the same flow and the toolchain tests cover `doctor` |
| DK-08 | Run `mosaikit-plugin new <name> --variant <v>` for `app`, `ui`, `service`, `extension`, `language` (name `lang-fr`, or `--lang fr`) and `layout`; run `validate` in the last three; run it for `language` without a code | Each makes a standalone folder (own `.gitignore`, no `Cargo.lock` yet) with the files of its kind: `app` has `Cargo.toml`, `src/lib.rs`, `ui/src/i18n.ts` with its test, `.oxlintrc.json`, the CI file and a README; `ui` has no crate; `service` has no UI; `extension`, `language` and `layout` validate with 0 errors and 0 warnings; the `ui` build tools are `typescript ~7.0.2` and `vite ^8.3.4`, the versions of this repository; a language without a code is refused | Playwright (`tests/manual/checks/dk.ts`) |
| DK-09 | Run `mosaikit-plugin new <name> --example todo`, then `--example insights`, then `--example note-priority`, and `validate` in each; read the `WALKTHROUGH.md` of each beside its files | Each example comes with a walkthrough that names the steps of the files; they validate; their manifests have the Italian and Spanish texts; an unknown example is refused | Playwright (same file) |
| DK-10 | Run `new` with `--kit <folder>`, without it, and with `--kit` and `--sdk-path` together | With the kit, `Cargo.toml` takes the SDK from `<kit>/sdk` and `ui/package.json` the UI package from `<kit>/plugin-api` (`file:`); without it the published versions (`mosaikit-plugin-sdk = "1"`, `^1.0.0`) are asked for; an explicit path wins over the kit; the fonts of the UI package are among the dependencies of the plugin (npm does not install the dependencies of a linked package) | Playwright (same file) |
| DK-11 | With the kit unpacked (the SDK as the crate of `cargo package`, `@mosaikit/plugin-api` as the tarball of `npm pack`), make the two examples with logic, the `ui` and `service` variants, the example extension, the plain extension, a language and a layout with `new --kit`, then `test` and `pack --release` in the four that build, `validate` and `pack --no-build` in the rest, and `validate` every package | All build with no checkout of Mosaikit beside them: the logic compiles to `wasm32`, the tests of the logic and of the UI (`vitest`) pass, the type check and the lint are clean, the UI is built, and every package validates and is signed | Not automated by the browser (about two minutes): the crate test `every_variant_builds_and_packs_from_the_kit` in `crates/plugin-cli/tests/cli.rs` |
| DK-12 | In a plugin folder run `mosaikit-plugin dev` (the server of the kit next to the tool, or `--server`) | The server starts in the developer profile on the loopback, on a free pair of ports; the tool prints the address of the app, the one of the plugins (`*.localhost`), the four test users with their password and the address of the plugin, and opens the browser on it; `/api/health` says `developer: true`; the plugin of the folder is loaded from it; Ctrl+C stops tool and server | Playwright (`tests/manual/checks/dk.ts`, `dev --no-open --no-build`) |
| DK-13 | Start the server with `developer_profile = true` and `listen = "0.0.0.0:..."`; with a `database.url` on another host; with `trust_proxy = true`; then with `developer_profile_allow_remote = true`; then without the profile | The first three refuse to start and say why; with the flag it starts and logs `DEVELOPER PROFILE ON`; without the profile nothing mentions it | Playwright (same file) |
| DK-14 | Open the app of DK-12. Before signing in read the banner; sign in as `alice` (tenant `dev`, password `mosaikit-dev`); open the plugin; open Developer tools and go through Manifest, Host calls, Permissions, Test users and Data; switch to `bob`; sign in as `manager` and open the tools with no plugin open | The banner is there at every page, before and after signing in, and lists the users before; the manifest is the one the server reads; the host calls of the plugin show with their time and their errors; the permissions are those of Alice; the four test users are listed and the switch signs in as Bob without a password; with no plugin open the panel says «Open a plugin» as an empty state; the notifications of Alice hold the welcome message of the profile | Not automated by the manual suite (it needs its own server in the profile): the e2e test `tests/e2e/specs/18-developer-profile.spec.ts` |
| DK-15 | With the page of the plugin open change `ui/dist/index.html`; change the `label` in `plugin.toml`; change a migration that already ran; use «Reset the data of this plugin» and answer No, then Yes | The frame reloads by itself with the new page; the manifest in the tools shows the new label; the changed migration is refused and the shell asks whether to delete the data of the plugin and run its migrations again, and does it only after a yes; the reset also asks first, and a No changes nothing | Not automated by the manual suite: the same e2e test |
| DK-16 | Run `cargo xtask release devkit-docker --no-build`, then `docker compose config` in the folder it writes; with the image built (`cargo xtask release devkit-docker`) run `docker compose up -d` with `PLUGIN_DIR` on a plugin folder | The folder `dist/mosaikit-dev-<version>-docker` has `compose.yml`, `.env`, `README.md`, `initdb/` and an empty `plugin/`; the compose file turns the developer profile on and publishes the ports on `127.0.0.1` only; with the image, the app answers on `http://localhost:8080` with the banner, the test users sign in and the plugin migrations run on PostgreSQL | Playwright (same file) for the folder and `docker compose config`; the real run (image build and `docker compose up`) is by hand: not automated, and not run on every machine |
| DK-17 | Run `mosaikit-plugin validate --strict` in the good fixture of `crates/plugin-cli/tests/fixtures/good`, and in every official plugin of `mosaikit-plugins` (and `mosaikit-plugin test` in a plugin made by `new`) | Each passes with 0 errors; the report says what was checked (the permissions against the calls of the logic, migrations for PostgreSQL and SQLite, the UI, i18n, the layout contract of the `mountCrud` pages); the plain `validate` does not run the suite | Playwright (`tests/manual/checks/dk.ts`) and the crate tests `the_good_fixture_passes_the_strict_suite`, `the_official_plugins_pass_the_strict_suite` |
| DK-18 | Lay each folder of `crates/plugin-cli/tests/fixtures/broken/<case>` over a copy of the good fixture and run `validate --strict`: a permission the logic uses and the manifest lacks (`notify`), one asked for and unused (`files_read`), a hook with no code, a migration that drops a table, a gap in the numbering, `create table core.x`, a UI with an outside script and an inline script, an incomplete `[i18n.it]`, a `mountCrud` page of an undeclared resource with no style import, a manifest with no description | Each exits with 1 and the message names the cause (the permission, the migration file, the page of the UI, the missing keys) | Playwright (same file) and the crate test `the_broken_fixtures_fail_the_strict_suite` |
| DK-19 | In a plugin with logic write tests with `MockHost`: `db.query` with its SQL and parameters, `notify` (the notifications it got and a refusal), `call_plugin` (`with_plugin_command`), the permissions of the caller (`with_perms`), a refused operation (`deny`) and the Files area (`with_files`: `files.list`, `files.describe`, `files.read`) | The logic runs natively against the answers; an operation with no answer fails with `MockHost: no answer for <op>`; the recipes are in the documentation of `mosaikit_plugin_sdk::testing` | Not automated by the browser: the native tests of the SDK (`cargo test -p mosaikit-plugin-sdk testing`) |
| DK-20 | In a plugin folder with `mosaikit-plugin dev` running, write a Playwright test with `@mosaikit/plugin-testing`: `attachDevServer()`, `signIn(page, url, 'alice')`, `openPlugin`, `createItem(frame, { title })`, `expectAccessible(page)`; run the unit tests of the package | The test signs in as the test user, opens the plugin and creates the item; attaching to a server that is not in the developer profile is refused; `expectAccessible` lists the serious and critical violations of axe, or passes; the package has README, CHANGELOG, version 1.0.0, explicit exports, and its unit tests pass with no server | The unit tests and the files of the package by Playwright (same file); the run against a server is by hand: not automated |
| DK-21 | On a machine with the signing key in `MOSAIKIT_SIGNING_KEY`, run `cargo xtask release devkit` (and the `release` workflow on a tag, on Windows, Linux and macOS). Unpack the archive of your platform | `dist/devkit` holds `mosaikit-devkit-<version>-<platform>.zip` (Windows) or `.tar.gz`, its `.sig`, `SHA256SUMS`, `SHA256SUMS.sig` and `RELEASE-NOTES.md`; the archive holds `bin/mosaikit-plugin` (and `bin/mosaikit-server` on Windows only), `sdk/` (the unpacked `.crate`), `plugin-api/` (the unpacked `npm pack`), `docs/devkit`, `examples/`, `docker/`, `LICENSE`, `THIRD-PARTY-NOTICES.md`, `COMPATIBILITY.md`, `trusted_key.txt`; without a key the command refuses, and says to use `--allow-dev-key` for a trial | Playwright (`tests/manual/checks/dk.ts`) for the workflow wiring, and for the archive when `target/release/mosaikit-plugin` exists (`--skip-build --allow-dev-key`); the full build on each platform and the GitHub Release are by hand: not automated |
| DK-22 | Make a folder with a release (archive, `SHA256SUMS`, `SHA256SUMS.sig`, `RELEASE-NOTES.md`) signed with a key; run `mosaikit-plugin self-update --from-dir <folder> --trusted-key <public key> --check`, then without `--check`, then with `--yes`; then with sums signed by another key, with a changed archive, and with a release whose «Breaking changes» says None | `--check` prints the version and the breaking changes and installs nothing; a release with breaking changes (or a new major version) is refused without `--yes`; with `--yes` `bin/`, `sdk/`, ... are replaced and `VERSION` is the new one; another key or a changed archive is refused (`signature`, `hash does not match`) and the kit is untouched; a patch with no breaking changes updates without `--yes` | Playwright (same file, a kit made on the spot) and the crate tests of `update.rs`; the download from GitHub is by hand: not automated |
| DK-23 | Follow `docs/devkit/signing.md`: `mosaikit-plugin keygen --out publisher.key` twice; add the public key to `trusted_keys` of a server and install a package signed with it and one signed with another key; remove the key and try again | The first run writes the key and prints the public one, the second refuses to overwrite; the package of the trusted key installs, the other is refused with `publisher key not trusted`; after the key is removed a new install is refused and the installed plugin stays until uninstalled | Playwright (same file) for `keygen` and the document (with its Italian version); the server steps are by hand: not automated here (the trust check itself is in P6) |
| DK-24 | Run `cargo xtask release devkit-notes --out <folder>` | `RELEASE-NOTES.md` starts with the version of the workspace, has «Breaking changes» (the text of the `### Breaking changes` of the changelogs, or «None.») and «Changes»; `COMPATIBILITY.md` lists platform, plugin API, SDK, UI package, `.mskp` format and, for every example and official plugin, its `[requires]` and whether it works with this kit | Playwright (same file) and the tests of `xtask/src/devkit.rs` |
| DK-25 | Run `cargo xtask release devkit-notices --out <folder>` (with `cargo-deny` installed) | `THIRD-PARTY-NOTICES.md` lists every Rust crate of the CLI and the server with its licence, and the npm packages of the UI package with the text of their licence; `cargo deny check licenses` passes (a licence outside `deny.toml` stops the command); no GPL licence appears | Playwright (same file); the `cargo deny` step runs only where `cargo-deny` is installed |
| DK-26 | `cargo metadata --no-deps`, and `cargo package -p mosaikit-mskp --list` (also `mosaikit-sql-guard`) | `mosaikit-mskp`, `mosaikit-sql-guard`, `mosaikit-plugin-sdk` and `mosaikit-plugin-cli` have version, licence, description, repository and readme and are publishable; the other crates are `publish = false`; the packages list README, CHANGELOG and the sources | Playwright (same file); `cargo install` from a registry is by hand: nothing is published |
| DK-27 | `mosaikit-product new acme-maps --into <folder>`, then `mosaikit-product validate <folder>/acme-maps`; edit `branding/brand.toml` to `logo = "gone.svg"` and `[colors] accent = "red"`, and `[product] base = "banana"`, and validate again | The new folder has `distribution.toml`, `branding/`, `plugins/`, `shared/`, `tests/`, a CI file and a README; the first validation exits 0; the second exits 1 and names the missing file, the colour and the range |
| DK-28 | In a product folder add `[defaults]` with a setting that does not exist, then a value the setting refuses, then a good one; run `mosaikit-server check-distribution <folder>` each time; add `[product] base = ">=99.0"` | The first two exit 1 with the key named; the good one exits 0 and prints what it sets; the range outside the base exits 1 and says which versions the product works with and which base this is |
| DK-29 | Start a server with a `distribution.toml` that has `[defaults]`, `[locked] keys = ["identity.footer"]`, `[languages]` and `[bootstrap] tenant = "work"`, `trial_days = 30` (kernel test `product_policy`) | The defaults are the values in use and have source «default»; the locked setting is shown locked and neither the Administrator nor a Tenant Manager can change it (`setting_locked`); the tenant `work` exists with a trial; the product name, version and licence are in the log |
| DK-30 | In a product folder with no own plugin and three official ones in `include`: `mosaikit-product build desktop --base <desktop kit>` and `build docker --base <desktop kit> --base-image mosaikit:1.0.0`. Then put an unsigned package in the registry of a copy of the base, and `[database] extensions = ["postgis"]` with SQLite, and build again | The first gives `<exe>`, `registry/` (only the three plugins), `branding/`, `mosaikit.toml`, `START.txt`; the second a `Dockerfile` `FROM` the base image, `compose.yml` and `initdb/`; the unsigned package and the extension on SQLite stop the build with a message that says why |
| DK-31 | `mosaikit-product test <folder> --server <mosaikit-server> --base <desktop kit>`; with `--upgrade-from <older server>` | It starts the product, prints the brand, the About line (`<product> <version> on Mosaikit <base>`), that the Administrator signs in, and that every own plugin is in the tenant; exits 0. With the upgrade option it runs on the older base and then on the new one with the same data. A plugin whose `[requires] mosaikit` excludes the base makes `validate` and `test` exit 1 |
| DK-33 | Start a server with `[bootstrap] tenant = "work"` and `[bootstrap.quota] storage_mb = 2`, `people = 7` (kernel test `product_policy`); then a file with `people = -1` | The tenant `work` has the quotas storage 2 MB and people 7 as its own and no limit for items (System › Quotas, page of the tenant); the negative number stops the start with a message that names `[bootstrap.quota] people` |
| DK-34 | In the reference product with Playwright installed: `mosaikit-product test --browser`; then in a folder without `node_modules` the same | The first also prints that the shell with the brand passes the layout slice (no horizontal overflow on desktop and phone) and the accessibility check; without `--browser` no browser starts; the second stops and names the packages to install |
| DK-32 | Sign in, open the menu of the person and choose **About** (a server started with a `distribution.toml` that has `[product] name`, `version` and `[about] licence`, `text`); also `GET /api/brand` | A dialog titled with the name of the product, the version, the licence, the text and «Powered by Mosaikit <version of the base>»; in Italian and Spanish the texts are translated; `/api/brand` has `about` with the same data |
| DK-38 | `mosaikit-plugin new tracker --model m.toml` with a model of two entities (a relation, a choice with a board view, Italian texts); `validate --strict`; `gen` again; a model with a relation to an entity that does not exist | The folder has `plugin.model.toml`, a manifest with both resources, navigation, KPIs and Italian texts, one KPI migration per entity, the pages and `ui/src/generated/entities.ts`; it passes the strict suite; `gen` changes nothing and never rewrites `custom.ts`; the bad model is refused with the name of the missing entity and no folder is made | Automated (`tests/manual/checks/dk.ts`; `crates/plugin-cli/tests/cli.rs`) |
| DK-39 | In that folder `add field task state:choice:open\|closed`, `add entity note --field title:text! --field task:ref:task`, then a relation to nothing, a field that exists, an entity that exists | A new choice makes a new KPI migration (`003_...`) and the first ones are not edited; the strict suite still passes; every wrong change is refused and `plugin.model.toml` is as it was | Automated (`tests/manual/checks/dk.ts`; `crates/plugin-cli/tests/cli.rs`) |
| DK-40 | `mosaikit-plugin wizard` and answer: name, id, languages, two entities with fields, a relation, views `list,board` and `cards`. Then `mosaikit-plugin dev` in the folder, open Tracker and its two pages as a user: create a project (draft), a task of that project; switch between the views; open the task again | The plugin is made as by `new --model`; each task in the list of the tasks shows the title of its project as a chip (not an id); the form of a task has a chooser of the projects of the tenant and keeps the choice when the task is opened again; the Italian texts of the manifest and of the views (Elenco, Bacheca) follow the language of the host; projects have a switch with list and board, the board has a column per option and one for the items without a value; a person who may only read the task cannot change the chooser; the empty state is the illustrated one | Manual (browser; the first half is automated in `tests/manual/checks/dk.ts`) |
| DK-41 | `mosaikit-product wizard` and answer: an id, a name, four groups of apps (some `all`, one `none`, some names), languages `it, fr`, default `fr`, SQLite, a first tenant with a trial and an email. Then `mosaikit-product validate` and `dev` in the folder | `distribution.toml` has the apps kept and `com.mosaikit.lang-fr` in `include`, `[languages]`, `[bootstrap]` and one `[[nav_groups]]` for each group that has an app; a wrong answer (a name, an app of another group, a language that does not exist, a default that is not enabled) is asked again; answers that stop half way make no folder; the product validates, starts with the sidebar in the groups chosen and French available, and the first tenant exists | Automated (`tests/manual/checks/dk.ts`; `crates/product-cli`); the start with `dev` by hand |
| DK-42 | `mosaikit-product new acme --apps tasks,calendar --languages it,es --default-language es --postgres --extensions postgis --tenant Main --trial-days 14`, then `--apps all`, then an app that does not exist, `--extensions postgis` without `--postgres`, a default language that is not enabled | The first writes the apps, the language plugin, `database = "postgres"`, the PostGIS image and the tenant; `--apps all` gives the four groups of the sidebar; every wrong one stops with a message that says what to type and makes no folder | Automated (`tests/manual/checks/dk.ts`; `crates/product-cli/tests/cli.rs`) |
| DK-43 | Make a plugin from a model with `logic = true`: a `project` and a `task` with a relation `on_delete = "restrict"`, a number `points` with `min = 1`, `max = 13`, `default = "3"`. `mosaikit-plugin dev`; as a user create a task with no points, one with 20 points, a task of a project, then delete that project; then `add entity note` and look at `plugin.toml` | A task with no points gets 3; 20 is refused with "Points: at most 13"; texts are saved trimmed; the project cannot be deleted while a task points at it ("... is used by ...") and can once the task points elsewhere; `[permissions] hooks` lists the new entity, `src/custom.rs` and `src/lib.rs` are untouched; `mosaikit-plugin test` runs the generated tests | Automated: the files and the generated tests (`tests/manual/checks/dk.ts`, `crates/plugin-cli/tests/cli.rs`), the rules in the kernel (`crates/kernel/tests/generated_logic.rs`, PostgreSQL and SQLite) and the pages in a browser (e2e `46-generated-plugin.spec.ts`) |
| DK-44 | In a plugin whose field has `references = "project"` try to save a made-up id, the id of a task, the id of a project of another tenant, then an id of a project in the trash; then trash a project a task already points at and edit that task's title | The first four are refused with "there is no such item in project"; the relation that did not change is not checked again, so the task is edited and, when the project comes back from the trash, still points at it | Automated (`crates/kernel/tests/relations.rs`) |

## Public link pages: settings and commands

Public settings and public commands of a plugin ([architecture 8.13](architecture.md)): the page of a public link may read the settings its plugin marks `public = true` and run the commands it lists in `[[public_commands]]`, read only, on the shared item. The Administrator reviews them at install, and a tenant must turn on the policy «Public commands» (off by default). Checks that need a plugin with public commands use a signed test package with logic.

| Id | Check | Expected | Twin |
|---|---|---|---|
| PL-01 | As Tenant Manager open Manage › Settings › Sharing: read «Public commands», turn it on and save, then off again; as Administrator open Plugins › Installed, a plugin of the repository, «What it asks» | The switch is off by default and keeps what is saved (Italian: «Comandi pubblici»); «Commands open to public links» says «nothing» for the official plugins | Playwright (`tests/manual/checks/pl.ts`) |
| PL-02 | As Sara make a public link on a note; open `<link>config` and send `POST <link>call/anything` (JSON body) and a form post; then revoke the link and repeat | `config` answers `{}` (the plugin has no public setting); the command is refused with 403 `command_not_public`; the form post is refused (400); after the revocation both answer 404 | Playwright (`tests/manual/checks/pl.ts`) |
| PL-03 | Install a signed package whose manifest marks one setting `public = true`, one `secret` and one plain setting, with the Administrator having set all three; open a public link of its item and read `<link>config` and `msk.publicConfig()` in the page | Only the public setting is there, with the Administrator's value; neither the secret nor the plain one; a package that marks a secret `public` is refused at install | Not automated by the browser: kernel test `secrets_never_reach_a_public_page_or_command`, `a_secret_setting_cannot_be_declared_public`, server test `public_settings_and_commands_over_http` |
| PL-04 | With the package of PL-03 declaring `[[public_commands]]`: as Administrator open «What it asks» of the plugin; as Tenant Manager leave «Public commands» off and call a command from a public link, then turn it on and call it again | The Administrator sees the commands, in red, with their description; the first call is refused (`public_commands_off`), the second runs | Not automated by the browser: kernel test `the_tenant_switch_is_off_by_default`, server test `public_settings_and_commands_over_http` |
| PL-05 | Call a public command that tries to read another item of the owner, to write (`db.exec`, an `insert ... returning`, `resource.create`, `notify`, `plugin.call`, files), and to use an id sent in its arguments; call it from a revoked, an expired and a password-locked link | It sees only the item of the link; every write and every other operation is refused and nothing changes; the three links run nothing (404 or the password page) | Not automated by the browser: kernel tests `a_public_command_sees_only_the_item_of_the_link`, `a_public_command_cannot_write_or_reach_other_operations`, `a_revoked_or_expired_link_runs_nothing`, server test `public_settings_and_commands_over_http` |
| PL-06 | Call a public command more than 30 times in a minute on one link; set a personal key, then a tenant key that is not shared, then a shared one, for a service the plugin declares, and ask for the key from a public command; read the Log | The 31st call is refused (429 `public_rate_limited`) and another link still works; a personal key and a not shared tenant key are never used, the shared tenant key, else the platform's, is; the Log has one `link.call` a minute for a link, with the command name and no arguments | Not automated by the browser: kernel tests `a_link_has_a_rate_limit`, `a_public_command_never_uses_a_personal_key`, `a_public_call_leaves_one_event_per_minute_and_no_arguments` |
| PL-07 | As Sara make a public link on a note and read the `Content-Security-Policy` header of `<link>` as an anonymous visitor; then, as Administrator, open Settings › Embedding and read the help text | `frame-ancestors` lists `'self'`, the app origin and the plugin origin (the static sites of the installation may embed the page), never `'none'` and no unrelated origin; the help text says the static sites of the installation always may | Playwright (`tests/manual/checks/pl.ts`); server tests `public_pages_are_embeddable_by_the_sites_of_the_installation_by_default`, `remember_me_and_embedding_of_public_pages` |

## Run tickets: a plugin called on behalf of a background run

Run tickets ([architecture 8.14](architecture.md)): a service of a distribution runs a process in the background and calls a plugin as the person who started it, with a ticket the person minted. A plugin lists the commands a run may call in `permissions.run_commands`; the Administrator reviews them at install. Checks that need a plugin with run commands use a signed test package with logic.

| Id | Check | Expected | Twin |
|---|---|---|---|
| RT-01 | As Administrator list the plugins; as Sara ask for a ticket (`POST /api/t/<tenant>/run-tickets`) for Notes; without a session ask for one; send a made-up ticket to `POST /api/run/<ticket>/call/<plugin>/<command>` as JSON and as a form | The official plugins declare no run commands; the ticket for Notes is refused (400 `no_run_commands`); without a session 401; the made-up ticket 401 `run_ticket_invalid`; the form post 400 | Playwright (`tests/manual/checks/rt.ts`) |
| RT-02 | With a signed package declaring `run_commands = ["step"]`: as Sara mint a ticket for `step` with a run reference, redeem it with a JSON body, read the Log | The command runs as Sara and sees `ctx.on_behalf` with the run reference (the arguments cannot set it); the Log has `run_ticket.mint` and `run_ticket.call` with the run reference and no token | Not automated by the browser: kernel tests `a_call_runs_as_the_starter_and_knows_the_run`, `mint_call_and_revoke_leave_audit_rows_with_the_run`, server test `run_tickets_over_http` |
| RT-03 | Redeem a ticket after its expiry, after its last use, after Sara revoked it, after a Tenant Manager revoked it and after the service ended the run (`DELETE /api/run/<ticket>`) | Every case answers 401 `run_ticket_invalid` and runs nothing; a person other than the starter cannot revoke it (404) | Not automated by the browser: kernel tests `an_expired_ticket_does_nothing`, `a_ticket_cannot_be_used_beyond_its_uses`, `a_revoked_ticket_does_nothing` |
| RT-04 | Redeem a ticket for another plugin, for a command Sara did not name at mint, for a command the manifest does not declare, and after an update of the plugin that drops the declaration; mint for a command the manifest does not declare | 403 `run_wrong_plugin`, `run_wrong_command`, `command_not_declared`; the mint is refused (403 `command_not_declared`); refused calls spend no use | Not automated by the browser: kernel tests `a_ticket_is_for_its_plugin_and_its_commands`, `an_update_that_drops_the_declaration_stops_the_tickets` |
| RT-05 | Mint a ticket limited to one item of Sara and call a command that reads every item, tries to change the others and to create an item at the top; try a ticket for an item of another tenant | The command sees only that item (and what is inside it) and the writes touch nothing: the database enforces it; the other tenant's item cannot be named (404); a ticket without a list sees all of Sara's items and none of another tenant's | Not automated by the browser: kernel tests `the_resource_scope_is_enforced_by_the_database`, `the_ticket_of_one_tenant_never_reaches_another`, database test `run_ticket_scope_caps_the_level` (PostgreSQL and SQLite) |
| RT-06 | After minting, take back a share, suspend Sara in the tenant, disable her account, remove her from the tenant and turn the plugin off, redeeming after each | The rights are the ones of the moment of the call: the item whose share was taken back is gone, the other cases are refused | Not automated by the browser: kernel tests `the_rights_of_the_person_are_the_ones_of_the_call`, `a_suspended_removed_or_turned_off_person_gets_no_call` |
| RT-07 | Redeem a ticket with a changed character, a short, a long and a non-hex token; look for the token in the database and the Log; mint with a lifetime over 60 minutes, more than 1000 uses, a long reference, over 64 resources; send arguments over 256 KiB; mint more than 30 tickets and make more than 120 calls with one ticket in a minute; call `plugin.call` from a run command | Every forged token 401; only a hash is stored, never the token; the limits answer 400 `args_too_large` or 400, then 429 `run_rate_limited` (a refused call spends no use); `plugin.call` is refused | Not automated by the browser: kernel tests `a_forged_or_tampered_token_is_refused`, `the_raw_token_is_not_kept_anywhere`, `limits_on_size_lifetime_and_number`, `minting_and_calling_are_rate_limited`, `a_call_on_behalf_cannot_call_other_plugins_or_mint` |
| RT-08 | Install the package of RT-02 as Administrator and open «What it asks» of the plugin; open the plugin's brochure | A row «Commands a background run may call» lists the commands in red as sensitive (Italian: «Comandi che un run in background può chiamare»), and the brochure has the chip «Runs commands for background runs» | Not automated by the browser: needs the package of RT-02; manifest test `run_commands`, validate test `run_commands_need_a_mosaikit_that_knows_them` |
## Schedules: the worker that runs the jobs

Schedules ([architecture 8.17](architecture.md)): a person puts a job of a plugin on a timetable and a worker of the kernel runs it as that person, through a service of the distribution. Checks that need a plugin with `[[schedules]]` and a service use a signed test package with logic and a fake service on the loopback; their automated twin is `crates/kernel/tests/schedule_worker.rs` (PostgreSQL and SQLite) and `schedule_runs_over_http` in `crates/server/tests/http.rs`.

| Id | Check | Expected | Twin |
|---|---|---|---|
| SD-01 | As Administrator list the plugins; as Sara register a schedule of Notes (`POST /api/t/<tenant>/schedules`), run one now, take one over and read its runs (`/run`, `/take-over`, `/runs`) with a made-up id, and without a session | The official plugins declare no schedules; Notes is refused (400 `schedule_not_declared`); a made-up id answers 404 on `run`, `take-over` and `runs`; without a session 401 | Playwright (`tests/manual/checks/sd.ts`) |
| SD-02 | With a package that declares a schedule whose target is a service on the loopback: register it, make it due (set `next_run_at` in the past) and wait for the worker (30 seconds) | The service receives one `POST` with the shared key as `Authorization: Bearer` and the tenant, the author, the schedule and the ticket in the body; it answers 202 with a run id; the run shows `running` with that id; the schedule is not run again while it runs; when the service answers `succeeded` the run is `succeeded` and the ticket stops working | Automated (`a_due_schedule_is_pushed_with_a_ticket_and_its_result_is_read`) |
| SD-03 | Before the run is due: suspend Sara in the tenant by other means, then turn the plugin off for the tenant in another case | Nothing is sent and no ticket is made; the schedule is paused (`author_inactive`, then `plugin_off`), the Log has `schedule.skipped`, the Tenant Managers get a notification when it is the author; reactivating Sara resumes nothing | Automated (`the_rights_of_the_author_are_checked_when_the_run_is_due`, `a_plugin_that_is_off_pauses_the_schedule_with_its_own_reason`) |
| SD-04 | Make the service answer 500 five runs in a row; then let a run last past its limit | The next run is brought forward to a retry (5, 10, 20, 40 minutes); at the fifth failure the schedule is paused (`failures`) and its author is notified; a run past `max_runtime_minutes` (at most 60) is `timed_out` and its ticket stops working; the service key is nowhere in the Log | Automated (`five_failures_in_a_row_pause_the_schedule_and_tell_the_author`, `a_run_past_its_deadline_is_timed_out`) |
| SD-05 | Register a schedule with the time zone `Europe/Rome` and one with `Mars/Base`; read the next run of a `30 2 * * *` schedule for the night the clocks go forward and the night they go back; stop the kernel for 3 hours across a fire time of two schedules, one with `catch_up_once` | The unknown zone is refused (400 `bad_time_zone`); in Rome the fire times follow the local clock; the missing 02:30 runs once just after the gap and the doubled one runs once, the first time; after the downtime the schedule without the flag skips the run (`missed`), the one with it runs once | Automated (`crates/kernel/src/cron.rs` unit tests, `the_time_zone_of_a_schedule_is_validated_and_used`, `a_late_schedule_skips_its_missed_runs_unless_it_catches_up_once`) |
| SD-06 | As a Tenant Manager take over a schedule whose author was removed; as Sara (not a manager) and as Bruno (another member) try the same; then run it now twice | The manager now owns it, it is active and runs as the manager (the ticket is theirs); the Log has `schedule.takeover`; Sara gets 403 `manager_only` and Bruno 404; run-now answers the run, and the second one 409 `already_running`; a paused schedule answers 409 `schedule_paused` | Automated (`a_tenant_manager_takes_a_schedule_over_and_it_runs_as_them`, `run_now_goes_through_the_same_gate_and_never_overlaps`, `schedule_runs_over_http`) |
| SD-07 | Start two kernels on one PostgreSQL with three due schedules (or call the claim twice at once) | Each schedule is claimed by one worker only and runs once; a lease that ended (a worker that died) lets another worker claim the schedule again | Automated (`two_workers_never_claim_the_same_schedule`) |

## Grouped sidebar navigation

A distribution can group the apps of the sidebar (`[[nav_groups]]` of its `distribution.toml`, [architecture 14.3](architecture.md)). The twins that need groups use the fixture `tests/fixtures/nav-groups-check.toml` (`MOSAIKIT_PLUGIN_SETTINGS_FILE`, `NAV_FIXTURE=1` in the run); the interaction is driven by `tests/e2e/specs/19-nav-groups.spec.ts`.

| Id | Check | Expected | Twin |
|---|---|---|---|
| NAV-01 | Start the server with the fixture; sign in as Tenant Manager, open the sidebar (button in the top bar), look at the apps; collapse «Work», reload the page; switch the language to Italian | Instead of the flat list of apps the sidebar shows the headings «Work» and «Data», each with its apps (icon and name) in the order of the file; an app listed in two groups is in the first one only; apps listed nowhere stay flat at the bottom under «Other apps»; the collapsed state of «Work» is still there after the reload; the heading reads «Lavoro» in Italian; the light and the dark mode both read well | Playwright (the check reads what the server sends, with the fixture; the sidebar is driven by the e2e spec) |
| NAV-02 | Close the sidebar to icons; click the icon of «Work», then close it and leave the pointer resting on the icon, then pass quickly over the icons; use the arrow keys, Enter and Escape; open the sidebar again and move among the entries with the arrow keys; repeat at 400 px wide | The closed sidebar shows one icon and a short name per group, all at the same distance from each other (inside a group, between groups, before Settings); the click opens a menu with the apps and, indented, the pages of an app; the arrow keys move in the menu, Enter opens the page, Escape closes it and the focus goes back to the icon (when it was opened with the keyboard); the pointer on the icon opens the menu at once, it closes shortly after the pointer leaves the icon and the menu, a click on the icon of an open menu keeps it open; while typing in a field of the page with the pointer resting on an icon, the menu opens and the typing goes on in the field; icons with a menu show no tooltip, icons without one do; in the open sidebar Up, Down, Home and End move among the heading and the apps; on the phone the drawer shows the groups open | Playwright (NOT VERIFIABLE in the manual run: covered by the e2e spec) |
| NAV-03 | In the file list a plugin that is not installed, the same plugin in two groups, a group without plugins, two groups with the same id, an icon name the shell does not know; start the server | The server starts; the log has one warning per problem; the unknown plugin is not shown, the plugin stays in the first group, the empty group is hidden, the first of the two same-id groups wins, the group with the unknown icon uses the default folder icon | Playwright (NOT VERIFIABLE: needs a restart with a faulty file; covered by `navgroups::tests`, `dist::tests` and `navgroups.test.ts`) |
| NAV-04 | Start the server without `nav_groups` and sign in | The sidebar lists the apps flat under «Apps», as before; the other layouts (Console, Workspace, Project, tabs, and the ones of a `layout.toml`) show the flat list in every case | Playwright (the check, without the fixture) |
| NAV-05 | Start the server with the fixture; sign in, open the sidebar, select an app with pages; close the sidebar to icons and open the menu of a group; repeat in the dark mode | No separator line between groups or items and no blue line above, below or beside the selected entry (open sidebar and rail); the selected entry has a soft background with the accent colour on icon and label, readable in both modes; in the open sidebar the apps are indented under the group heading and the pages of an app one level deeper; «Overview» and «Settings» keep their short name in the open sidebar (full name as tooltip); the menus show the icon of each entry before its name, also on «Open ...» | Playwright (NOT VERIFIABLE in the manual run: visual, covered by the e2e spec) |
| NAV-06 | Close the sidebar; open Account › Appearance and language and switch off «Names under the icons»; switch it on again; reload with it off | Closed: Settings (Tenant Manager) or System (Administrator) sit at the bottom of the bar, whatever the number of apps; with the switch off the icons stay with no name below them and a little lower, the name shows as a tooltip and is still read by a screen reader, the entries stay at the bottom; the choice is kept in the browser and follows at once; the open sidebar always shows the names | Playwright (NOT VERIFIABLE in the manual run: covered by the e2e spec) |


## Directory search for plugins

A plugin with `permissions.directory` can search the people and groups of the current tenant ([architecture 8.15](architecture.md)): only a Tenant Manager or a person who may share in the plugin, id, username and name only, active members only. Checks that need a plugin with the permission use a signed test package with logic.

| Id | Check | Expected | Twin |
|---|---|---|---|
| DIR-01 | As Administrator list the plugins; as Sara search the directory through Notes (`POST /api/t/<tenant>/p/com.mosaikit.notes/directory/search`); without a session do the same | The official plugins do not declare `directory`; Sara is refused (403 `permission_denied`); without a session 401 | Playwright (`tests/manual/checks/dir.ts`) |
| DIR-02 | With a signed package declaring `directory = true`: search as the Tenant Manager, as a person with the share right, as a person whose profile has no share right, and through a copy of the package without the permission | The first two get rows; the third and the copy get `permission_denied` | Not automated by the browser: kernel tests `a_member_with_the_share_right_and_the_manager_find_people`, `only_who_may_manage_or_share_can_search`, `the_logic_asks_through_the_host` |
| DIR-03 | Search for a name that exists in this tenant, in another tenant, for a disabled person and for a person whose membership is suspended; read the answer | Only the active members of this tenant; a row has `id`, `username`, `name` and nothing else (no email); groups have `id` and `name` | Not automated by the browser: kernel tests `only_the_tenant_of_the_caller_is_searched`, `disabled_and_suspended_people_are_hidden` |
| DIR-04 | Search with an unknown kind, no text, a blank text, 65 characters, a control character, a limit of 0, -3 and "5", then with limits 3 and 1000 and none, over a tenant with more than 50 matches | Invalid ones are refused (400 `invalid_argument`); 3 rows, 50 rows and 20 rows; always the same order | Not automated by the browser: kernel tests `the_arguments_are_checked`, `the_limit_has_a_default_and_a_cap` |
| DIR-05 | Search from a public command of a public link and from a command called with a run ticket | Both refused (`permission_denied`); nothing is returned | Not automated by the browser: kernel tests `it_is_refused_in_a_public_link`, `it_is_refused_in_a_call_on_behalf_of_a_run` |
| DIR-06 | Search 31 times in a minute as one person; read the Log | The 31st is refused (429 `directory_rate_limited`) and another person is not held back; the Log has one `directory.search` event for the person and plugin in that minute, with the kind only: no text, no rows | Not automated by the browser: kernel tests `searches_are_rate_limited`, `the_audit_log_has_one_event_a_minute_and_no_query` |
| DIR-07 | Install the package of DIR-02 as Administrator and open «What it asks» of the plugin; open its brochure | A row «Searches the people and groups» in red as sensitive (Italian: «Cerca tra le persone e i gruppi») and the chip «Searches the people of the tenant» | Not automated by the browser: needs the package of DIR-02; manifest test `directory_permission`, validate test `directory_needs_a_mosaikit_that_knows_it` |

## Contextual top band for a resource on the full page

A plugin that shows a resource on the full page can change the top band of the shell ([architecture 8.16](architecture.md), `msk.band` of the dev kit): no search, the tenant, a View | Edit switch, the people connected, a comments button. No official plugin uses it yet, so these checks use a test page of a plugin that calls `msk.band.set`; the logic of the state and the controls are covered by vitest (`ui/host/src/app/contextband.test.ts`, `ContextBand.test.tsx`, `ui/plugin-api/src/band.test.ts`). Not run in the browser by the author.

| Id | Check | Expected | Twin |
|---|---|---|---|
| BAND-01 | Open a page that calls `msk.band.set({ search: false, mode: { value: 'view', canEdit: true }, presence: [...], comments: { open: false, count: 2 } })`, as a person with more than one tenant, then with a single tenant | The search box is gone; the tenant (with the selector only for more than one tenant) stays at the left; the View \| Edit switch is in the middle; the avatars and the comments button with the badge «2» come before the language, mode, help, bell and person menu, which are unchanged | Playwright (NOT VERIFIABLE: needs a test page of a plugin; the state is covered by `contextband.test.ts` and `ContextBand.test.tsx`) |
| BAND-02 | With `canEdit: true` flip the switch with the mouse and with Space and Enter; make the page answer with `band.set` and the new value; then set `canEdit: false` | `onChange` of the page is called with `edit` and `view`; the switch moves only when the page sets the new value; with `canEdit: false` the switch is replaced by the label «Read only» and an `edit` value is shown as view | Playwright (NOT VERIFIABLE: needs a test page; covered by `ContextBand.test.tsx`, `contextband.test.ts` and `band.test.ts`) |
| BAND-03 | Set 2, 3, 4 and 60 people (one with a name of 200 characters, one with markup in the name); hover and tab over the avatars | Up to three avatars with initials (derived from the name when missing), then «+N» (50 people at most); the name in the tooltip and read by a screen reader, «+N» announced with the names it stands for; the markup is shown as text; below 640 px wide the avatars are hidden and the rest stays | Playwright (NOT VERIFIABLE: needs a test page; covered by `contextband.test.ts` and `ContextBand.test.tsx`) |
| BAND-04 | Press the comments button with the mouse and with the keyboard; make the page set `open: true` and `count: 12`, then `count: 0`, `count: 100000` and `count: 1.5` | `onToggle` of the page is called; the button is pressed (`aria-expanded` true) while `open` is true; the badge shows 12, nothing for 0 and 9999 for 100000; 1.5 is refused and the band is unchanged; the button has no `aria-controls` until a panel with the id `msk-comments-panel` exists | Playwright (NOT VERIFIABLE: needs a test page; covered by `ContextBand.test.tsx` and `contextband.test.ts`) |
| BAND-05 | With the band set: go back to the list of the plugin, open another plugin, open another route of the shell, reload the page; also let a page of the plugin call `msk.band.reset()` | The band is the normal one after each; a second frame (a tab of an extension) cannot reset or set it | Playwright (NOT VERIFIABLE: needs a test page; the owner and reset rules are covered by `contextband.test.ts`) |
| BAND-06 | From the test page send `band.set` with wrong values: `search: "no"`, `mode: "edit"`, `presence: "x"`, `comments: { open: "y" }`; try to pass HTML, a class name, a URL and the names of the language, bell or person controls | Each wrong call fails with «invalid band ...» and the band stays as it was; nothing but plain text is shown; tenant, language, mode, help, bell and person menu cannot be hidden or changed | Playwright (NOT VERIFIABLE: needs a test page; covered by `contextband.test.ts`) |
| BAND-07 | Look at the band in light, dark and the high contrast mode, in a theme with a dark and one with a light band, with a band image; read the controls with the keyboard only and with a screen reader; use 400 px wide | Texts and icons stay readable (at least 4.5:1); the switch is announced as a switch named «Edit mode», avatars by name, the comments button as «Comments» with the number and its state; every control takes the focus in a visible order; at 400 px nothing overflows | Playwright (NOT VERIFIABLE: the contrast of every band colour is computed by `contextband.test.ts`; the rest needs a test page and a screen reader) |
| BAND-08 | Switch the language to Italian and, with the Spanish language plugin on, to Spanish | The texts of the band (View, Edit, Read only, Edit mode, Comments, the people and the tooltips) are translated | Playwright (NOT VERIFIABLE: needs a test page; the keys are checked by `langpack.test.ts`) |
| BAND-10 | Sites › open a site as a person who can edit it; then **Edit** the site, **Logo** › choose a picture (png, jpeg, webp or gif, also a large one) › **Save**, open it again; open a site that has no logo; press the back button; switch to Italian and to dark | While a site is open the search bar is gone and, in the middle of the band, there are the back button, the logo and the name of the site; a site without a logo shows the default one (a globe); the picture is reduced to at most 128 px; the back button brings back to the list of sites and the search bar is there again; the block is readable in both themes and in both languages | Playwright (NOT VERIFIABLE: the dev server is needed; covered by `contextband.test.ts`) |
| BAND-09 | From a test page call `msk.band.set({ back: { label: 'Back to the list', onClick } })`; look at the band; press the button with the mouse and with the keyboard; send a label with markup, one of 200 characters and an empty one; open another route | An arrow-left icon button sits on the left right after the tenant, named and with a tooltip «Back to the list» (read as text, never HTML, cut to 80 characters); pressing it calls `onClick` once; an empty or non-text label makes the call fail with `invalid band back label`; the button is gone after the route changes | Playwright (NOT VERIFIABLE: needs a test page; the checks and the event are covered by `contextband.test.ts` and `band.test.ts`) |

## Sidebar: back to the list and hover menus

The icon of the open plugin in the sidebar returns to the list of the plugin when a detail page is open, and the menus of the icons open on hover ([refactoring-ui](refactoring-ui.md), `msk.onNavReselect` of the dev kit). The plugin colours follow the theme of the shell, not the colours of `brand.toml`.

| Id | Check | Expected | Twin |
|---|---|---|---|
| RAIL-01 | Open a detail page of a plugin that has a list and a detail (a note, a task) and press its icon in the sidebar | The page returns to the list of the plugin; on a list page nothing changes | Playwright `tests/e2e/specs/20-rail-nav.spec.ts` (Notes does not listen to `msk.onNavReselect` yet: the spec checks that the press tells the plugin and the shell keeps the page; the return to the list is covered by `hoverClick.test.tsx` and `contextband.test.ts`) |
| RAIL-02 | Do the same in a plugin that sets a band back button (`msk.band.set({ back })`) and in one that listens to `msk.onNavReselect` | The first uses its back button (and its confirmation for unsaved changes); the second goes back to its list; a plugin that does neither stays where it is | Playwright (NOT VERIFIABLE in the manual run: needs a test page; covered by `contextband.test.ts` and `client.test.ts`) |
| RAIL-03 | Hover an icon that has a menu; then move to another icon with a menu | The menu opens at once; the first one closes when the second opens; only one menu is open | Playwright `tests/e2e/specs/20-rail-nav.spec.ts` |
| RAIL-04 | Press the icon of an open hover menu, with the mouse and with the keyboard | The menu stays open and the plugin opens; with the keyboard Escape closes it and the focus returns to the icon | Playwright `tests/e2e/specs/20-rail-nav.spec.ts` (mouse and keyboard) |
| RAIL-05 | With a brand whose `[colors]` are dark (a distribution), open the shell in light mode and then a plugin | The plugin is light like the shell; switching the shell to dark makes the plugin dark; no frame stays in the other tone | Playwright (NOT VERIFIABLE in the manual run: needs a distribution brand; covered by the check of the theme variables of `PluginFrame`) |

## Sites: language and tone of a zip site

A site shown by the Sites plugin receives the language and the tone (light or dark) of the shell with `{ msk: 1, event: 'context', data: { lang, mode } }` and tells `ready` when it loads.

| Id | Check | Expected | Twin |
|---|---|---|---|
| SITE-01 | Open a zip site that answers `context`; change the tone of the shell | The site changes tone without reloading and stays on the same page | Playwright (NOT VERIFIABLE in the manual run: needs a site that answers `context`) |
| SITE-02 | Change the language of the shell with a site open | The site gets the new language and stays open; when you go back to the list of sites the Sites page is in the new language | Playwright (NOT VERIFIABLE in the manual run: needs a site that answers `context`) |

## Comments on resources

People who see a resource comment on it from the shell ([architecture](architecture.md)); a Tenant Manager can import comments with an external id. Text and number are limited.

| Id | Check | Expected | Twin |
|---|---|---|---|
| COM-01 | As a person who sees a resource open its comments, write one, and write another as a person who sees the resource; then try as a person who does not see it | Both comments appear in order with author and time; the third person gets nothing (404) | Playwright (NOT VERIFIABLE in the manual run: covered by the kernel test `people_who_see_a_resource_comment_on_it_and_no_one_else`) |
| COM-02 | Write an empty comment, one over the length limit, and more comments than the limit allows on one resource | Each is refused with the reason; the others stay | Playwright (NOT VERIFIABLE: covered by `the_text_and_the_number_of_comments_are_limited`) |
| COM-03 | As Tenant Manager import comments twice with the same external ids; then try as a plain member; use an author who is not a member | The second import adds nothing; the member is refused; the foreign author is refused with `bad_import`. Same on SQLite | Playwright (NOT VERIFIABLE: covered by `a_manager_imports_comments_once_and_only_a_manager_can`, on both databases) |

## Embedded pages of another plugin

A plugin that declares `[permissions] embeds` shows a page of another plugin (`[[embeds]]`) in a frame, with a ticket for one resource ([architecture 8.15](architecture.md)).

| Id | Check | Expected | Twin |
|---|---|---|---|
| EMB-01 | From a plugin that declares the other in `embeds`, ask `msk.embeds.url` for a resource the person sees; open the address in the frame | The page shows the resource; it can call only the commands of the embed, with the rights of the person | Playwright: `tests/e2e/specs/22-embedded-pages.spec.ts` (EMB-01; two development plugins on a server of its own: sandboxed frame, ticket, no access to the host, CSP); kernel test `a_plugin_shows_the_page_of_another_for_one_resource_with_the_rights_of_the_person` |
| EMB-02 | Ask for an embed the plugin did not declare, a plugin it does not list, a resource of another kind, and a resource the person cannot see | `permission_denied` for the declarations, `404` for the resource; no ticket is made | Playwright: `22-embedded-pages.spec.ts` (EMB-02: a person who cannot see the chart gets 404 and no ticket; the host page shows the refusals for an undeclared embed and plugin); kernel tests of `embeds` |
| EMB-03 | Use the ticket for another resource or for a command outside the embed; let it expire | Both refused; the page of the host asks again before `expires_at` | Playwright: `22-embedded-pages.spec.ts` (EMB-03: other command and other plugin refused from the frame and outside the browser, a forged ticket is 401); kernel tests of `embeds` and `run_tickets` (expiry by `run_tickets`) |
| EMB-04 | Open «What it asks» of a plugin that declares `embeds` | A row «Shows pages of other plugins» in red as sensitive (Italian: «Mostra pagine di altri plugin») | Playwright (NOT VERIFIABLE: needs a signed package with the permission) |

## Schedules: PATCH, time zone and the page of the shell

A schedule can be changed (PATCH), has the time zone of the tenant, and Tenant Managers see all of them on the Schedules page of the shell.

| Id | Check | Expected | Twin |
|---|---|---|---|
| SCH-01 | Change the time, the arguments and the state of a schedule; change one of another person as a plain member | The changes apply and the next run is recomputed; the member is refused | Playwright (NOT VERIFIABLE in the manual run: covered by the kernel tests `schedules`) |
| SCH-02 | Set a time zone for the tenant and create a daily schedule at 09:00; look at the next run across a change of summer time | It runs at 09:00 local time | Playwright (NOT VERIFIABLE: covered by the kernel tests `schedules` and `schedule_worker`) |
| SCH-03 | As Tenant Manager open the Schedules page of the shell; as a member try the same address | The manager sees every schedule of the tenant and can pause or delete one; the member does not get the page | Playwright `tests/e2e/specs/21-schedules-page.spec.ts` (the list of the tenant is answered by the spec: no official plugin offers a schedule yet) |


## Embedded pages in a public link view

A plugin page opened through a public link may show a page of another plugin; its ticket belongs to the link, not to a person (§8.15). The tenant must allow public commands (Manage > Settings).

| Id | Check | Expected | Twin |
|---|---|---|---|
| PUBEMB-01 | Share a resource of a plugin that embeds another one (public link); open the link without signing in | The embedded page loads in its frame and shows the resource; no sign-in is asked | Playwright `23-public-embed.spec.ts` (PUBEMB-01: anonymous browser, frame `allow-scripts` only even for `same_origin = true`); `public_embed_over_http` in `crates/server/tests/http.rs` (route `POST /p/{token}/embed`, viewer script run in Node) and the kernel tests of `public_embeds` |
| PUBEMB-02 | In the public view ask for an embed of a resource outside the link, of another plugin or of another kind | The frame does not open (not found); nothing of that resource is shown | Playwright `23-public-embed.spec.ts` (PUBEMB-02); `public_embed_over_http` and the kernel tests of `public_embeds` |
| PUBEMB-03 | From the embedded page call a command that is in the embed but not in `[[public_commands]]` of its plugin, and one that is public but not in the embed | Both refused (`command_not_public`, `run_wrong_command`); the page shows its error state | Playwright `23-public-embed.spec.ts` (PUBEMB-03: the four commands and another plugin from the frame, and the ticket outside the browser); kernel tests of `public_embeds` |
| PUBEMB-04 | Revoke the link, or let it expire, while the page is open; use the embedded page again | The next call fails (`run_ticket_invalid`); the public page itself shows «link not valid» on reload | Playwright `23-public-embed.spec.ts` (PUBEMB-04: revoked link; expiry stays in the kernel tests: `a_public_ticket_expires_after_its_lifetime` and `a_public_ticket_stops_with_the_link_the_policy_and_the_resource` in `public_embeds`, revocation in `public_embed_over_http`) |
| PUBEMB-05 | Turn off «public commands» in Manage > Settings while the public page is open; use the embedded page | The calls fail with `public_commands_off`; turning it on again restores them | Playwright `23-public-embed.spec.ts` (PUBEMB-05); `public_embed_over_http` and the kernel tests of `public_embeds` |

## Run tickets that reach other plugins

A background run of one plugin may call a command of another plugin with the same ticket, as the person who started it (§8.14, Targets). Needs two plugins: the first declares the second in `[permissions] run_targets`, the second declares the command in its own `run_commands`.

| Id | Check | Expected | Twin |
|---|---|---|---|
| RUNTK-01 | Install the plugin of a process (with `run_targets`) and its target; as a member who uses both, start a run that calls the target in the middle | The target command runs and answers as that member; the Log shows `run_ticket.mint` with the targets and `run_ticket.call` with the target | Playwright (NOT VERIFIABLE: needs a signed plugin that declares `run_targets`; covered by the kernel tests `run_tickets`) |
| RUNTK-02 | Open the plugin of the process in Manage > Plugins (what it asks) | The row «Background runs may also reach» lists the targets in red, and the brochure shows the chip «Background runs reach other plugins» | Playwright (NOT VERIFIABLE: no official plugin declares `run_targets`; unit test of the manifest and `validate`) |
| RUNTK-03 | Ask for a ticket that names a plugin not in `run_targets`, or a command the target does not declare in `run_commands` | Refused (`target_not_declared`, `command_not_declared`); no ticket is created | Playwright (NOT VERIFIABLE: kernel tests `run_tickets`) |
| RUNTK-04 | Turn the target off for the tenant, or take its use away from the member, then start a run (or let a schedule fire) | The mint is refused (`target_not_available`, `missing_permission`); a schedule run is recorded as failed with the reason and nothing is pushed | Playwright (NOT VERIFIABLE: kernel tests `run_tickets` and `schedule_worker`) |
| RUNTK-05 | While a run is going on, turn the target off, remove the member's use of it, or install a version of the first plugin that drops the target from `run_targets` | The next call to that target fails at once (`target_not_declared` or a refusal); calls to the first plugin keep working | Playwright (NOT VERIFIABLE: kernel tests `run_tickets`) |
| RUNTK-06 | Call a plugin the ticket does not name, a command it does not name, or use the ticket after it expired, was revoked or the run ended | `run_wrong_plugin`, `run_wrong_command`, `run_ticket_invalid`; the uses of the ticket are not spent by a refused call | Playwright (NOT VERIFIABLE: kernel tests `run_tickets`) |
| RUNTK-07 | From a call made with a run ticket, try to mint another ticket (`runs.mint`) or call `plugin.call` | Both refused | Playwright (NOT VERIFIABLE: kernel tests `run_tickets`) |
| RUNTK-08 | Call the first plugin and the target alternately past the uses of the ticket, or past 120 calls in a minute | The limits are shared by the whole ticket: `run_ticket_invalid` when the uses are over, `run_rate_limited` on the rate | Playwright (NOT VERIFIABLE: kernel tests `run_tickets`) |
| RUNTK-09 | Create a schedule whose declaration has `targets`; let it fire | The service receives one ticket and the list `targets`; the ticket calls the plugin and each target, nothing else | Playwright (NOT VERIFIABLE: kernel tests `schedule_worker`) |

## Embedded pages with the origin of the plugin (`same_origin`)

| Id | Check | Expected | Twin |
|---|---|---|---|
| EMBS-01 | Declare `same_origin = true` in an `[[embeds]]` and run `mosaikit-plugin validate` | The info line «permissions the Administrator will review» lists `embeds.same_origin`; without the key it does not | Playwright (NOT VERIFIABLE: unit test of `validate`) |
| EMBS-02 | As Administrator open Manage > Plugins > the offering plugin > What it asks | The row «Offers pages with the origin of its own» is red and names the embeds; for a plugin without `same_origin` it says «nothing» | Playwright (NOT VERIFIABLE: no official plugin declares `same_origin`) |
| EMBS-03 | Ask `msk.embeds.url` for an embed with `same_origin = true` (installation with a wildcard `plugin_url`), then for one without | The answer has `sandbox` `"allow-scripts allow-same-origin"` for the first, `"allow-scripts"` for the second; with one origin for all plugins both say `"allow-scripts"` | Playwright (NOT VERIFIABLE: kernel tests `embeds`, both backends) |
| EMBS-04 | Open the address of the answer in a frame whose `sandbox` is exactly the answer, then in a frame that adds `allow-same-origin` to an embed that did not ask for it | The first frame has the origin of the plugin (the page can frame the third-party app that lists that origin in `frame-ancestors`); the second stays opaque because the page is served with the CSP `sandbox` of the answer | Playwright (NOT VERIFIABLE: server unit test `the_page_of_an_embed_is_sandboxed_as_answered`) |
| EMBS-05 | Open a normal page of the plugin (no `embed=`), and a file other than the entry of the embed, and look at the response CSP | No `sandbox` directive on either | Playwright (NOT VERIFIABLE: server unit test) |
| EMBS-06 | In a public link view ask `msk.embeds.url` for the embed that declares `same_origin = true` | The answer says `"allow-scripts"` (opaque origin) and the page is served that way | Playwright (NOT VERIFIABLE: kernel test `public_embeds`) |


## Dev kit: activation hint of `mosaikit-plugin install` and checks of `mosaikit-product validate`

| Id | Check | Expected | Twin |
|---|---|---|---|
| DK-35 | Install a plugin on a running server that does not turn it on by itself: `mosaikit-plugin install <package> --server <url>` (as the Administrator); then install the same package again after turning it on (Platform > Plugins > Turn on) | The first run prints, after the result, one line «<id> is not on yet: sign in as an Administrator (#/admin), Platform > Plugins > <id> > Turn on»; the second prints no such line | Manual (stub in `tests/manual/checks/dk.ts`; unit test `hint_only_when_not_active`) |
| DK-37 | `mosaikit-product new acme`, then `mosaikit-product build docker --base <version from 1.0.3> --build` and `docker compose up -d` in the release; open the product, choose the tenant `idp-demo`, press "Sign in with SSO" and sign in as `anna.manager`, then as `bruno.user` and `carla.noaccess` (password `change-me`). Then `[docker] keycloak = false` and build again | The sign-in page of Keycloak has the look of the sign-in page of the product (band with the name, the logo and the colours of the brand); `anna.manager` enters as Tenant Manager and `bruno.user` as User of `idp-demo`, `carla.noaccess` is refused; the tenant has no local password sign-in; with `keycloak = false` the release has no `keycloak/` folder and the compose file no Keycloak service; `validate` stops a product with `keycloak = true` and a base range that accepts 1.0.2 | Manual (stub in `tests/manual/checks/dk.ts`; kernel test `the_sample_tenant_of_an_identity_provider`, unit tests in `crates/product-cli`) |
| DK-36 | In a product folder run `mosaikit-product validate` after each change in turn: (a) a misspelled key in `distribution.toml` (a table and a key inside `[product]`); (b) a `[[nav_groups]]` that lists a plugin id not in `[plugins] include`; (c) with `--base <desktop kit>`, an official plugin in `include` that is not in `registry/index.json` of that kit; (d) without `--base` | (a) an error that names the unknown key or table; (b) a warning that names the group and the plugin and says the group will not show it; (c) an error «not in the registry of the base» that says `build` will stop; (d) no registry check is made (a warning says the official plugins were not checked when there is no registry) | Manual (stub in `tests/manual/checks/dk.ts`; unit tests in `crates/product-cli`) |
## Documents: zip archives and folders served as a tree

A zip can be unpacked when it is uploaded; a folder of Files is reached by address with the paths of its files, so a dataset made of many files with relative links (3D Tiles, tile pyramids) works. A plugin page may work in the Files area for the person when its manifest declares `files_read` or `files_write`.

| Id | Check | Expected | Twin |
|---|---|---|---|
| FTREE-01 | Upload a zip: choose «Unpack into a new folder», then «Unpack here», then «Keep as a file» (three uploads) | A folder named after the zip with the same structure; the files inside the open folder; one zip file, untouched. `__MACOSX` and `._*` entries are not created | Playwright `tests/e2e/specs/24-files-tree.spec.ts` (new folder) |
| FTREE-02 | Unpack an archive whose names clash with items already in the folder (answer: stop) | Nothing of the archive stays; the message names the clash | Kernel test `unzip_into_files` |
| FTREE-03 | Unpack archives with `../x`, an absolute path, `C:/x`, a name with a control character, more than the limit of files or of bytes | Refused before anything is created, with the reason | Kernel test `unzip_into_files` |
| FTREE-04 | Share a folder (public link), open `{link}/path/to/file` without signing in; try a missing file, a folder, `..` | The file is served; the others answer 404 | Kernel test `folder_served_as_a_tree` (resolver); Playwright `24-files-tree` (the address of a ticket) |
| FTREE-05 | Ask the address of a folder, read a file with `Range: bytes=2-5`, `bytes=-3`, `bytes=50-` and with `If-None-Match` | 206 with `Content-Range`, the last bytes, 416, 304 | Playwright `tests/e2e/specs/24-files-tree.spec.ts` |
| FTREE-06 | Revoke the sharing of the folder, or move a file to the trash, then ask again | The paths answer 404 / the ticket stops working | Kernel test `folder_served_as_a_tree` |
| FTREE-07 | Install a plugin whose manifest has `files_write`: look at the permissions in Plugins; call the files API with `source` from a plugin that has no `files_read` / `files_write` | The permission is shown as sensitive (also in Italian); the call is refused with `forbidden` | Playwright (NOT VERIFIABLE: needs a signed plugin that declares it; the bridge is covered by `ui/host/src/bridge.test.ts`) |
| FTREE-08 | Unpack a zip that has `tileset.json` at its root (or inside its only folder) while a plugin that declares a profile for it is on | Files shows «“name” looks like a …» with «Open in …»; the bell has the same notice; the button opens the plugin at that folder | Kernel test `folder_profiles`; Vitest of Files (`unpacks a zip into a new folder and offers…`) (NOT VERIFIABLE in the browser: needs a signed plugin that declares `[[folder_profiles]]`) |
| FTREE-09 | Unpack a zip that has no marker, or two folders and no marker at the root | No notice and no notification | Kernel test `folder_profiles` |
| FTREE-10 | Somebody who cannot see the folder asks what the folder looks like | Nothing is suggested | Kernel test `folder_profiles` |
| FTREE-11 | Drag a folder from the desktop into Files (and use «Upload folder» in the menu); do it again with the same folder | A new folder with the same structure and files, empty folders included; the second time it is named «name (1)», nothing is merged | Playwright `tests/e2e/specs/23-files-tree.spec.ts` (the folder chosen with «Upload folder», the same folder twice) and Vitest of Files (`uploads a folder with its structure…`); the drag of a folder cannot be driven by Playwright: the browser gives it only to a real drop |
| FTREE-12 | Select a folder (or stay in it) and choose «Use in another app…» | The apps that recognise it are offered as notices; when none does, a message says so | Vitest of Files (`asks which apps recognise a folder…`) |
| FTREE-13 | Share a folder and create a public link | Under the link a hint says that the path of a file is added to reach it; the hint is not shown for a file or a record | Playwright (NOT VERIFIABLE in the manual run: the hint is a text of the dialog) |
| FTREE-14 | Upload a file of more than 100 MB in Files (and one of more than 500 MB) | It goes up with a progress bar and appears when complete; nothing shows in the folder while it goes up; the bytes are those of the file | Vitest of Files (`sends a big file in pieces…`) and of the client (`files.uploadLarge`); kernel test `upload_in_pieces` (NOT VERIFIABLE in the browser run: needs a file of that size) |
| FTREE-15 | Upload a zip of more than 400 MB and choose «Unpack here» | A message says it is too big to unpack and the zip goes up as a file | Vitest of Files (`…keeps a zip too big to unpack as a file`) |
| FTREE-16 | Interrupt the network in the middle of a big upload and restore it | The piece that failed is sent again from where the server says the upload is; after three failures the upload is thrown away with the error | Vitest of the client (`does not send again a piece whose answer was lost…`) |

## Tasks 2.0

Tasks have a quick-add line, a list grouped by when things are due, a board and a week where a card is dragged to the day it will be done, a Markdown description with a check list, labels, a project and repetition. Twin in `tests/e2e/specs/21-tasks.spec.ts`.

| Id | Check | Expected | Twin |
|---|---|---|---|
| TSK-01 | In **Tasks** type «Call Ana tomorrow !high #work @phone» in the line above the list and press **Add** | A task «Call Ana» appears in the group Next 7 days with a high chip, the project work and the label phone; the line is empty again and a toast confirms | Playwright |
| TSK-02 | Add a task without a date and tick it; add «Water today every week» and tick it | The first moves to Done; the repeating one is not closed: it stays open with the date one week later | Playwright |
| TSK-03 | Open the **Week** view, focus a card and press Alt and the right arrow (or drag it onto another day) | The card moves to the next day column and its date changes; the columns Overdue and Later do not accept cards; a screen reader announces the move | Playwright |
| TSK-04 | **New task**, write a description with a check list («- [ ] one», «- [x] two»), save; open it and tick a box | The card shows the progress 1/3 and the reader a progress bar; ticking a box in the reader saves at once and the card shows 2/3 | Playwright |

## Contacts 2.0

Contacts are cards (with job, organization and tags) or an A–Z list, with a filter by tag, a reading panel with quick actions, vCard and CSV in and out, and a finder of duplicates. Twin in `tests/e2e/specs/21-contacts.spec.ts`.

| Id | Check | Expected | Twin |
|---|---|---|---|
| CON-01 | **New contact** with a name, email, phone, job title, organization, a birthday and two tags; save; click the card | The card has a large avatar, «job · organization», the tags and, when the birthday is within 14 days, a «🎂» note; the panel has **Email** and **Call** buttons with the right links | Playwright |
| CON-02 | Press a tag in the bar; press **All**; switch **Cards** / **List** | Only the people with that tag show; the list view shows the same people, grouped by letter, with organization, email and phone on a wide screen and only the name on a phone | Playwright |
| CON-03 | **Export** › vCard and CSV; **Import** a .vcf and a .csv (one row with an invalid email) | Two files download; the import asks first, adds the valid people and says how many were skipped | Playwright |
| CON-04 | Create two contacts with the same email (different case); press **Duplicates** | A dialog lists them as a group, each with **Open**; with no duplicates it says so | Playwright |

## Notes 2.0

Notes are written in Markdown (a toolbar over the text), drawn as such in the post-it, the list and the reading panel, with a check list that shows its progress; notes can be pinned, archived and exported. Twin in `tests/e2e/specs/21-notes.spec.ts`.

| Id | Check | Expected | Twin |
|---|---|---|---|
| NOT-01 | **New note**, select a word and press **Bold**; type a check list («- [ ] milk», «- [x] bread»); **Save** | The reading panel shows the word in bold and a check list with a progress bar (1 of 2) | Playwright |
| NOT-02 | Tick a box in the reading panel; close the panel | The progress changes at once and the post-it shows the new count (for example 2/3) | Playwright |
| NOT-03 | Hover a post-it and press its pin; press it again | The pinned note moves first and keeps a pin mark, also in the list view; pressing again puts it back | Playwright |
| NOT-04 | In the reading panel press **Export as Markdown**, then **Archive**; open **Notes › Archive** and **Restore** | A .md file downloads with the title and the text; the archived note leaves every list and is in the Archive page until restored | Playwright (the Archive page: manual) |

## Real-time channels

A plugin that declares `[permissions] realtime` opens live channels on its resources (`docs/architecture.md` §8.18). Twins: `crates/kernel/tests/realtime.rs` (both databases), `crates/server/tests/http.rs` (`realtime_channel_over_http`), `ui/host/src/bridge.test.ts`; the path through the page of a plugin is exercised by the Chat checks once that plugin exists.

| Id | Check | Expected | Twin |
|---|---|---|---|
| RT-01 | Install a plugin with `realtime = true`; open **Plugins** and the plugin | A red row «Real-time channels» in «What it asks» and a chip «Live messages and presence» in the brochure; a plugin without the key shows neither | Playwright (NOT VERIFIABLE until a plugin uses it) |
| RT-02 | Two people see the same resource; one sends, the other listens | The message arrives at once with the sender's name; a person who does not see the resource gets «not found», a person who only reads gets «forbidden» when sending | Rust, HTTP |
| RT-03 | Open two tabs as the same person, close one, then the other | The others see them join once and leave when the last tab closes | Rust |
| RT-04 | Send more than 30 messages in a second, a message over 16 KB, open 21 channels | `rt_rate`, `rt_too_large`, `rt_rate` and nothing is delivered for the refused ones | Rust |
| RT-05 | Remove the access of a listener to the resource, or sign them out, and wait 30 seconds | Their stream receives `closed` and ends | Manual |

## Chat

Chat 2.0 (CHT-10 and up) is the replica of the Chat section of Microsoft Teams (plugins-plan §8). CHT-01..09 below are the checks of the channels of Chat 1.x, reached from the **Channels** tab at the top of the list of chats. Channels on the left, a live conversation on the right: a message is saved in the channel (the history) and arrives at once for everyone who has the channel open. Twin in `tests/e2e/specs/21-chat.spec.ts` (two sessions of one person stand for two people; the access rules are in `crates/kernel/tests/realtime.rs`).

| Id | Check | Expected | Twin |
|---|---|---|---|
| CHT-01 | In **Chat** press **＋**, name a channel and a topic, **Create** | The channel is listed and open, with its name and topic in the header; the composer is ready | Manual |
| CHT-02 | Open the channel in a second window (another person who has it shared, or the same person) and write «hello **world**» in the first | The message shows in both at once with «world» in bold; the second window did not reload | Manual |
| CHT-03 | Reply to a message from its buttons; edit your own message | The reply shows the quote of the original on both sides; the edited message shows «edited» on both | Manual |
| CHT-04 | React with 👍 from the menu, press the pill again | The count shows on both sides, and goes away when taken back | Manual |
| CHT-05 | Delete your message and confirm | It disappears on both sides; with the **manage** level a person can delete any message | Manual |
| CHT-06 | Share the channel read only with a colleague and open it as them | They read and see the live messages, the composer is disabled with a hint; with **write** they can talk | Manual |
| CHT-07 | Start typing in one window | The other shows «<name> is typing…» for a few seconds; who is online shows in the header | Manual (needs two people) |
| CHT-08 | Cut the network of one window for a minute and restore it | A banner says the connection was lost, then the messages sent meanwhile appear after reconnecting | Manual |
| CHT-09 | At 390 px wide | The list and the conversation are shown one at a time, with a back button | Manual |
| CHT-10 | Open **Chat** as a person with no chats | The illustrated empty state «No chats yet» with the **New chat** button | Playwright |
| CHT-11 | **New chat**, type a colleague's name in **To**, choose her, **Start chat** | The chat opens with her name in the header; asking for the same person again opens the same chat | Playwright |
| CHT-12 | Write «hello **world** @Name» | A bubble on the right with «world» in bold and the name marked; the other person sees it at once in her list with a badge and the preview | Playwright |
| CHT-13 | The other person opens the chat | The message shows, the badge goes, the sender sees «Seen» under the message; a divider «New messages» marked what was new | Playwright |
| CHT-14 | Reply with a quote, react with 👍, edit, delete | The quote shows on both sides; the pill shows the count and who reacted; «edited»; «This message was deleted» | Playwright |
| CHT-15 | Send a message as Urgent, pin it, open the Pinned and Files tabs | The bubble has the urgent mark; the Pinned tab lists it; Files shows the empty state | Playwright |
| CHT-16 | From the menu of a chat in the list: Pin, Mute, Mark as unread, Hide; the filters Unread, Chats, Meetings and the search box | Pinned chats go to the Pinned section; a muted one has a grey badge; a hidden chat comes back with a new message | Playwright (pin, filter) / manual |
| CHT-17 | Press **Video call** | A call card shows in the chat of both, the call opens in a small window with Jitsi (camera and microphone asked), **Leave the call** ends it and the card says «Call ended · N min» with who took part | Playwright (card and frame) / manual (media) |
| CHT-18 | **New chat** with two people and a group name | A group chat: the list shows the name and a mosaic, the header «3 people»; the other people get it in their list | Playwright |
| CHT-19 | In a group: Add people with «Do not include the history», then remove someone, then leave | The newcomer sees only new messages; system lines say who was added, removed or left; after leaving the chat is gone from the list | Playwright (leave) / manual |
| CHT-20 | At the top of the list press the **Channels** tab | The channels of Chat 1.x open with their data unchanged; the **Chats** tab goes back | Playwright |
| CHT-21 | Attach a file from the device and one from Documents, send | The message shows the file cards; the other person opens them; the Files tab lists them; they are read-only for the chat people | Manual |
| CHT-22 | Type @ in a group | A list of the people (and «everyone») appears; arrows and Enter choose; the person mentioned gets a notification even if she muted the chat | Manual |
| CHT-23 | Cut the network of one window for a minute and restore it | A banner says the connection was lost; messages sent meanwhile appear after reconnecting | Manual |
| CHT-24 | At 390 px wide, in light and dark | The list and the chat are shown one at a time with a back button; no horizontal scroll; the contrast is fine | Manual |
| CHT-25 | Look at the sidebar, then switch Chats / Channels with the mouse and with the arrow keys, reload the page, open an old notification or link to a channel | The sidebar has one entry «Chat» with no sub-items; the tabs (icon and label) switch the view and the arrow keys move the focus with it; the last choice is remembered per person; a link to a channel opens the channels, a link to a chat opens the chats; light and dark both look right | Playwright |

## Meet

A room is an item that opens inside the page with the Jitsi Meet service; the plugin declares `permissions.media` (the shell lets its frame pass the camera, the microphone and the screen on) and `frame_src` for the service. Twin in `tests/e2e/specs/21-meet.spec.ts`.

| Id | Check | Expected | Twin |
|---|---|---|---|
| MET-01 | In **Meet** create a room with a name and a topic | A card with the name, the topic and **Join**; the owner also has Share, Edit and Delete | Playwright |
| MET-02 | Press **Join** | The room opens inside the page with the meeting service (the pre-join screen with your name), the header says you are in the room; the browser asks for the camera and the microphone the first time | Playwright (the call itself: manual) |
| MET-03 | Press **Leave** | Back to the rooms; no meeting frame is left | Playwright |
| MET-04 | Share a room with a colleague and join from both windows | Both see each other in the call; the header shows who has the room open | Manual |
| MET-05 | In **Chat** press **Start a call** | A new tab opens on the room of the channel and the channel gets a message with the link to join | Manual |
| MET-06 | As Administrator open the plugin in **Plugins** | Red rows for «Camera and microphone», «Real-time channels» and «Embeds pages of https://meet.jit.si» | Manual |

## Notes: editing together

Two people who have the same note open for editing see each other type: the text is a Yjs document that travels on the real-time channel `doc` of the note; Save keeps the text as before. Twin in `tests/e2e/specs/21-notes.spec.ts` (two sessions of one person stand for two people; the document logic is in `notes/ui/src/collab.test.ts`).

| Id | Check | Expected | Twin |
|---|---|---|---|
| NCO-01 | Two people open the same note and press **Edit**; one types at the end | The other sees the letters appear in the text field within a second, without losing their own cursor | Playwright |
| NCO-02 | Both type at the same time, one at the start and one at the end | Nothing is lost and both fields end with the same text | Playwright |
| NCO-03 | One person presses **Save** | The note shows the shared text; the other can save too and the text stays the same | Playwright |
| NCO-04 | With a colleague in the note, a bar above the text says «Editing together with <name>» | The bar shows their avatar and name, and goes away when they leave | Manual (needs two people) |
| NCO-05 | Open a note of more than 8000 characters for editing with a colleague | A notice says it is too long to edit together; nothing is sent | Manual |
| NCO-06 | Cut the network of one editor, type, restore it | The two texts are merged after reconnecting, with the edits of both | Manual |

## Announcements

A notice board: notices with a level and a period, urgent and pinned first, and a confirmation of reading. Plugin `com.mosaikit.announcements`; the confirmations are rows a reader writes (`[[tables]]` of the manifest).

| Id | Check | Expected | Twin |
|---|---|---|---|
| ANN-01 | Open **Announcements** with no notices | The illustrated empty state with the primary action «New notice» | e2e `30-announcements.spec.ts` + manual |
| ANN-02 | Publish an urgent notice with Markdown text, an information one and a pinned one | Each shows its level in words; the pinned one is first, then the urgent one, then the information one; the text is drawn as Markdown, never as HTML | e2e `30-announcements.spec.ts` |
| ANN-03 | Publish a notice that ended in the past; use the filters Current, Upcoming, Past and All | Only the current ones are in Current; the ended one is in Past; Upcoming is empty with a message; All shows every notice | e2e `30-announcements.spec.ts` |
| ANN-04 | On a notice that asks for confirmation press **I have read it**; open «Confirmed by 1» | The notice says «You confirmed», counts one confirmation and the list shows who confirmed and when; a second press is not possible | e2e `30-announcements.spec.ts` |
| ANN-05 | Save a notice whose period ends before it starts | A clear message and nothing is saved | e2e `30-announcements.spec.ts` |
| ANN-06 | Share a notice with a colleague who can only read it | They see it and can confirm it; they cannot edit or delete it; their confirmation shows to everyone who sees the notice | Manual |
| ANN-07 | On a notice that asks for confirmation press «Confirmed by …», then «Export CSV» | The list shows how many confirmed and who; the file has a row per person with the moment, the earliest first, and opens correctly in a spreadsheet | manual |

## Bookmarks

A shared collection of web links with a note and tags. Plugin `com.mosaikit.bookmarks`; the address rules (http and https only, https assumed, host name as the title, tags clean) are a hook of the plugin.

| Id | Check | Expected | Twin |
|---|---|---|---|
| BKM-01 | Open **Bookmarks** with no bookmarks | The illustrated empty state with the primary action «New bookmark» | e2e `31-bookmarks.spec.ts` + manual |
| BKM-02 | Save a bookmark with an address, a title, a note and tags typed in mixed case | A card with a letter avatar, the title, the host name of the address, the note and the tags in lower case; **Open** opens the address in a new tab and nothing is fetched from the site | e2e `31-bookmarks.spec.ts` |
| BKM-03 | Type in the search box a word of a title, of an address, of a note and of a tag; then a word that matches nothing | Only the matching cards stay; with no match a message with «Clear filters» that brings every card back | e2e `31-bookmarks.spec.ts` |
| BKM-04 | Save the address `example.org/status` with no title | It is saved as `https://example.org/status` and the title is the host name `example.org` | e2e `31-bookmarks.spec.ts` |
| BKM-05 | Click a tag in the filter row (with its count), then click it again | The first click shows only the bookmarks with that tag, the second shows all; several tags narrow the list | e2e `31-bookmarks.spec.ts` |
| BKM-06 | Press the star of a card, then the **Favourites** filter | The star is filled and the card is a favourite; the filter keeps only the favourites | e2e `31-bookmarks.spec.ts` |
| BKM-07 | Save the address `javascript:alert(1)` (and try `data:` and `file:` ones) | A clear message «only http and https addresses are allowed» and nothing is saved | e2e `31-bookmarks.spec.ts` |
| BKM-08 | Edit a bookmark (change its title); delete another | The card shows the new title; Delete asks for confirmation and the card disappears | e2e `31-bookmarks.spec.ts` |
| BKM-09 | Press **Copy link** on a card and paste elsewhere | A toast says «Link copied» and the pasted text is the address | Manual |
| BKM-10 | Share a bookmark with a colleague who can only read it | They see it and can open and copy the link; they cannot edit, star, share or delete it | Manual |
| BKM-11 | Open the KPI page of the tenant | «Status of the bookmarks» shows the total and the favourites (Italian: «Stato dei segnalibri», totale, preferiti) | Manual |
| BKM-12 | Switch the language to Italian and to Spanish | The page, the form and the messages are translated (Segnalibri, Marcadores) | Manual |
| BKM-13 | **New bookmark** with the address of a site that has a title and a picture (og:image), no title typed, and **Opens** set to «In the page» | The card carries the title of the site and its picture as a thumbnail, and a chip «In page»; a site that cannot be looked at (or a private address) leaves the host name as the title and a coloured placeholder with the initial | e2e `31-bookmarks.spec.ts` |
| BKM-14 | Press **Open** on a bookmark that opens in the page, then the back button of the band («Back to the bookmarks») | The site is shown in the content area with its title and host above it and «New tab» next to them; the back button brings the list back | e2e `31-bookmarks.spec.ts` |
| BKM-15 | Open in the page a bookmark whose site forbids framing (`X-Frame-Options: DENY`), also one that allowed it when it was saved | The site opens in a new tab and the page says it does not allow being shown inside Mosaikit, with a button to open it; the check is made at every open | e2e `31-bookmarks.spec.ts` |
| BKM-16 | Use the switch «Open links» in the header (New tab / In the page), with a bookmark that follows the list («As the list») and one with its own choice; reload the page | A bookmark with no choice follows the switch (its chip and its button change), one with its own choice does not; the switch is remembered in this browser; the first time everything opens in a new tab, as before | e2e `31-bookmarks.spec.ts` (switch), manual (after a reload) |
| BKM-17 | In Sites, with a site made by address in an earlier version, press **Download for Bookmarks**; in Bookmarks press **Import** and choose `sites-for-bookmarks.csv` | One bookmark per site with the same name, address, description (as the note) and thumbnail, opening in the page (in a new tab when the site had forbidden framing); sharing is not copied | Manual (covered by the vitest suites of both plugins: `io.test.ts`, `tobookmarks.test.ts`) |
| BKM-18 | **Export** as CSV and import the file in a clean tenant | The way of opening and the thumbnail of every bookmark come back with it | Manual (covered by the vitest suite of bookmarks: round trip) |
| BKM-19 | Switch the language to Italian, Spanish and one of the other languages (French, Arabic…) and look at the new texts: the switch «Open links», «Opens» in the form, the chips, the message of a site that forbids framing | Every text is translated; no English phrase is left | Manual |

## Sites by address that move to Bookmarks

Sites no longer makes a site from a web address (Bookmarks does it, BKM-13 to BKM-16). Plugin `com.mosaikit.static-site`; the sites by address an earlier version made are kept in the tenant until they are deleted.

| Id | Check | Expected | Twin |
|---|---|---|---|
| STS-01 | Open **Sites** in a tenant that has sites made by address | A banner says «N sites by address can move to Bookmarks» with a button **Download for Bookmarks**; the zip sites are listed as before, and the sites by address carry a «web» badge | Manual |
| STS-02 | Press **Download for Bookmarks** | A file `sites-for-bookmarks.csv` is downloaded with one row per site by address (title, url, note, tags, favorite, open, thumbnail) and a message tells how to import it; nothing is deleted | Manual (covered by the vitest suite of static-site: `tobookmarks.test.ts`) |
| STS-03 | **Open** a site by address | It opens in a new tab (never in a frame); **Edit** changes its name, description and thumbnail and shows the address as read-only text; its public link and shares are untouched | Manual |
| STS-04 | Delete the last site by address | The banner goes away; with no site by address it is never shown | Manual |

## Snippets

A shared collection of reusable texts and pieces of code with tags, copied in one click. Plugin `com.mosaikit.snippets`; the rules of a snippet (title, content, kind, tags) are a hook of the plugin.

| Id | Check | Expected | Twin |
|---|---|---|---|
| SNP-01 | Open **Snippets** with no snippets | The illustrated empty state with the primary action «New snippet» | e2e `32-snippets.spec.ts` + manual |
| SNP-02 | Create a snippet of kind Shell with the tags «Ops» and «Deploy», then one with the default kind | The list shows each with its title, its kind as a small chip and the first line of the content; the tags are kept in lower case; the kind of the second is Text | e2e `32-snippets.spec.ts` |
| SNP-03 | Type in the search box a word of a title, of a content and of a tag; then a word that is nowhere | Only the matching snippets stay in the list; with no match a short message and «Clear filters» appear, and the button brings every snippet back | e2e `32-snippets.spec.ts` |
| SNP-04 | Choose a kind in the kind filter, then «All kinds» | Only the snippets of that kind are listed (a kind with none says so); all are back with «All kinds» | e2e `32-snippets.spec.ts` |
| SNP-05 | Press a tag chip, then press it again | The chips show how many snippets carry each tag; the pressed chip filters the list and is marked as pressed; the second press removes the filter | e2e `32-snippets.spec.ts` |
| SNP-06 | Select a snippet whose content has several lines, indentation and text such as `<b>you</b>`; use the arrow keys in the list | The content is shown in a monospaced block with its line breaks and spaces, and the tags are written as text, never drawn as HTML; Up and Down move the selection and show the snippet; only the line breaks at the very end of a content are dropped | e2e `32-snippets.spec.ts` |
| SNP-07 | Press **Copy** on a snippet and paste somewhere else | The toast «Copied» appears and the clipboard holds exactly the content, with its line breaks | e2e `32-snippets.spec.ts` + manual |
| SNP-08 | Edit a snippet (title, kind, content, tags); delete one and cancel the confirmation, then delete it for real | The changes show in the list and in the detail; Cancel keeps the snippet; the confirmation deletes it, and with the last one the empty state comes back | e2e `32-snippets.spec.ts` |
| SNP-09 | Save a snippet with an empty content, with more than 12 tags, or with a tag longer than 30 characters | A clear message and nothing is saved | Manual (rules covered by the unit tests of the plugin) |
| SNP-10 | Share a snippet with a colleague who can only read it | They see it and can copy it; they have no Edit, Share or Delete; with write access they can also edit it | Manual |
| SNP-11 | Open **Snippets** on a narrow screen (phone width) | One pane at a time: the list; selecting a snippet shows it with «Back to the list» above it | Manual |
| SNP-12 | Open the KPI «Snippets by kind» of the tenant | One row per kind with the number of snippets of that kind | Manual |

## Polls

| Id | Check | Expected | Twin |
|---|---|---|---|
| POL-01 | Open **Polls** with no polls | The illustrated empty state with the primary action «New poll» | e2e `33-polls.spec.ts` + manual |
| POL-02 | Create a poll with a question and three options | It appears in the list as Open with its question; opening it shows the three options as radio buttons | e2e `33-polls.spec.ts` |
| POL-03 | Choose an option and press **Vote** | The results show bars with percentage and number of votes (100% for the choice), the name of the voter under it, and the button changes to «Change my vote» | e2e `33-polls.spec.ts` |
| POL-04 | Open the same poll in two browser windows and change the vote in one | The bars of the other window move at once, without reloading | e2e `33-polls.spec.ts` |
| POL-05 | Create a poll with «Allow more than one choice» and tick two options | The options are checkboxes; every ticked option counts | e2e `33-polls.spec.ts` |
| POL-06 | Close a poll with **Close the poll**, look in Closed, then **Reopen** it | While closed, voting is disabled with a message and the poll is in Closed; after reopening one can vote again | e2e `33-polls.spec.ts` |
| POL-07 | Save a poll with an empty option or two equal options | A clear message and nothing is saved; a poll always keeps from 2 to 12 options | e2e `33-polls.spec.ts` |
| POL-08 | Share a poll with a colleague who can only read it; they vote | They see the poll and can vote and change their vote; they cannot edit, close or delete it; with «After the person votes» they see the bars only after voting; with «Only when the poll is closed» only after it closes | Manual |
| POL-09 | Create a poll with «Hide who voted» and one with a past closing date | The first never shows names; the second is Closed and cannot be voted on | Manual |
| POL-10 | Open a poll you manage and press «Public link» (next to «Share…»); read the hint under the buttons | The sharing dialog opens, where you can create the public link; the hint says that outsiders vote once for each browser and never see names; the button and the hint are not offered to someone without manage level | e2e `38-polls-public.spec.ts` |
| POL-11 | As the Tenant Manager turn on the policy «Public commands», create the link of a poll that shows results «Always», open it in a private window with no session, choose an option and press «Vote» | The page shows the question, the options (round buttons, or boxes for a poll with more than one choice) and «Vote»; after the vote «Your vote is saved» and the results as bars with percent and number of votes | e2e `38-polls-public.spec.ts` |
| POL-12 | In the same browser reload the page, or try to vote again | «You have already voted from this browser. A vote cannot be changed.»; the choice is shown ticked and disabled and there is no «Vote» button; a second browser (another private window) can vote | e2e `38-polls-public.spec.ts` |
| POL-13 | Vote from a second browser for another option, then look at the results on the public page | Both bars move; the total says «2 people voted»; no name, no list of voters and no word «visitor» is shown, whatever «Hide who voted» says | e2e `38-polls-public.spec.ts` |
| POL-14 | Back in the signed-in session open the poll (also one with a named voter) | The owner sees every voter counted, and for the public ones one line «Visitors: N» instead of names; named voters are still listed unless the votes are hidden; the list of polls counts the visitors among the voters | e2e `38-polls-public.spec.ts` (visitors) + manual (named voters) |
| POL-15 | Close the poll (or set a past closing date) and reload the public page | The page says «Closed» and «This poll is closed: voting is disabled.»; the options are disabled and there is no «Vote» button; with a vote sent before closing, the page says the poll closed before the vote | e2e `38-polls-public.spec.ts` |
| POL-16 | Turn «Public commands» off for the tenant and reload the public page; turn it on and vote ten times a minute from the same link with different browsers | With the policy off: «This poll cannot take votes from a public link right now.»; over the limit of votes a minute: «Too many attempts. Wait a minute and try again.»; nothing is lost when the policy is turned on again | e2e `38-polls-public.spec.ts` (off) + manual (limit) |
| POL-17 | Create polls with results «After the person votes» and «Only when the poll is closed»; open each link in a new browser, vote, and look at the page; switch the browser language to Italian and Spanish; look at the page at 390 px wide and in dark mode | «After the vote»: no bars before the vote, bars after it; «When closed»: only the message «The results appear when the poll is closed.» until the owner closes it; texts follow the browser language; the page works with the keyboard, is readable at 390 px and in light and dark | manual |
| POL-18 | Open a poll with votes. Switch «Bars» / «Chart», press «Export CSV», then «QR code», paste the address of the public link made with «Share…» | The donut and the bars show the same shares; the CSV has one row per option (votes, share, and the names unless the voters are hidden); the QR code is drawn at once, can be downloaded as PNG and copied as an address; a text that is not a web address is refused; the keys 1-9 pick an option and `v` votes | manual |

## Approvals

| Id | Check | Expected | Twin |
|---|---|---|---|
| APR-01 | Open **Approvals** with no requests | The illustrated empty state with the primary action «New request» | e2e `35-approvals.spec.ts` + manual |
| APR-02 | Send a request with a title, details, an amount and a person found with the approver search (type part of the name, pick the person) | The request is listed with the state chip «Pending» written in words, the amount, who asked and when, and the approvers as avatars with a mark («…» while they have not decided); the dialog «Request sent» offers «Share…» and «Later» | e2e `35-approvals.spec.ts` |
| APR-03 | As an approver whose turn it is, open the tab «To decide» | The request is listed with «Your turn», and the header shows the badge «1 to decide»; when nothing is left the empty state says «Nothing to decide» and the badge disappears | e2e `35-approvals.spec.ts` |
| APR-04 | Open the request and press «Reject» with no comment | A message asks why you reject; nothing is saved and the request stays Pending | e2e `35-approvals.spec.ts` |
| APR-05 | Approve with a comment | The state becomes «Approved», «Approve» and «Reject» disappear, the history shows who decided, when and the comment (also on the card in «All»); a second decision is not possible | e2e `35-approvals.spec.ts` |
| APR-06 | As the owner, press «Cancel the request» and confirm | The state becomes «Cancelled» and the request leaves «To decide»; «Keep it» leaves it unchanged; a request already approved or rejected cannot be cancelled | e2e `35-approvals.spec.ts` |
| APR-07 | Create a request with the mode «Everybody must approve» and two approvers; each decides in turn; then try the mode «One approval is enough» and «One after the other» | With everybody: it stays Pending until both approve and one rejection closes it as Rejected; with one is enough: the first approval closes it as Approved; in sequence only the next approver sees the buttons, the others see it as «not yet their turn» | Manual (rules covered by the unit tests of the plugin) |
| APR-08 | Send a request with no title, with no approver, with more than 10 approvers or with the same person twice | A clear message and nothing is saved (the approvers and the mode of an existing request cannot be changed either) | Manual (rules covered by the unit tests of the plugin) |
| APR-09 | Share a request with an approver (read access) and let them decide; keep another session open on the same request | The approver sees the request in «To decide» and can approve or reject; the other session refreshes by itself when the decision is made; a person who is not in the list of approvers has no buttons | Manual |
| APR-10 | Edit a request (title, details, amount) and delete one | The changes show in the list and the detail; the approvers stay as they were; Delete asks for a confirmation | Manual |
| APR-11 | Open **Approvals** on a narrow screen (phone width) | The header wraps, the cards use the full width and the detail dialog fits the screen | Manual |
| APR-12 | Open the KPI «Status of the requests» of the tenant | One row with the number of requests, of cancelled requests and of requests with at least one decision | Manual |
| APR-13 | On an open request press «Change approvers», add a person, remove another who has not decided, save; then try to remove one who already decided and, in the mode «One after the other», move someone above a person who decided | The detail shows the new approvers and a line «Changes of the approvers» with who changed them, when, and who was added and removed; an approver who already decided has no × and cannot move; with no approver left a message asks for one; on an approved, rejected or cancelled request the button is not there | e2e `35-approvals.spec.ts` (dialog and refusal) + manual (the rules are covered by the unit tests of the plugin) |
| APR-14 | Open **Approvals** on a wide screen, then at 390 px; press `j` and `k`, then `a` or `r` on a request whose turn it is | The list is on the left and the open request on the right, with the state chip, the progress («1 of 2 decided») and the approvers as avatars; `j`/`k` walk the list and the pane follows; `a` approves, `r` rejects and first asks for the reason; on the narrow screen the list is shown and a request replaces it, with a back button | e2e `35-approvals.spec.ts` + manual |

## Surveys

| Id | Check | Expected | Twin |
|---|---|---|---|
| SUR-01 | Open **Surveys** with no surveys | The illustrated empty state with the primary action «New survey» | e2e `34-surveys.spec.ts` + manual |
| SUR-02 | Create a survey with a question that has no text (and, separately, a quiz question that gives points but has no correct answer) | A clear message such as «Question 1 needs a text»; the dialog stays open and nothing is saved | e2e `34-surveys.spec.ts` |
| SUR-03 | Build a quiz with a title, a pass mark, a «One answer» question, a «Several answers» question (add a third option) and a «Free text» question; mark the correct options and the points; move a question down and up with the buttons, using only the keyboard | The survey card shows «Open», the number of questions and «0 responses»; the order of the questions is kept; every control has a name read by a screen reader | e2e `34-surveys.spec.ts` + manual |
| SUR-04 | Answer the quiz (a wrong choice, the exact set in the multi question, a text) and press **Submit**; try first to submit leaving a required question empty | The progress bar follows the answers; an empty required question is refused with its number; after the submit the score («3 of 5 points (60%)») and «Passed» or «Not passed» are shown, with right or wrong per question and the correct answer of the wrong ones; a survey that is not a quiz shows only a thank-you | e2e `34-surveys.spec.ts` |
| SUR-05 | Answer the same survey a second time (for example from a second tab) | The second submit is refused with the message «you have already answered this survey»; the first answers are kept and the card shows «Answered» with no «Answer» button | e2e `34-surveys.spec.ts` |
| SUR-06 | As the author open **Results** | A bar per option with the count and the percentage, the correct options marked in a quiz, the average and a bar per value for a scale, the list of text answers and the table of respondents with their score | e2e `34-surveys.spec.ts` |
| SUR-07 | Press **Export CSV** in the results | A file `<title>.csv` is downloaded with a header (respondent, date, score columns for a quiz, one column per question) and one row per respondent; options are written by their words, and a cell that starts with `=`, `+`, `-` or `@` is prefixed with `'` | e2e `34-surveys.spec.ts` (+ unit tests of the CSV) |
| SUR-08 | Share a survey with a colleague who can only read it, and let them answer it | They see the survey, the «Answer» button and, after answering, «My result» with their own score only; they have no Results of the others, Edit, Share or Delete; the author sees the response in the table | Manual |
| SUR-09 | Close a survey (Edit, «Closed») or set «Closes on» to a past day; try to answer it | It moves to the Closed filter with the «Closed» chip, it has no «Answer» button and a submit from an open page is refused with «this survey is closed» | Manual |
| SUR-10 | Open the KPI «Status of the surveys» of the tenant | One row with the number of surveys, the open ones and the responses | Manual |
| SUR-11 | Edit a quiz and open it again; as a colleague who can only read it, open the survey and look at the data the plugin receives (browser tools, or the API of the plugin) before submitting | The author finds the correct options ticked in the builder; the reader's data has the questions, options and points but never the correct answers, which appear only in the result of their own submit | e2e `34-surveys.spec.ts` (builder round trip, `data-has-key="false"` while answering) + manual (API) |
| SUR-12 | Save a quiz without marking any correct option | The builder warns that every answer will score 0 (a note while editing and a message after saving); answering such a quiz gives 0 of 0 points | Manual (covered by the unit tests of the plugin) |
| SUR-13 | In the builder tick «Anonymous», add a question with options and a second question, and under the second choose «Only if question 1 is answered» with one of the answers; try to save with no answer ticked; answer the survey twice in a row changing the first answer | The condition with no answer is refused with a message that names the question; once saved, the second question is hidden until the first has one of the ticked answers, appears at once when it has, and what was typed in it is forgotten when it hides again; a hidden required question never blocks the submit and a stray answer to it is not stored; in a quiz only the questions that were shown count for the score; the condition can use a choice, a multiple choice or a scale question that comes earlier | e2e `34-surveys.spec.ts` + manual (chains of conditions and quizzes are covered by the unit tests of the plugin) |
| SUR-14 | Open the results and the CSV of an anonymous survey; then edit it | The results say that the survey is anonymous; the table lists «Response 1», «Response 2»… with no name and no date (in an order that does not follow the arrival), the CSV has no respondent or date columns, and the quiz scores stay; no command returns a name or a time for the answers; in the builder «Anonymous» is ticked and cannot be turned off; the person who answered is still refused a second answer | e2e `34-surveys.spec.ts` + manual |

## Dashboard

| Id | Check | Expected | Twin |
|---|---|---|---|
| DSH-01 | Open **Dashboard** for the first time, with Tasks (and other apps with widgets) on | A board «My dashboard» exists with every widget the apps offer; the card «Open tasks» shows a big number, and the number counts the tasks the person has open (never the tenant's tasks) | e2e `36-dashboard.spec.ts` + manual |
| DSH-02 | Press «Edit», move a widget down with ↓, untick the last widget, press «Save»; reload the page | The cards follow the new order and the unticked widget is gone; after the reload the same order is shown | e2e `36-dashboard.spec.ts` |
| DSH-03 | Press «＋ New board», give it a name, tick one widget, choose 2 columns and save; switch between the two boards with the board selector | The new board shows only that widget in two columns; each board keeps its own arrangement when switching | e2e `36-dashboard.spec.ts` |
| DSH-04 | Untick every widget of a board and save; with no app offering a widget the page also has an empty state | An illustrated empty state with the action «Choose widgets» (for a board without widgets) or an explanation that apps add widgets by themselves (no widget offered) | e2e `36-dashboard.spec.ts` + manual |
| DSH-05 | Delete the second board; share a board with a colleague and open it as the colleague | The board disappears from the selector and the first one stays; the colleague sees the shared board but the widgets show the colleague's own data | e2e `36-dashboard.spec.ts` (delete) + manual (share) |
| DSH-06 | Look at a number widget with a tone (for example overdue tasks) and at a list widget with more than six items; switch the language to Italian and Spanish | The tone is written in words with a symbol, not only a colour; a list shows six rows and «＋N more»; the texts of each widget follow the language, English when a language is missing | manual |
| DSH-07 | Make one app fail (turn its plugin off for the tenant or break its widget); press «Refresh»; leave the page open for a minute in a visible tab and in a hidden tab | The other widgets still show; the failing one says it is not available; the page refreshes by itself every minute only while it is visible | manual |
| DSH-13 | With Bookmarks, Snippets, Chat and Projects installed, add their widgets to a board: «Favourite links», «Recent snippets», «Busy channels», «Active projects» | Each is a list of at most six items with «+n more»: favourite links with their site, the newest snippets with their kind, channels with messages in the last day with how many (a quiet channel is left out), active projects with their next milestone (red when past); only what the person can see is listed; the labels follow en, it and es | Manual (the queries are covered by the unit tests of each plugin) |
| DSH-14 | With Tasks and Forms on, open **Dashboard** and edit the board to show «Tasks done, last 14 days», «Open by priority», «Done this week» and «Answers per form» | The line, the donut and the bars are drawn in the colours of the theme (light and dark) and follow the language of the dates; «Done this week» shows a sparkline and the change against the week before; «Show data» under a chart lists the same numbers as a table; with reduced motion nothing animates; the cards fill the width without holes | manual |

## Forms

| Id | Check | Expected | Twin |
|---|---|---|---|
| FRM-01 | Open **Forms** the first time, with no forms | An illustrated empty state (a sheet with lines) with the title, a short text and the primary action «＋ New form»; the filter Open / Closed / All is above | e2e `37-forms.spec.ts` |
| FRM-02 | Press «＋ New form», give it a title, press «＋ Add field» and press «Create» without writing the label of the field | A message «Field 1 needs a label» and the focus on that label; nothing is saved; the same for a choice with fewer than 2 options, an empty or repeated option and a most-answers value outside 1 to 5000 | e2e `37-forms.spec.ts` |
| FRM-03 | Build a form with a short text (required), a choice with two options and a required email; tick «Open», write a thank-you message and press «Create». Move a field with ↑ ↓, remove one, change a choice into a date | The card shows the title, the chip «Open», «3 fields», the author and the introduction; ↑ ↓ keep the focus on the same button; the options appear only for a choice or several choices; a form takes at most 30 fields and a field at most 12 options | e2e `37-forms.spec.ts` |
| FRM-04 | Press «Fill in» on the card; press «Send» with the required fields empty, then with a wrong email, then correctly | The form lists what is missing in a summary («Name is required», «Email: enter an email address…») and under each field, and moves the focus to the first one; after a correct answer the thank-you message you wrote; the card now says «Answered» and the form cannot be answered twice by the same person | e2e `37-forms.spec.ts` |
| FRM-05 | Open the tab «Answers» of the form | «Answers: N», the counts per option as bars with percent, and a table with one row per answer, the newest first, with the name of who answered; a person with only read level does not see the tab | e2e `37-forms.spec.ts` |
| FRM-06 | As the Tenant Manager turn on the policy «Public commands»; on the card of a form you manage press «Public link» | The sharing dialog opens, where you create the public link; the button is not offered to someone without manage level | e2e `37-forms.spec.ts` (link) + manual (button) |
| FRM-07 | Open the public link in a private window with no session; press «Send» with the required fields empty, then with a wrong email | The page shows the title, the introduction and the fields with their labels and help texts; the errors are listed in a summary announced by a screen reader and shown under each field; nothing is sent; the page shows neither the answers of others nor how many there are | e2e `37-forms.spec.ts` |
| FRM-08 | Fill in the public page correctly and press «Send» | The thank-you message of the form; in the signed-in session the answers table has the new row with the name «visitor» and the count of the card goes up | e2e `37-forms.spec.ts` |
| FRM-09 | In the same private window reload the page and send another answer | «You have already answered this form.»; another browser (a different private window) can still answer | e2e `37-forms.spec.ts` |
| FRM-10 | On «Answers» press «Export CSV» and open the file in a spreadsheet; send an answer whose text starts with `=` | A file with a header (name, date, one column per field) and one row per answer, opens with the accents right; the text starting with `=` is shown as text and never runs as a formula | e2e `37-forms.spec.ts` (rows) + manual (spreadsheet) |
| FRM-11 | As the owner press «Delete» on one answer and confirm; then try the same as a person with only write level | The answer disappears and the count goes down; a person who is not a manager of the form has no «Delete» button | e2e `37-forms.spec.ts` (manager) + manual (writer) |
| FRM-12 | Edit the form and untick «Open» (or set a past closing date); reload the public page and the «Fill in» tab | The card says «Closed»; the public page says «This form is closed: it is not taking answers.» with no «Send» button; a form that reached its most answers says it has received all it can take | e2e `37-forms.spec.ts` |
| FRM-13 | Turn «Public commands» off for the tenant and reload the public page; send ten answers in a minute with different browsers | With the policy off: «This form is not available: the organisation has not allowed public forms.»; over the limit: «Too many requests. Wait a minute and try again.»; nothing is lost when the policy is turned on again | e2e `37-forms.spec.ts` (off) + manual (limit) |
| FRM-14 | As the Administrator open **Plugins**, choose Forms and read «What it asks» | The list says the plugin has public commands and marks `public_submit` with «adds data» (in red), `public_form` without it; the reading command is described as reading the form and never the answers | manual |
| FRM-15 | Open the public page in Italian and Spanish browsers, at 390 px wide, in light and dark mode and with the keyboard only | The texts follow the browser language (English when it is neither); the page is readable and has no horizontal scroll at 390 px; every field is reachable with Tab in order and has a visible focus; the hidden spam field is never reached by Tab | manual + e2e `37-forms.spec.ts` (axe in light, dark and with errors) |
| FRM-16 | In the builder tick «Anonymous», add a field with options and a second field, and under the second choose «Only if field 1 is answered» with one of the answers; try to save with no answer ticked; fill the form in changing the first answer; do it again on the PUBLIC page | The condition with no answer is refused with a message that names the field; once saved, the second field is hidden until the first has one of the ticked answers, appears at once when it has, and what was typed in it is forgotten when it hides again (the same on the public page); a hidden required field never blocks the send and a stray value for it is not stored; the condition can use a choice or a multiple choice field that comes earlier | e2e `37-forms.spec.ts` + manual (public page, chains of conditions covered by the unit tests of the plugin) |
| FRM-17 | Open the answers and the CSV of an anonymous form; try to delete an answer; then edit the form | The answers say that the form is anonymous; the table lists «Response 1», «Response 2»… with no name and no date (in an order that does not follow the arrival), the CSV has no name or date columns, there is no «Delete» (and the command refuses); a public visitor and a signed-in person are both kept out of the table; in the builder «Anonymous» is ticked and cannot be turned off; the person who answered is still refused a second answer | e2e `37-forms.spec.ts` + manual |

## Projects

| Id | Check | Expected | Twin |
|---|---|---|---|
| PRJ-01 | Open **Projects** with no project yet | An illustrated empty state with the title «No projects yet», a line of text and the primary action «＋ New project» | e2e `39-projects.spec.ts` |
| PRJ-02 | Press «＋ New project», write a name and press «Create» | The project opens on its board with the three columns «To do», «Doing» and «Done», its status «Active» in words and «No tasks yet» in the progress header; an empty name is refused with «Write a name» | e2e `39-projects.spec.ts` |
| PRJ-03 | On the board write a title in «Add a task to To do» and press Enter, three times | Each task appears in the first column; the header says «0 of 3 tasks done»; the same tasks are in the **Tasks** plugin with the name of the project (check «▣ name»), and a person who may only read the project sees no field to add | e2e `39-projects.spec.ts` |
| PRJ-04 | On a card press «Move to…» and choose another column; then drag a card with the mouse and, with the keyboard, focus a card and press Alt+Arrow Right | The card goes to the chosen column and a message says so; dragging and the keyboard do the same; moving a card to the last column does **not** complete the task (the progress does not change); a reader has no «Move to…» and cannot drag | e2e `39-projects.spec.ts` («Move to…») + manual (drag, keyboard) |
| PRJ-05 | Mark a task of the project as done in **Tasks**, then reopen the project | The progress bar and the header («1 of 3 tasks done · 33% complete») follow the done tasks; the card shows «✓ Done» and sits in the last column when it was never placed | e2e `39-projects.spec.ts` |
| PRJ-06 | On «Milestones» add a milestone with a past date and another one in the future; tick the first | An empty state first; the past one carries the word «Overdue» until it is ticked as done; edit and remove (with confirmation) work; a reader sees the list without the buttons | e2e `39-projects.spec.ts` |
| PRJ-07 | On «Sprints» add a sprint that contains today and give a task to it with the select on its row | The sprint is marked «Current», shows its dates and «1 of 1 done», its own progress bar, and lists the task; tasks with no sprint are listed under «Unassigned»; a sprint that ends before it starts is refused | e2e `39-projects.spec.ts` |
| PRJ-08 | Create a task in **Tasks** with no project; in the project press «Add existing tasks…», search for it, tick it and press «Add to project» | The dialog lists only open tasks that belong to no project; the task appears in the first column and in Tasks carries the name of the project; «Pick at least one task» when nothing is ticked | e2e `39-projects.spec.ts` |
| PRJ-09 | Open the list of projects; use the filter by status | Each card shows the name, the status in words, the progress bar with «x of y tasks done», the next milestone with its date and the dates of the project; a status with no project shows «No project with this status.» | e2e `39-projects.spec.ts` |
| PRJ-10 | On «Details» enter one column only, then three names (one per line), change the status and save; rename the project | One column: «a board has from 2 to 8 columns»; the new columns show on the board and the cards of removed ones go back to the first column; the status chip changes; after a rename the tasks you can change follow the new name | e2e `39-projects.spec.ts` (columns, status) + manual (rename) |
| PRJ-11 | Turn the **Tasks** plugin off for the tenant (or use an installation without it) and open a project | The board says «Install the Tasks plugin» with a short explanation instead of an error; the list still opens, without progress and with the note «Progress needs the Tasks plugin.» | manual |
| PRJ-12 | Share a project with a person at read level and with another at write level; each opens **Projects** | Both see the project; the reader sees the board but cannot add, move, edit or attach; the writer can arrange the board; both see only the tasks they may already see in Tasks (the counts can differ) | manual |
| PRJ-13 | Delete the project from «Details» (Share… and Delete are offered to a manager only) | After confirming, the project is gone from the list and in the trash; its tasks stay in Tasks with the old project name | manual |
| PRJ-14 | Open Projects in Italian and Spanish, at 390 px wide, in light and dark mode and with the keyboard only | The texts follow the language of the host; the board scrolls sideways inside its frame and the page has no horizontal scroll; every control is reachable with Tab with a visible focus; no colour alone carries a state (status, overdue, done are words) | manual + e2e `39-projects.spec.ts` (axe on the list, board, milestones, sprints and details) |
| PRJ-15 | Open a project with a start and an end date, a few tasks and a sprint, press «Burndown», and pick the sprint; complete a task in Tasks and come back; open a project with no dates | A chart with a dashed ideal line from all the tasks to none and a solid line of the tasks still open up to today (the days to come are not drawn); a line of words says how many are open and whether the work is ahead of, on or behind the ideal line; after completing a task the open line steps down on the day it was completed; a note says how many finished tasks have no completion day (they count as done from the first day); a project with no dates, or with no tasks, shows an illustrated empty state that says what to do; the chart has a text equivalent for screen readers | e2e `39-projects.spec.ts` (sprint and no dates) + manual (the steps of the line over several days) |

## Calendar

| Id | Check | Expected | Twin |
|---|---|---|---|
| CAL-01 | Open **Calendar** | The month view with six weeks, Monday first, today highlighted (a filled day number, `aria-current`), the title of the month, the buttons Today, previous and next, the segmented control Month / Week / Day, the switch «Show task due dates» (on), «My invitations» and «＋ New event». With no events and no tasks a hint with the calendar illustration shows below the grid, without blocking it | e2e `40-calendar.spec.ts` + manual (hint) |
| CAL-02 | Press «＋ New event», write a title, choose a start time (for example 10:15) and press «Create event» | The event is a chip on today with its time and title («10:15 …») and a colour bar; the end time is filled one hour after the start; the dialog says that times are local times with no time zone conversion; a day with more than three items shows «+N more», which opens a list of all of them | e2e `40-calendar.spec.ts` + manual (+N more) |
| CAL-03 | Create an event with «Every week», open the Week view and press next | The series shows on the same weekday in the week of today and in the next week; «Every month» on the 31st falls on the last day of shorter months and «Every year» on 29 February on the 28th in common years (unit tests); «Repeat until» stops the series; a multi-day event shows on each day it covers | e2e `40-calendar.spec.ts` (weekly) + Rust unit tests |
| CAL-04 | Open the Week and the Day views | The time grid of 00:00-24:00 with the all-day row on top, the events at their hour (48 px an hour), overlapping events side by side, the line of the current time in today's column, and a click on an empty slot opens a new event at that hour | e2e `40-calendar.spec.ts` (hours, line) + manual (slot click, overlap) |
| CAL-05 | Create an event and invite a person found with «Invite a person» (several, each removable), then save | The dialog «Share the event with the invitees so they can see it» with the button «Share…», which opens the sharing dialog of the event | e2e `40-calendar.spec.ts` |
| CAL-06 | As an invitee open **Calendar** | «My invitations» shows a badge with the number of events waiting for an answer, from today on; the list has quick answers Yes / Maybe / No; after answering the badge goes down | e2e `40-calendar.spec.ts` (the manager invites himself) + manual (another person) |
| CAL-07 | Open an event: read the invitees and answer; press «Add to my calendar (.ics)» | The detail shows when, where, the details, the invitees with ✓ ✗ ? and the words coming / not coming / maybe, the counts and your answer, which you can change; the file downloaded is a valid iCalendar file with `BEGIN:VEVENT`, `SUMMARY`, `DTSTART`, `DTEND` and, for a series, an `RRULE`; «Export month (.ics)» downloads every event of the month | e2e `40-calendar.spec.ts` |
| CAL-08 | Make a task with a due date today in **Tasks**; open the Calendar; turn «Show task due dates» off and on | The task is a small chip with a box and a tooltip «Task due: …» that opens nothing (it lives in Tasks); with the switch off the chips are gone; if Tasks is not installed or fails the calendar still opens and shows a short note | e2e `40-calendar.spec.ts` + manual (no Tasks) |
| CAL-09 | Delete an event (and a series) from its detail | A confirmation, which for a series says that the whole series is deleted; the chips disappear; Edit, Share and Delete are offered only to who has the level (write, manage, manage); editing a series says that the whole series changes | e2e `40-calendar.spec.ts` + manual (levels) |
| CAL-10 | Use the keyboard in the month: arrow keys, Enter, `t`, `m`, `w`, `d` | The arrows move the focus one day (or one week) and the grid follows into the next month; Enter opens the day view; `t` goes to today; `m`, `w`, `d` switch the view; nothing fires while typing in a field | manual |
| CAL-11 | At 390 px wide, light and dark, Italian and Spanish | The month shows a dot per event and, below, the list of the selected day with a button to add an event; no horizontal scroll of the page; the week scrolls inside its own area; texts and day names follow the language; colours are never the only signal (each chip has its text) | manual + e2e `40-calendar.spec.ts` (axe on month, week and dialog) |
| CAL-12 | As the Administrator open **Plugins**, choose Calendar and read «What it asks» | The plugin reads the people directory (invitees) and calls Tasks (due dates); the KPI «Status of the events» counts events and recurring events | manual |
| CAL-13 | In a weekly series open one occurrence and press «Edit this occurrence»: change the title, the place and the times; then «Delete this occurrence» on another one; then open the changed one and press «Restore this occurrence» | Only that occurrence shows the new title and times (the detail says it was changed from the series) and the others stay as they were; the deleted one disappears and the rest of the series stays; «Restore this occurrence» brings it back to the series; the buttons are offered only to who can write the event and only for an event that repeats; the widget «Today in the calendar» follows the same exceptions | e2e `40-calendar.spec.ts` + manual (rules covered by the unit tests of the plugin) |
| CAL-14 | Download the .ics file of an event with invited people who answered, and of a series with one occurrence deleted and one changed | Each invited person is an ATTENDEE line with their answer (ACCEPTED, DECLINED, TENTATIVE or NEEDS-ACTION); the deleted occurrence is an EXDATE and the changed one a second VEVENT with the same UID and a RECURRENCE-ID; another calendar shows the series with those two exceptions | e2e `40-calendar.spec.ts` (attendees) + manual (exceptions) |
| CAL-15 | Create an event at 08:00 and choose the time zone «Asia/Tokyo» in the form; open it from a browser set to another time zone; download its .ics file; then choose «Local time» | The chip and the views show the hour of your own time zone (the day too when it changes) and the detail adds «In the time zone of the event: 08:00 (Asia/Tokyo)»; the file has DTSTART;TZID=Asia/Tokyo; with «Local time» nothing is converted as before; an all-day event has no time zone | e2e `40-calendar.spec.ts` + manual (other browser time zone, a series across a daylight-saving change) |
| CAL-16 | Open the **Agenda** (key `a`), then the week and the day with «Working hours» on in «Options»; look at the week numbers in the month | The agenda lists the next 28 days, only the days with something, with today in the accent colour; the week shows the evenings and the weekend hatched; the month has the ISO week number in the first column (week 1 holds the first Thursday of the year) | manual |

## Whiteboard

| Id | Check | Expected | Twin |
|---|---|---|---|
| WBD-01 | Open **Whiteboard** with no boards | The illustrated empty state with the primary action «New whiteboard» | e2e `41-whiteboard.spec.ts` + manual |
| WBD-02 | Press «New whiteboard», give it a title and press **Create** | The board opens in the editor with the toolbar (back, title, tools, colours, undo and redo, zoom, export, who is here, share) and an empty canvas | e2e `41-whiteboard.spec.ts` |
| WBD-03 | Pick **Sticky note**, click the canvas and type a text; press Escape | A sticky note appears where you clicked, with the text wrapped inside it; double click or Enter on it edits the text again | e2e `41-whiteboard.spec.ts` |
| WBD-04 | Draw a rectangle by dragging, move it by dragging, press **Undo**; also try the ellipse, text, arrow and pen tools, the colours, Ctrl+D, Delete, resize handles | Each object is drawn as expected; the move is undone and the rectangle goes back; a selection shows its handles; the pen stroke is smooth; Ctrl+Z and Ctrl+Shift+Z undo and redo | e2e `41-whiteboard.spec.ts` + manual |
| WBD-05 | After a change wait for «Saved» (about 3 seconds), reload the page and open the board again | The objects are all there; leaving the board with the back button also saves | e2e `41-whiteboard.spec.ts` |
| WBD-06 | Open the same board in two sessions and draw in one | The object, its text and its changes appear in the other without a reload, in both directions; an undo in one is undone in the other | e2e `41-whiteboard.spec.ts` |
| WBD-07 | Move the mouse over the canvas in one session | In the other session a small coloured pointer with the name of the person follows, and the avatar of the person is among those who are here | e2e `41-whiteboard.spec.ts` + manual |
| WBD-08 | Check the list and the editor with a screen reader or axe; use only the keyboard (Tab to the canvas, Tab and Shift+Tab between objects, arrows, Enter, Delete, `?`) | Every toolbar button has a name, the canvas is announced with the number of objects of each kind, the main actions work from the keyboard and the legend of shortcuts opens with `?`; no serious axe violation in light and dark | e2e `41-whiteboard.spec.ts` + manual |
| WBD-09 | Share a board for reading only with another person and open it as that person | The board is drawn and follows live what the writers do, but there are no tools, no colours and no undo, the title cannot be edited and nothing the person tries changes the board; zooming and panning work | manual (unit tests of the reader rules) |
| WBD-10 | Zoom with the wheel and the buttons (10% to 400%), pan with Space and drag, the middle button or the Hand tool, press «Fit to content»; on a touch screen pinch with two fingers | The view follows and stays within the limits; the pointer under the finger or the mouse stays where it was while zooming | manual |
| WBD-11 | Export the board as **PNG** and as **SVG** | Two files named after the board are downloaded; they show every object on the paper with the chosen background, with a margin around | manual |
| WBD-12 | Delete a board from the list | After the confirmation the board is gone and, if it was the last one, the empty state is shown | e2e `41-whiteboard.spec.ts` |
| WBD-13 | Draw a board bigger than a frame of the live channel (a few hundred notes), then open it in a second session | The second session receives the board in pieces and shows all of it; no error is shown | manual (unit tests of the frames) |
| WBD-14 | In the editor press «Templates» and start from each of the four (Kanban, SWOT, Retrospective, Brainstorm); undo; try it in Italian and Spanish; open a board as a reader | The frames and notes appear in the middle of what you see, with their titles in your language, the frames behind the rest; everything is selected and one undo takes the whole template away; two people see it appear live; a reader has no «Templates» button | e2e `41-whiteboard.spec.ts` + manual |
| WBD-15 | Draw a frame (tool «Frame», key F), name it with a double-click on its title, put notes inside, then move it by its title, duplicate it and use a marquee over a frame | The frame is a light area with a title band, always behind the notes; only its title band and border are picked, so the notes inside stay easy to pick; moving or duplicating the frame takes the notes inside it along (not the ones outside); a marquee picks a frame only when it is wholly inside the rectangle; PNG and SVG exports show the frames | e2e `41-whiteboard.spec.ts` + manual |
| WBD-16 | Press «Templates» on a board | Nine templates are offered, each with a small drawing: kanban, SWOT, retrospective, brainstorm, mind map, user journey, start/stop/continue, impact and effort, flow; one click puts it in the middle of the screen as a single step that Undo takes away; a reader has no button | manual |

## Interface 1.0.15

| Id | Check | Expected | Twin |
|---|---|---|---|
| UI15-01 | As the Administrator open **People** | The column of the organizations shows the name of each organization (not its slug); the home organization too | manual |
| UI15-02 | As the Administrator open **Plugins** in the card view, at 1280 px and at 400 px | The cards have no signature line but a «Signed» pill (the signer in its tooltip) for signed plugins; every badge (kind, status, signed, development, update) is under the name, none is cut; the list has the pill in the Signature column, next to who signed | manual |
| UI15-03 | As the Administrator open **Log** at 1280 px and at 800 px | The filters (search, who, what, organization) and «Show» sit in one wrapping row; no field overlaps another | manual |
| UI15-04 | As a Tenant Manager with many apps open the **Overview** | There is no «Your apps» list at the top (the sidebar has the apps); «My recent activity» stays inside its card, long lines end with «…» | manual |
| UI15-05 | Organization settings › Sharing: «Permanent links» is on by default (no box); turn it off: the box «Maximum length of the links, in days» appears (1 to 3650). Share a resource and create a public link in both cases | Permanent (maximum 0): the dialog offers the «Permanent link» switch, on by default, and the days box only when it is off; the link works on every visit; with a maximum, no switch: the days box (at most the maximum) and the dialog says until when the link works | manual |
| UI15-06 | Share a resource you own, transfer the ownership to another person (not as Tenant Manager) | «Ownership transferred» and the dialog closes; no error message | manual |
| UI15-08 | In a plugin whose page calls `msk.share(id, { principals: [people], level: "read" })` (for example the review flow of a distribution) open the share dialog on an item you manage | The dialog opens with the box «Suggested by the app»: the names, a level and the button «Share with N»; one press shares with all of them and says «Shared with N»; people already shared with at that level or more are not counted; without the box the dialog is the usual one | manual |
| UI15-09 | With the developer profile on, sign in and look at the top bar on several pages | No banner under the bar; a round orange button with the bug icon, next to the tenant switcher and before the search box, on every page (the search box keeps its place and size); the tooltip and the panel opened by the pill read the whole warning and offer «Developer tools»; the sign-in page still has the full banner | e2e `18-developer-profile.spec.ts` + manual |
| UI15-07 | Open an app from the sidebar (slow the network in the browser tools to see it) | A spinner with «Loading <app>…» shows in the middle until the app has started; then the app shows the standard spinner (same ring, «Loading…», the page under it stays usable) while it reads its data, and it disappears when the data is drawn; an app with an error does not keep the spinner | manual |

## Navigation layout

| Id | Check | Expected | Twin |
|---|---|---|---|
| NAV-01 | As a Tenant Manager open Tenant settings › Identity and appearance › Navigation and press «Customize» | The groups of the distribution (or none) become editable; «Add a group» adds a group with a name, an icon and the apps | e2e `42-navigation.spec.ts` |
| NAV-02 | Add an app to a group, add a subgroup with another app, move them with the arrows, give the names in Italian too, save | «Settings saved»; an app is in one place only: adding it to a group takes it out of the previous one | e2e `42-navigation.spec.ts` |
| NAV-03 | Look at the sidebar (open) | Each group is a heading with its icon, the number of apps and a chevron; its apps are under it and the subgroups are indented with a line at the left; the headings collapse and the state is remembered | e2e `42-navigation.spec.ts` |
| NAV-04 | Close the sidebar and hover a group | One icon for the group; a menu opens with all the apps of the group and of its subgroups | manual |
| NAV-05 | Press «Restore» and save | The sidebar goes back to the groups of the platform (or of the distribution) | e2e `42-navigation.spec.ts` |
| NAV-06 | As the Administrator set a layout in System › Identity and appearance › Navigation, with «Tenants may customize it» off | Every organization shows it; a Manager sees the setting locked | manual |
| NAV-08 | In the sidebar look at the active item, open and closed | An accent bar on its left edge | manual |
| NAV-09 | Closed sidebar: an app of a group gets an unread notification | A red dot on the icon of the group; it goes away when the notification is read | manual |
| NAV-10 | In the editor drag an app onto another app, onto another group, a group onto another group, a subgroup onto another of the same group | The order follows the drop; the app leaves its old group; the arrows give the same result with the keyboard | manual |
| NAV-11 | As the Administrator tick «Keep this group in every tenant» on a group and save; as a Tenant Manager set a layout of your own | The locked group is first in the sidebar of the tenant, then the groups of the tenant; «Of the platform» shows the platform's groups read only | manual |
| NAV-07 | Switch the language to Italian | The group names written for Italian are shown; the others show the name of the base language | manual |

## Sharing with all members
| ID | Steps | Expected | Mode |
|---|---|---|---|
| SH16-01 | Open the sharing dialog of an item you manage and press «Share with all members» | «Shared with all members»; the list «Shared with» shows «All members»; the button is disabled; a person who joins the organization afterwards sees the item | manual |
| SH16-02 | As a Tenant Manager open **Manage › Groups** | The group «All members» says «Every member of the organization», has no list of people, no «Add», no delete; the page of the group offers no edit | manual |
| SH16-03 | In a plugin page call `msk.share(id, { principals: [{ type: 'all' }] })` | The dialog shows «All members» in the box «Suggested by the app»; one press shares with everybody | manual |
| SH16-04 | A plugin reads `ctx.resources().shares(id)` for an item you manage, and `resources.list` | The first lists people, groups and links (no token) with `visibility`; each entry of the second has `visibility` (`private`, `shared`, `organization`, `public`); a person who only reads the item is refused | manual |
| SH17-01 | In a plugin that shows a badge, read the rows of `msk.crud(...).list()` of an item private, shared with a person, shared with «All members» and with a public link | Each row has `visibility`: `private`, `shared`, `organization`, `public`; a single `get()` has it too; no call per row is needed | manual |
| SH17-02 | In `distribution.toml` set `[[plugin_labels]]` for `com.mosaikit.files` with `label = "Files"` and `[plugin_labels.i18n.it] label = "File"`; run `mosaikit-product validate` and start | `validate` has no finding; the sidebar, the page title and the search say «Files» (English) and «File» (Italian), in every other language «Files»; an entry with an empty label is an error of `validate` | manual |
| SH17-03 | With an unread notification from an app, look at the sidebar open, closed (flyout of the group) and on the phone drawer | The entry of that app has a red dot (the group keeps its own); reading the notification clears both | manual |
| SH18-01 | A plugin declares `[[resources]] actions = ["download"]`; share an item with a person at read level, then `PUT .../grants` with `actions: ["download"]` | The person's `ctx.can_on(id, "download")` is true and `"run"` false; the grants list shows the action; changing only the level keeps it | manual |
| SH18-02 | A plugin sets `[ui] share_page = "sharing"` (or the distribution sets it with `[[plugin_labels]] share_page`); press Share on one of its items | The page opens at `sharing?resource=<id>` instead of the dialog of the shell; an item of an app without `share_page` still opens the dialog | manual |
| SH18-03 | On that page call `msk.pickPrincipals({ kind: 'both' })`, search a person and a group, choose both | The picker returns both (`type`, `id`, `name`); Cancel returns an empty list | manual |
| SH18-04 | In `distribution.toml` set `[[plugin_labels]] plugin = "com.mosaikit.ai-assistant"` `hidden = true`, then start; also list the plugin in a `nav.layout` of the tenant | The sidebar has no AI Assistant entry (nor under «Other apps», nor in the layout of the tenant); the app is still on and the top-bar button opens the panel | manual |
| SH18-05 | As a Tenant Manager open Tenant settings › AI Assistant, with «Allow keys of the tenants» on and then off (System › AI assistant) | On: provider, model, key and «Use the platform key» work; off: a note says the Administrator has not allowed it; the Tokens and settings tab of the panel has no key form | manual |
| SH18-06 | Serve the app over plain HTTP from a name that is not localhost (for example `http://<LAN address>:49080`), sign in, open a few apps, open a presence-enabled note, copy a link in a share dialog | No blank page and no `crypto.randomUUID is not a function` in the console; apps open; the link is copied (fallback field) | manual |
| SH18-07 | Register `mosaikit.exe --headless` as a Windows service (for example with WinSW, account `NetworkService`), start it, open the address from another machine, then stop the service | No icon or window in any session; the app answers; at the stop `mosaikit.log` shows `stop requested`, `shutdown: closing the database` and the sidecars stopping, and the exit code is 0 | manual |
| SH18-08 | In `distribution.toml` of a product set `[product] version = "0.3.2"`, `[about] changelog = "CHANGELOG.md"` with a `## 0.3.2` section, then build and start; open Help › About | Title and first line show 0.3.2; "What is new in version 0.3.2" lists the items of the file, not «No notes for this version»; in Italian the `changelog_it` file is used | manual |
| SH18-09 | Start the desktop program, sign in and leave the page open in the browser, then choose Quit in the tray menu (or stop the headless program with Ctrl+Break) | A window shows «Shutting down», the step (closing connections, closing the database, stopping each sidecar n/N) and the seconds; the program is gone within about 10 seconds although the page is open, and no sidecar process (java, node, postgres of a sidecar) is left | manual |
| SH19-01 | Share a file or a folder of Documents with a person at read level through the share dialog; then, as a Tenant Manager, `PUT .../grants` with `actions: []` (and later `["download"]`) | With no list the person downloads as before; with `actions: []` the download of the file and the zip of the folder answer 403 «the share does not allow the download» while the list and the preview of the folder stay; with `["download"]` it works again; whoever has write and the owner always download | manual |
| NT-D1 | A page calls `msk.notifications.markRead({ resource: id })` (or the logic `ctx.notify_done`) for an item of which the person has two unread notifications | Both are read: the red dot of the app and the bell go down by two without opening them; the notifications of the same plugin about other items stay unread; a call with neither `resource` nor `at` is refused; a plugin that names another plugin without `[permissions] notify_done` is refused | manual |
| ST-01 | A plugin declares `[[config]] scope = "tenant"` (a text, a secret) and `[ui] settings_page`; in two tenants the Manager opens Tenant settings > Apps > the plugin, saves a title and a key | The key is saved and shown as «Saved» but never given back; the other tenant still has the default; the logic of each tenant reads its own; the Log has the keys and who, never the key; Administrator > Plugins > the plugin > Configuration shows only the platform settings; the page of the plugin is shown in the same section | manual |
| PL-01 | A page of a plugin with `[ui] share_page` calls `msk.publicLink.get/create/revoke` for an item the person manages (a Writer cannot; a tenant with public links off refuses with a clear error) | `create` returns the address once and the link opens read only; `get` then shows it active with the password and expiry but no address; the Log has link.create and the owner is notified; `revoke` closes the link (the address gives «invalid, expired or revoked link») and `get` says inactive; the 31st creation in 10 minutes is refused | manual |

## Plugin kit wave 1: long lists, shortcuts, import and export, templates

Tasks, Contacts, Bookmarks, Snippets, Documents (Files), Forms and Surveys use the new helpers of the plugin kit (virtual list, shortcuts, undo toast, CSV download). Twin column: what covers the check today.

| Id | Check | Expected | Twin |
|---|---|---|---|
| PKA-01 | In **Tasks** with 100 or more tasks, scroll the list view; press `n`, `/` and `?` | The list scrolls without lag and keeps the group titles; `n` puts the cursor in the quick-add line, `/` in the filter, `?` opens the sheet of shortcuts | Manual (the vitest suites of tasks and plugin-api; browser twin needs a tenant with 100+ tasks: not automated yet) |
| PKA-02 | Delete a task with the cross of its card, then press **Undo** in the toast; delete another and wait | Undo brings the first task back; the second is really deleted after about six seconds | Manual (not automated yet (needs the timer of the undo toast)) |
| PKA-03 | In **Contacts** press **From directory**, search a colleague and add them | A contact with their name, the company kind Internal and the tag team is created (a Tenant Manager or a person with the share permission only; others see a message) | Manual (not automated yet) |
| PKA-04 | Open **Contacts** with 100 or more contacts in Cards and in List | Letters and rows scroll in a box; the cards keep as many columns as fit when the window is resized; selecting a card opens the panel | Manual (covered by the vitest suite of contacts (rows and columns); browser twin needs 100+ contacts: not automated yet) |
| PKA-05 | In **Bookmarks** press **Import** and choose the bookmarks file exported by a browser (HTML) with some addresses already saved | The dialog counts the new bookmarks and how many are skipped as already saved (www, a final slash, http or https and tracking parameters do not count); folders become tags | Manual (covered by the vitest suite of bookmarks (parser, rules); browser twin not automated yet) |
| PKA-06 | Press **Export**, choose the browser file and then CSV; import both again in a clean tenant | Both files carry title, address, note, tags and favourite; the HTML opens in a browser import; the CSV opens in a spreadsheet with accents right | Manual (covered by the vitest suite of bookmarks (round trip); browser twin not automated yet) |
| PKA-07 | Press **Duplicates** with two bookmarks of the same page | The dialog groups them; «Keep …, delete the others» removes the extra ones (only the ones you manage); typing a saved address in the form shows «Already saved as…» | Manual (not automated yet) |
| PKA-08 | Open a snippet of kind SQL, Rust, YAML and TypeScript, in the light and in the dark theme | The code is coloured (keywords, strings, numbers, comments) and readable in both themes; a Text snippet stays plain; nothing in the code is run or drawn as HTML | Manual (covered by the vitest suite of snippets (grammars, escaping); screenshots in light and dark by hand) |
| PKA-09 | In **Documents** open **Recent**, then star two files with `f`, open **Favourites**, then **Shared with me** | Recent lists the newest files of all folders; Favourites keeps the stars (in this browser) and drops a file that is deleted; Shared with me shows what others own; none of them offers Upload | Manual (covered by the vitest suite of files (app.test.ts, places.test.ts)) |
| PKA-10 | Open a folder of 400 or more items; scroll, press Ctrl+A, use the arrows | The list and the grid scroll without lag; Ctrl+A selects the whole folder; the arrows move through rows that were not drawn | Manual (covered by the vitest suite of files (5000 items); browser twin not automated yet) |
| PKA-11 | In **Documents** press `?`; then `g r`, `g f`, `g s`, `g m`, `v`, `r` | The help sheet lists the shortcuts; the keys move between Recent, Favourites, Shared with me and My files, switch list and grid and refresh | Manual (covered by the vitest suite of files (g m)) |
| PKA-12 | In **Forms** press **New form** and choose the template Feedback | The title, introduction, thank-you text and five fields are filled in (the email field only appears for those who answer Yes to being contacted); everything can be edited; Blank form clears the fields | Manual (covered by the vitest suite of forms (templates.test.ts)) |
| PKA-13 | Open the answers of a form and the results of a survey with 60 or more responses; export the CSV | The list of answers is a scrolling box with a header row, the counts and bars stay; the CSV has every answer with the header, and accents open right in a spreadsheet | Manual (browser twin needs 60+ answers: not automated yet) |

## AI Assistant

A chat assistant (plugin `com.mosaikit.ai-assistant`, icon in the top bar) and an MCP server, with the tools the apps declare. The Administrator sets the provider in System › AI assistant. Twin column: what covers the check; the e2e uses the test provider (`tool:<name> <json>` asks for that tool).

| Id | Check | Expected | Twin |
|---|---|---|---|
| AIA-01 | Before a provider is set, sign in as a Tenant Manager; then as the Administrator open System › AI assistant and save a provider and a key | No assistant icon in the top bar before; after, the page shows the provider, the model, the limit and «A key is saved» and never shows the key again | e2e `46-ai-assistant.spec.ts` |
| AIA-02 | Press the sparkles icon in the top bar, ask for `kernel__whoami` (test provider) or «who am I?» (real model) | A side panel opens with the chat; the answer shows a step «Used: kernel › whoami» and the name of the person; Escape (also with the cursor in the chat) or the close button closes the panel | e2e `46-ai-assistant.spec.ts` |
| AIA-03 | Ask the assistant to create a note, then press **Review and run**; first Cancel in the dialog, then Confirm | The change is proposed, never run alone; the dialog of the platform (not the page) shows the tool and the values; Cancel runs nothing and the assistant says so; Confirm creates the note, which is in Notes with the person as the owner | e2e `46-ai-assistant.spec.ts` |
| AIA-04 | Send a message, open **Chats**, reopen the chat, rename it, delete it | The chat is saved after the first answer, listed newest first, resumes with its messages, takes the new name and is gone after the confirmation | e2e `46-ai-assistant.spec.ts` |
| AIA-05 | In **Tokens and settings** make a token (read-only) and call the MCP address with it (`tools/list`, `kernel__whoami`, a write tool); then revoke it | The token is shown once; the tools are listed; the read works; the write is refused as read-only; after the revocation the same token gets 401 | e2e `46-ai-assistant.spec.ts` |
| AIA-06 | As a User (not a Manager) ask for the KPIs of the tenant; ask for a note of a colleague that is not shared with you | The KPI tool is not offered to a User and the assistant says it cannot; the colleague's note is not found: the assistant sees only what the person sees | Manual |
| AIA-07 | In a tenant where the plugin is off, or with the provider switched off, look at the top bar | No icon; the chat answers `assistant_off` if called | Manual |
| AIA-08 | Ask many questions in a row until the hourly limit of System › AI assistant is reached | A clear message that the limit was reached; it works again later | Manual |
| AIA-09 | With Ollama (a model with tool calling, e.g. `qwen2.5`) set the provider «OpenAI-compatible» with the address `http://localhost:11434/v1`, any model name from `ollama list`, no key; ask «how is my tenant doing?» | The assistant calls the KPI or tenant tools and answers from the real data, with no data leaving the machine | Manual |
| AIA-10 | In Claude Desktop add the connector (or the `mcp-remote` snippet of the token page) with a token; ask «list my notes» and «create a note called X» | The notes are listed; with a read-only token the creation is refused by the platform; with a token that may write, Claude Desktop asks for its own approval and the note is made | Manual |
| AIA-11 | As a Tenant Manager, with «Tenants may bring their own key» turned on, set a provider and a key of the tenant in Tokens and settings; then remove it | Only that tenant uses the key (its cost and data go to that account); removing it returns to the platform key; another tenant is not affected | Manual |
| AIA-13 | In Claude Desktop add a custom connector with only the address of the MCP server (Settings › Connectors) | The browser opens the consent page of the platform (sign in first if needed), shows «Claude … wants to connect», asks Allow or Deny and whether it may change data; after Allow the connector works; the access is listed in AI Assistant › Tokens and settings as «… (OAuth)» and Revoke ends it | Manual |
| AIA-14 | Ask the assistant a long question with a real model | The answer appears word by word, steps appear as they happen, and the chat is saved at the end | Manual |
| AIA-15 | In the chat press **+**, choose an image (png, jpeg), then ask «what is in this picture?» with a model that sees images (Claude, GPT-4.1, `llava` on Ollama) | The file shows as a chip with its name and size, goes with the question, appears on it, and the model describes it; a file that is not an image, PDF or text (an `.exe`, a video) is refused with a message; at most four files, 5 MB for an image, 10 MB for a PDF, 200 KB for a text | Manual |
| AIA-16 | Drag a text file (`.csv`, `.md`) onto the box, and paste an image from the clipboard | Both attach; the text file is read by the model as part of the question | Manual |
| AIA-17 | Press the microphone, say «chi sono e in che tenant» (Chrome or Edge, on https or localhost) and stop talking | The microphone turns red while listening, the words appear in the box and are sent when you stop; with the microphone refused a message says how to allow it; in a browser without speech recognition the button is hidden. The browser sends the audio to its own speech service | Manual |
| AIA-18 | As the Administrator open System › AI assistant, save the provider, (models appear as soon as the address and key are typed, no save needed), choose the **Default** radio on one, tick two others and save; sign in as a User | The User's chat has a chooser with the default and the two models; a Tenant Manager sees every model of the provider; the choice is remembered in the browser | Manual |
| AIA-19 | Look at the box to write in | One line of text with the microphone at its end, a thin bar with «+», the model and the send button; the text grows up to about eight lines; Enter sends, Shift+Enter makes a new line | e2e `46-ai-assistant.spec.ts` + manual |
| AIA-20 | As the Administrator open System › AI assistant, choose OpenAI-compatible and write an address nobody listens on, then leave the field | The error of the provider appears next to the address (not only as a toast) with the hint about /v1; with a reachable address the models are listed without saving, exactly one is the default | Manual |
| AIA-21 | With a provider set, turn the plugin AI assistant off in a tenant and open System › AI assistant and, as its Tenant Manager, Plugins | The settings page tells in how many tenants the plugin is on; the Manager's page shows a notice that the plugin is off and how to get the icon | Manual |
| AIA-12 | Switch the language to Italian | The page, the panel, the System page and the confirmation are translated (Assistente AI, Nuova chat, Controlla ed esegui) | Manual |
## Platform-wide presence

The shell keeps one presence connection per tenant: people are seen as online in every page, not only in Chat. Twin column: what covers the check today.

| Id | Check | Expected | Twin |
|---|---|---|---|
| PRS-01 | Sign in as two people in two browsers; leave the second on the Notes page (not Chat); in the first open the picker of people or any list that shows a presence dot | The second person is shown online (available) although they never opened Chat | Playwright (`45-presence.spec.ts`) |
| PRS-02 | Close the browser window of the second person (or sign out) | The first person sees them offline within a few seconds, not after minutes | Playwright (`45-presence.spec.ts`: sign out); Cargo (`platform_presence_over_http`: connection lost) |
| PRS-03 | Leave the second person without touching mouse or keyboard for 5 minutes | They show as away; one key press or a click and they are available again | Manual (the 5-minute clock is covered by the vitest suite of presence.ts) |
| PRS-04 | Open the same tenant in two tabs; leave one hidden for more than 2 minutes and keep working in the other | The person stays available; closing the active tab makes them away, closing both makes them offline | Cargo (`platform_presence_over_http`: tabs); vitest (hidden tab) |
| PRS-05 | Type for 6 minutes inside a plugin page without leaving it (no input reaches the shell outside the frame) | The person does not turn away | Manual (covered by the vitest suite of plugin-api (forwardActivity)) |
| PRS-06 | A person of another tenant is signed in | They never appear in the list of this tenant | Cargo (`platform_presence_over_http`) |

## Overview by role

The overview is drawn from the role the kernel gives the person in the tenant (or the Administrator of the platform), never from a switch in the interface. The look is the same in light and dark: hero strip, cards with a sparkline, week strip.

| Id | Check | Expected | Twin |
|---|---|---|---|
| OVR-01 | As a User open the Overview | A hero strip with the greeting and «Here is your week in <tenant>.»; cards Your items (with a sparkline of the last 7 days), Unread notifications, Shared by me, Shared with me; «Pick up where you left off», «My week» (seven days, today marked, the number due each day, late items in red), «For you», «My recent activity», «Your apps» (shortcuts, the most used first); nothing of the tenant (no «Active people», no «Usage by app») | e2e `12-review-round1-platform.spec.ts` (R1-O-01) + `tests/manual/checks/ovr.ts` |
| OVR-02 | As a Tenant Manager open the Overview | A hero strip with «Here is how <tenant> is doing.»; cards Members (guests and groups, sparkline of active people), Active users, Items (space, sparkline of events), Shares; «Waiting for you», «Active people», «Recent activity» (the team), «For you», «Usage by app», the usage panel; then «Your space» with the personal lists | e2e `12-review-round1-platform.spec.ts` (R1-O-02) + `ovr.ts` |
| OVR-03 | As Administrator open the Platform overview | A hero strip with the greeting; cards Active tenants, Active users, Administrators, Items (with the storage), Active plugins; services, to do, tenants by storage, requests with a sparkline, notifications, recent errors, one card per app; no personal week | e2e `12-review-round1-platform.spec.ts` (R1-O-03) + `ovr.ts` |
| OVR-04 | Open each of the three overviews in light and in dark mode | Cards, hero and week strip readable (text and numbers 4.5:1 or more); the hero keeps its gradient; the sparklines keep their hue | e2e `everywhere` + `ovr.ts` |
| OVR-05 | Open the overview of a User with no due dates and no activity, and of a tenant with no items | Each empty widget shows the small illustrated empty state (picture, title, one line): «Nothing due this week», «No activity yet», «No usage yet» | manual |
| OVR-06 | Italian and Spanish: open the three overviews | The hero, the cards, the week strip and the widgets are translated, no English left | e2e `14-lang-es-coverage.spec.ts` + manual |
| OVR-07 | Narrow the window to a phone (390 px) on each overview | One column, no horizontal scroll; the hero stacks its buttons under the text; the week strip keeps seven days | e2e `everywhere` |

## Layout Studio

The official layout `layout-studio` (mosaikit-plugins): indigo band, grey sidebar with grouped apps, white work area, 3D icons (3dicons.co, CC0). Automated twin: e2e `45-layout-studio`.

| Id | Check | Expected | Twin |
|---|---|---|---|
| LST-01 | As the Administrator choose **Studio** in System › Identity and appearance › Layout; open a tenant as its manager | An indigo band with the brand and a centred white search, a grey sidebar with the apps, a white work area; the active page is white with an accent bar at its left | Playwright (e2e `45-layout-studio`) |
| LST-02 | Look at the apps in the sidebar and at their groups | Each official app has a 3D icon; hovering an item changes its background softly; an app with no 3D icon keeps its line icon | Playwright (e2e `45-layout-studio`) |
| LST-03 | Switch the shell between Light, Dark and System | The band, sidebar and work area follow the shell mode (dark: deep blue band and sidebar), not only the operating system; the band text reads at 4.5 to 1 | Playwright (e2e `45-layout-studio`) |
| LST-04 | Narrow the window to a phone (400 px) | A drawer with the same look; no horizontal scroll | Manual (the phone is covered for every layout by `11-layouts`) |
| LST-06 | Studio: close the sidebar with the button in the band, with and without «names under the icons» (Account › Appearance) | The line of the brand block and the one of the sidebar are one continuous line, open (240 px) and closed (60 px); the closed bar has one icon for each group (3D) and, with the names on, the name under each icon; a group opens its apps in a menu at the side | manual |
| OVR-30 | Tenant Manager: open the Overview with some history (people signed in over two months, public links, access requests, invitations, notifications) | Three columns: Waiting for you (total, bar with a segment for each kind, a row for each with its button), Active people (figure over members, change against last month, area chart), Recent activity (a column for each day and the latest events); For you (wide, with the map of the last five weeks) beside Usage (a line for each figure); the hero has the eyebrow, the headline and two buttons under the text | manual |
| LST-05 | Plugins › Layouts › Studio | The card shows the pictures, the text and the credit of the icons (3dicons.co, CC0) | Manual |
## Return address and own-list visibility (1.5.1)

| Id | Check | Expected | Twin |
|---|---|---|---|
| RT-01 | Open `<server>/?return=%23%2Ft%2F<tenant>%2Fp%2F<plugin id>#/login/<tenant>` signed out, sign in | After the sign-in the page of that app opens, not the tenant home; the address loses `?return=`. A `return` of another origin, `//host`, `javascript:` or a `#/login` route is ignored (the home opens) | vitest `returntarget.test.ts` |
| RT-02 | In a plugin whose own list command calls `ctx.resources().visibility(ids)` (Geoportal), share one item with a person, with all members and by public link | The list shows the exact badge (Shared, Organization, Public) for items the person only reads too; an id of another plugin or one the person cannot see gets none | kernel `visibility.rs` |

## Test of the sign-in (1.5.3)

| Id | Check | Expected | Twin |
|---|---|---|---|
| TK-01 | As Administrator: a tenant with the provider saved, tab Sign-in › **Test the sign-in** (disabled while there are unsaved changes), sign in as Anna Rossi in the window | The window says the test is done and closes; a dialog «ID token of the test» lists username, the role it would get (Tenant Manager for `mosaikit-managers`), the values found in the roles claim, the groups, and the JSON of the claims with Copy; nobody is signed in and no account of Anna exists in the tenant | crates/server/tests/oidc.rs `test_of_the_sign_in_shows_the_token_and_signs_nobody_in` |
| TK-02 | Same test with a roles claim that the ID token does not carry | The role shows «Refused: no allowed value» (or User when no User value is set) and the values found are «None»: the claims listed show where the claim really is | by hand |
| TK-03 | Administrator: the people tab of a tenant with the provider; then the people page of its Tenant Manager | No «New Tenant Manager» and no key (password) in the Administrator's tab; with the roles from the provider the role is plain text (no selector) and the Tenant Manager has no «Make Tenant Manager» / «Make User»; with the roles kept in Mosaikit the role changes; suspend still works; the API refuses with `oidc_tenant` / `oidc_roles` | crates/server/tests/oidc.rs `people_of_a_tenant_with_a_provider_are_not_managed_by_hand` (the screens by hand) |

## Sharing page of Documents (1.5.1)

| Id | Check | Expected | Twin |
|---|---|---|---|
| FSP-01 | In Documents select a folder and press Share | A page opens (not the dialog) with the title «Sharing of "<name>"», a table with a row for each person or group, «Add people or groups…» and the public link below; with no shares it says only you and who manages it can see it | e2e `48-files-share-page.spec.ts` |
| FSP-02 | Share the folder with everybody, tick Edit and Download, then Remove | Each tick changes the share (level `write`, action `download`) as the server records it; the manage level shows Download on and fixed; Remove leaves the folder private again | e2e `48-files-share-page.spec.ts` + vitest `sharepage.test.ts` |

## Restricted access

A person limited to one app, or to one item of an app, with no sidebar and no Home (docs/shell-scope-plan.md). Set by the Tenant Manager in Settings › Identity and appearance › Navigation › Restricted access.

| Id | Check | Expected | Twin |
|---|---|---|---|
| RA-01 | As a Tenant Manager open Settings › Identity and appearance › Navigation; in «Restricted access» choose Add access, pick a person, the app Notes, and save | The card first says «Everybody sees the whole tenant»; after the save the row stays; a Tenant Manager, an unknown app or the same person twice are refused | e2e `47-restricted-access.spec.ts` |
| RA-02 | Sign in as that person | The app opens full window under a slim bar with only the person menu (Account, Notifications, Sign out); no sidebar, no Home, no search; `#/t/<tenant>`, another app, Manage and Trash lead back to the app | e2e `47-restricted-access.spec.ts` |
| RA-03 | As that person ask the server for another app (`/api/t/<tenant>/p/<other>/r/<kind>`) and for the context | The other app is refused; the context lists only the app and carries `scope` | e2e `47-restricted-access.spec.ts` + kernel `shell_scope.rs` |
| RA-04 | In Maps make two maps A1 and A2; limit user 1 to Maps › A1 (read) and user 2 to Maps › A2 (read and edit); sign in as each | User 1 lands on the detail of A1 and cannot open A2 or list the maps; user 2 lands on A2 and can edit it; the Tenant Manager sees both | Manual + kernel `shell_scope.rs` |

## Public access

One Home for visitors and people (docs/architecture.md, «Public access»; mockup in docs/mockup/public-access.html). The Tenant Manager turns it on in Tenant settings › Sharing › Public access.

| Id | Check | Expected | Twin |
|---|---|---|---|
| PA-01 | With public access off, open `#/t/<tenant>` without signing in | The sign-in page; `GET /api/t/<tenant>/context` answers 401 | e2e 49 |
| PA-02 | As the owner open the Home, the menu of a tile, Publish on the home | The tile gets the pill «Public»; items nobody published have no pill | e2e 49 |
| PA-03 | Open the tenant without signing in (another browser) | Same Home: the published item only, a «Sign in» button and the banner, no person menu; reads work, writes and management answer 401/403 | e2e 49 |
| PA-04 | As the visitor type in the search box, hide and show the filter panel, choose a filter | Only published items match; the panel keeps its state; chips show the active filters | e2e 49 |
| PA-05 | As Tenant Manager open Published items, Unpublish… and give a reason | The visitor no longer sees it; the owner still has the item and is notified; the removal is in the log | e2e 49 |
| PA-06 | Publish a folder with 3 notes inside; add a 4th afterwards | The Share dialog warns «The 3 items…»; the visitor sees all four | |
| PA-07 | Turn public access off | Visitors are refused at once; the published items stay marked for their owners and are public again when it is turned on | |
| PA-08 | As a member of a tenant open to visitors choose Sign out; also open the bare address of a server with one such tenant | The public Home of the tenant, with no flash of the sign-in page on the way | e2e 49 |
| PA-09 | As a member open the Home, choose the app Tasks only in the filters | A filter «Priority» and «Done» appear with the counts of the values; ticking one narrows the list; choosing another app, or none, removes them (items saved before 1.6 appear once saved again) | |
| PA-10 | As a visitor open the filters of the Home | No «Source», «Owner» or «Visibility» filter (only public items exist) | e2e 49 |
| PA-11 | A plugin type with `public_read = false` or `listable = false`: try to list one of its items in the Home (share dialog) | The kernel refuses with a clear error and the item is never a card; the other types of the plugin work as before | cargo test |
| PA-12 | Open the share dialog of an item | Two separate sections: «Anyone, listed in the Home» (says that it is not the public link) and «Public link (read only)»; the link, with or without password, never appears in the Home | manual |
| PA-13 | Tenant settings › Public access: turn on «Review publications before they go on the Home»; as a member publish an item | A request is created (the item is not public); the Tenant Managers get a notification, the entry «Reviews» of the icon bar shows a badge, and the reviewer opens the item to read it | e2e 49 |
| PA-14 | As a reviewer approve the request; then refuse another with and without a reason | Approving publishes the item and the requester is told; refusing without a reason is refused, with a reason the requester sees it; the Log has the three events | e2e 49 |
| PA-15 | Change a published item while the review is on | The item stays public and a request «changed since it was approved» waits; refusing it withdraws the item | manual |
| PA-16 | Reviewers: add a person and a group in Tenant settings; sign in as that person; ask as author of a request | The person reaches «Reviews» and decides; the author cannot decide their own request (four eyes) unless the setting allows it | manual |
| PA-17 | Product with `tenant_directory = "opt_in"` and two organizations: open the sign-in page | No list; an "Organization" field; typing the exact name or slug finds it; a part of the name does not | manual |
| PA-18 | Tenant settings of an `opt_in` product: turn on «List this organization in the directory» | The organization now appears in the list of the sign-in page; off again and it is gone | manual |
| PA-19 | Open `#/t/<slug>/notes` while signed out, sign in as a member of that organization | After signing in you land on the page you asked for, not on the Overview | manual |
| PA-20 | An app with `tags`, `number`, `date` and `bbox` fields with `filter = true` and a `group`: choose that app on the Home | The filters sit in collapsible panels named by group; tags can be searched; ranges and the box narrow the list and the counts | manual |
| PA-21 | A command of a plugin calls `ctx.set_attrs` and `ctx.set_thumbnail` for an item | After the command, the Home filters count the new values and the card shows the picture; a person who may not change the item changes nothing | manual |
| PA-22 | Open «Metadata» of an item, fill description, keywords and language, save; publish it; reload the Home signed out and open «Details» of the item | The visitor sees the public version; a later edit shows to visitors at once (no review) or after approval (review on); a required field of the app blocks the publication | manual |

| PA-23 | A product with `[fonts]` and `[theme.light]` / `[theme.dark]` in `brand.toml`: open the sign-in page and the Home in light and dark mode | The headings use the display font, code the mono font; the shell follows the palette of the product in both modes; a palette with a pair under 4.5:1 stops the start | manual |
| PA-24 | In the Home click a card | A panel opens on the right over the list, as wide as the filter panel, with every metadata field and the map of the area; its header has Open and, for your own items, Publish on the home or Remove from the home | manual |
| PA-25 | As a visitor reload the Home many times in a minute (more than `visitor_rate_per_minute`) | The catalog answers 429 with `Retry-After` and the shell shows an error; a signed-in person is never limited; the same request with `If-None-Match` of the last answer is 304 | manual |
| PA-26 | Tenant settings › Sharing › Service keys: make a key with a webhook address, copy the secret; call `GET /api/feed/<tenant>/items` and `/changes?cursor=<n>` with `Authorization: Bearer <secret>`; publish, edit the sheet, withdraw and delete an item; revoke the key | The feed lists what a visitor sees (never the owner), the changes after the cursor show an upsert for the edits and a tombstone for the withdrawn or deleted item (the deleted one within a minute); the webhook gets one signed POST per change (`X-Mosaikit-Signature`), retried while it fails; the revoked key is refused | manual |
| PA-27 | Open the metadata of an item, press «Draw area» | The map shows the tiles of the product (`[map] tiles` of `brand.toml`; OpenStreetMap without it) with the credit of the source, and no image is blocked by the content-security policy | manual |
| PA-28 | Share a folder with the choice «This level only», then «This folder and the folders below it»; upload a file into it; open its card on the Home as a visitor | The visitor sees the files of the level (and, with the tree, those of the subfolders); the upload and a move or copy into the folder say that the item becomes public; the details panel lists the files with a link each and «Download as ZIP» (up to 100 MB and 500 files for a visitor) | manual + e2e (`51-public-folder`) |
| PA-34 | Start a product whose `brand.toml` has `[pages] home = "pages/home.json"` (and `pages/home.it.json`), create a tenant, open its Home; then publish a page of your own; then break the file (an unknown block) and restart | A new tenant shows the default Home (the Italian variant for Italian people); after the Tenant Manager publishes a page, that page replaces it; the broken file stops the start and names the file | manual + kernel test (`brand::default_pages_are_loaded_cleaned_and_checked`) |
| PA-35 | An app declares `[[resources.links]]` (with a `condition` command) and its `can_publish` refuses with `link`; open the details panel of an item that is incomplete, then complete it and publish | The panel shows the app's link under «Edit metadata» only for people who can edit and only while the condition answers true; clicking opens the item in that page of the app; publishing the incomplete item shows the translated sentence with the issues as the app wrote them and a button with the app's label that opens the same page; a person who cannot edit sees no button | manual + unit tests (`links_in_the_details_panel`, `the_link_of_a_refusal_is_checked`, `setpublic.test.ts`) |
| PA-36 | In Tenant settings › Identity and appearance › Pages type `http://example.org` in a button address and in a card address, an empty label, a title of 130 characters; then, for a product with `[pages]` and a tenant with no page of its own, open the Pages section | Each wrong field turns red with its reason, the block is marked, a list says «Button 1 › Address: Must start with https://…», Save and Publish are disabled until fixed; with the default, the editor and the preview show the product page with a note, Save is enabled, and nothing is stored before saving | manual + unit tests (`pagecheck.test.ts`, `tenant_pages::tests`) |
| PA-37 | In Pages, drag «Banner» from the palette onto the preview, drag a block of the list above another, click a block in the preview, change its text in the settings; then pick the template «Institutional» (confirm the replacement) and drag the fixed part (catalog / sign-in form) above some blocks; set «Introduction of the product» to Hide; publish | A line shows where the component lands; the block is selected (outline in the preview, its fields in the panel on the right on a wide screen, under its row on a narrow one); the page published shows the blocks above and below the fixed part, without the introduction of the product; with 390 px of width every panel is reachable (they stack) | manual + unit tests (`pagedrag.test.ts`, `pagecheck.test.ts`, `tenant_pages::tests`) |
| PA-38 | In System › Top bar choose each template (Complete, Search first, International, Quiet, Minimal, Focus), then change one switch and save | Each template shows a small preview of its bar and sets the five switches; the one in use is marked; after saving every tenant sees that bar | manual |
| PA-39 | In any page with sections (Tenant settings) press the button left of the section title in the header, reload, press it again | The list of sections folds and the content takes the whole width; the choice is kept; on a phone the section selector stays | manual |
| PA-40 | In Tenant settings › Identity and appearance › Top bar click each ready-made pattern (Mosaic, Waves, Dots, Diagonal, Glow, Bars), then «Plain colour» | The bar shows the pattern over its colour with its texts readable; «Plain colour» takes the image off; a pattern that would be too bright for a very light bar is refused with the contrast message | manual |
| PA-41 | Tenant settings › Identity and appearance › Pages: «Add a page…», give it a name, add a heading, publish; open the Home | The Home shows a row of pills above the banner: «Home» (marked) and the new page; before any page is published there is no row; the pill opens the page, where its own pill is marked and «Home» leads back | e2e `53-tenant-pages.spec.ts` |
| PA-42 | Remove the page (button «Remove the page», confirm) or take it down | The pill is gone from the Home; when no page is left the row disappears | manual |
| PA-43 | In the sidebar, with items of your own in some apps, then as a visitor | Each app shows a badge with the number of your items (trash left out); a visitor sees the number of items published in each app; the groups show no number | manual |
| PA-44 | On the Home select an item of an app that declares «Open» (Maps, Dashboard, Sites), then one that does not | «Open» is the first entry of the details panel, also for a visitor, and opens the item in its app; «Go to the item» leads to the page of the app where the item is; the header of the panel has the height of the other two | manual |
| PA-45 | On the Home, with no app chosen, open the panel «Metadata»; then choose an app whose `[[metadata]]` fields have `filter = true` | «Metadata» (keywords, licence, language, created, updated) lists values with counts; the app adds its own panels named by `group`; panels start closed, fold and unfold and remember it after a reload; a visitor sees them over the public items and the published sheet only | manual |
| PA-46 | With two or more organizations, open the address of the server (`/`) | The landing page of the default theme appears, describing Mosaikit, with the organization picker; with one organization `/` leads to it; light and dark theme and English/Italian follow the buttons | manual |
| PA-47 | A command of a plugin calls `ctx.set_metadata` for an item with a `[[metadata]]` field | After the command, the sheet of the item shows the new values and keeps the others; the Home filters offer the values; a wrong value is refused as in the sheet | manual |
| PA-29 | Publish an item; open `/t/<tenant>/i/<id>`, `/t/<tenant>/sitemap.xml` and `/t/<tenant>/robots.txt` without signing in; turn public access off and open them again | The page shows the title and the public sheet, with a canonical address, Open Graph and JSON-LD, and a link into the app; the sitemap lists only public items; with public access off (or for an item that is not public) every answer is 404 and robots.txt disallows everything; `/t/<tenant>` leads to the Home | manual + server test |
| PA-30 | Tenant settings › Sharing › Registration: choose «By request» (then «Open») with an email domain; on the sign-in page press «Create an account», fill the form, open the link in the email | Open: after the confirmation the person chooses a password and signs in; by request: after the confirmation they wait, a Tenant Manager sees the request in Settings and approves or refuses it, and the person gets an email with the link or the refusal; an address outside the domains is refused; asking many times from one address is limited | manual + e2e (`52-registration`) |
| PA-31 | An app with `[[resource_provider]]` is installed; in a page that calls `msk.pickResource` choose a kind, search and choose a thing; save the reference with `msk.setRefs` and open «where is it used» (`msk.usedBy`) as another person | The picker lists what the app answers to `resource.list` with the rights of the person; the reference is stored; the other person sees the item that uses it only if they can see the item | manual + server test |
| PA-32 | Tenant settings › Identity and appearance › Pages: add a heading, a text and a button to the sign-in page, choose a background, save the draft, publish; do the same for the Home; take them down | The preview follows the blocks; an address that is not https, mailto or `#/` is refused; a draft is not public; after publishing the sign-in page and the Home show the blocks in the language of the person (the page for all languages when there is none for it); taking it down removes them | manual + e2e (`53-tenant-pages`) |
| PA-33 | Publish a folder that contains an index.html and open it as a visitor on the Home | The details panel says the folder is a website and to share it with a public link; a folder without index.html does not | manual + e2e (`51-public-folder`) |
