# Mosaikit — Guide for the people who work in a tenant

This guide is for everybody who signs in to a tenant to work with its apps. What the Tenant Manager and the
Administrator do is in [tenant-manager.md](tenant-manager.md) and [administrator.md](administrator.md).

Labels are those of the English interface; the Italian one has the same places.

## Signing in

1. Open the address of Mosaikit.
2. In **Tenant**, choose your tenant (it is already chosen when there is only one, or when the address
   ends with `#/login/<tenant>`).
3. Then, depending on the tenant:
   - **Username** and **Password**, then **Sign in**. **Remember me on this device** keeps you signed in
     for some days (the Administrator decides how many; the option may be missing).
   - or **Sign in with …** (the identity provider of your organisation): the password is asked there,
     never by Mosaikit. You come back signed in.
4. Too many wrong passwords lock the sign-in of that account for some minutes.

**Guest in other tenants.** You always sign in to your *home* tenant. If you were invited to other
tenants, switch from the name of the tenant at the top left: switching does not ask you to sign in again.

**Forgot the password.** On the sign-in page choose your tenant and click **Forgot your password?**: type
your username or your email address and **Send the link**. If an account with those details exists, a message
goes to its email address with a link to choose a new password; the link works once, for 48 hours, and a
newer request cancels the older links. The page answers the same whatever you type (it never tells whether an
account exists). If the installation cannot send email the page says so: ask the Tenant Manager of your home
tenant for a link instead. People who sign in through an identity provider have no password in Mosaikit:
the page of their tenant points to the provider's own recovery.

**Language and mode** can be chosen already on the sign-in page (top right). English and Italian are built in:
the sign-in page, the shell and every official app are available in both. Other languages (Spanish, French,
Portuguese, Dutch, Russian, Chinese, Arabic) appear in the menu when the Administrator has installed their
language plugin.

## The shell

| Where | What |
|---|---|
| **Sidebar** (left) | **Overview** (the Home) and the apps you can use. The button at the top of the bar opens or closes it (only icons, or icons and names). |
| **Tenant** (top left) | The tenant you are in; with more than one, a menu to switch (**Home tenant**, **Guest in**). |
| **Search** (top centre) | Pages, apps and the items you can see. Also with `Ctrl K` or `/`. |
| **Language**, **Mode** | The language of the interface (English and Italian, plus the languages the Administrator installed); light, dark or automatic mode and **High contrast**. |
| **Assistant** (sparkles icon) | Opens the AI assistant in a panel on the right (see *AI assistant*). It is there only when the assistant is set up for your tenant. |
| **Help** (?) | **Guided tour of this page**, **Guide of Mosaikit**, **About Mosaikit …** (with the version), **Keyboard shortcuts**. A dot on the button means a tour of this page is waiting for you. |
| **Bell** | Your notifications (see below). |
| **Person menu** (your name) | **Account**, **Notifications**, **Access requests**, **Trash**, **Sign out**. |

The arrangement of these parts depends on the **layout** the Administrator or your Tenant Manager chose
(rail of icons, sidebar, grid of apps, areas or tabs); the parts and the keyboard order are the same. The
first Tab stop of every page is **Skip to the content**. An app with several pages shows them under its
name in the navigation: open the arrow next to it. On a phone the menu button opens a drawer (or a grid of
apps and pages) with all of them.

Some of these may be missing: the Administrator decides what the top bar shows. When **Help** is not in
the bar, its items are in the person menu.

**When the server does not answer** (an update, a restart) the page says *The server is not responding.
Trying again…* and comes back by itself.

## Home

The **Home** is the first page of the sidebar (its entry is called **Overview**). It is drawn for you, not for the
whole tenant:

- A band with a greeting (*Good morning*, *Good afternoon* or *Good evening*, and your name), the line *Here is
  your week in <tenant>.* and two buttons: **Open <first app>** and **All notifications**.
- Four cards: **Your items** (with the space they use and a small chart of your activity in the last 7 days),
  **Unread notifications** (a click opens them), **Shared by me** and **Shared with me** (with **My active public
  links** and their views).
- **Pick up where you left off**: the items you created or changed last. **My week**: the next seven days, today
  first, with the number of items due on each day (items already late are counted apart); with nothing due it
  says *Nothing due this week*. **For you**: your latest notifications, with **All notifications**. **My recent
  activity**: your latest actions.
- **Your apps**: a shortcut to each app of the tenant, with the number of your items in it.
- **Shared by me** lists what you shared, with whom and how many public links. **Revoke all** removes every
  share and public link of an item (you keep the item).

## Apps and items

Each app opens in the shell (Notes, Tasks, Contacts, Files, Maps, Static sites… depending on the tenant).
**Static sites** shows its sites as **cards** (default, with a thumbnail) or as a **list** (buttons at the
right of the toolbar). A site is a **zip archive**; its thumbnail can be uploaded by you, otherwise it shows
a placeholder. A link to an outside site is made in **Bookmarks**: a bookmark opens in a new tab or inside
Mosaikit, in a frame of the content area, as you choose for each one; a site that forbids being framed
(X-Frame-Options or a CSP `frame-ancestors`) is detected at every open and opens in a new tab. When you save a
bookmark, the title and the picture of the site (`og:image`, else its first image) fill what you left empty.
Sites made by web address with an earlier version stay in **Static sites**, open in a new tab, and a banner
offers to download them in the import format of Bookmarks.
What you may do in an app depends on your **permission profile**: some people may only read, some may also
create, delete or share. When something is not allowed, the app says so.

Some items have extra fields, buttons or tabs added by an **extension** (for instance *Note review* adds
*Reviewed*, *Mark as reviewed* and a **Review** tab to the notes).

When a quota of the tenant is used up, the apps refuse new items or files and say so; nothing is deleted.

## Sharing an item

Open the item in its app and choose **Share**.

1. **People and groups of the tenant**: search a person or a group, choose the **Level** and **Share**.
   - **View**: sees the content.
   - **Edit**: edits the content.
   - **Manage**: shares, moves, deletes.
2. **Shared with** lists who has access; change the level or **Revoke**.
3. **Public link (read only)**: a link anybody can open without signing in. The link is a **Permanent link** by default (it never expires); turn that off to choose the **Expiry (days)**
   (the field says *at most N* when the Tenant Manager set a maximum length), and an optional
   **Password**, then **Create link**. *The link is shown only now*: copy it at once. The list
   **Public links** shows when each one was created, when it expires and its views; **Revoke** closes it.
   If the tenant turned public links off, the dialog says so.
4. **Ownership**: give the item to another person (**Transfer**).

People outside the tenant must first be invited by the Tenant Manager.

The person you share with gets a notification with a link to the item.

## Review of publications

If the Tenant Managers turned on **Review publications before they go on the Home** (Tenant settings › Sharing), switching on **Anyone, listed in the Home** does not publish the item at once: it **asks a reviewer**. The item stays private and its share dialog shows **Requested**; **Take back the request** cancels it.

- A reviewer finds the requests in **Reviews** (the entry shows how many wait). Each one says what it is, who asked and what becomes public. **Approve** puts the item on the Home; **Refuse** needs a reason, which the author reads in the share dialog and may fix before asking again.
- Tenant Managers always review. They may add people and groups as reviewers, and choose whether the author may decide their own request (by default another reviewer must).
- An approved item that is changed afterwards stays public, and a new request marked **Changed since it was approved** waits for a reviewer.
- **Decided** lists everything decided, with who, when and why. Tenant Managers also see **All published**, where an item can be removed as an exception. A person who is not a reviewer sees **My requests** only.

## Metadata sheet

Every item has a **metadata sheet**: description, keywords, licence, contact, dates, language and the area it covers, plus the fields its app adds. Open **Metadata** in the menu of the item on the Home to fill it in. Visitors of the Home read the **public version**, which is copied when the item is published or a change of it is approved: what you are still writing is not shown. If the app marks a field as required, the item cannot be published until it is filled.

## Asking for access to an item

If you open the address of an item you cannot see, the page says **You cannot see this item**.

1. Choose **View** or **Edit** under **Access**, write a **Message (optional)**.
2. **Send the request**.

The owner, or a Tenant Manager, decides; you get a notification with the answer. When it is approved the
same address opens the item.

If you own items, the requests of other people arrive in the bell; person menu › **Access requests** opens
**Requests to see or edit your items**: **Approve** or **Refuse**.

## Notifications

The bell shows a number when something new arrives (invitations, shares, access requests, alerts, messages
of the apps), without reloading the page.

- In the panel: **Accept** / **Decline** an invitation, **Mark all as read**, the gear (preferences) and
  **See all**.
- **See all** opens the **Notifications** page: **All** / **Unread**, **Kind**, **Period**, search; select
  rows to **Mark as read**, **Mark as unread** or **Delete**.

Which notifications also arrive **by email** is chosen in **Account › Notifications**.

## Trash

What you delete goes to the **Trash** (person menu), not away at once.

- It stays there for a number of days (30 unless the Administrator changed it), then it is deleted for good.
- While it is in the trash nobody sees it and its public links do not work.
- **Restore** brings it back with its shares, public links and files.
- **Delete for good** and **Empty the trash** cannot be undone.
- You see what you own or deleted; the Tenant Manager sees the whole trash of the tenant.

Items in the trash still count in the quotas of the tenant until they are deleted for good.

## Account

Person menu › **Account**. Sections:

| Section | What you find |
|---|---|
| **Profile** | Your **Picture** (SVG, PNG or WebP, at most 512 KB: the people of your tenants see it) and your **Display name**, which you change yourself; username and home tenant. The email is changed by the Tenant Manager of your home tenant (an Administrator changes their own from here: **Email › Change email**, with the current password and, if on, a code of the authenticator app). In a tenant that signs in through an identity provider the name comes from the provider. |
| **Sign-in and security** | **Change password** (current, new, repeat; the rule of the tenant is shown under the field). Changing it closes your other sessions. In a tenant that signs in through an identity provider there is no password here: it is managed by the provider. |
| **Notifications** | **What I receive**: for each kind, in the app and by **Email** (**Never**, **At once**, **One summary a day**); your **Email address**. |
| **Appearance and language** | **Mode** (**Light**, **Dark**, **Automatic (like the system)**), **High contrast**, **Language** (English, Italian and the languages the Administrator installed), **Sidebar** (**Open at start**) and **Apps in the sidebar** (the ones turned off stay in Home and in the search). The theme is chosen by whoever manages the tenant. |
| **My tenants** | Your home tenant and the tenants where you are a guest, with your role; **Open** one. |
| **Usage** | **Your items** and the space you use; **What is left in the tenant** when the tenant has quotas. |
| **Keys** | Your personal keys of the outside services the installed plugins use (each says which plugins use it): they apply only to you, and after saving only the last four characters show. |

Your preferences follow you on every device.

## Filling in forms

In every form of the shell a field that must be filled has an asterisk (\*) after its name, and the form says
*Fields marked with \* are required.* No error is shown while you are still typing: the red text under a field
(*This field is required*, a wrong email address, a password that is too short, *The two passwords are not the
same*) appears when you leave the field or, at the latest, after the first attempt to send, and the cursor goes
to the first field to correct. Where a person chooses a password for somebody else (a new account, a new password)
a bar below the field shows its **Password strength** (**Weak**, **Fair**, **Good**, **Strong**) as you type; it is a
hint, the rule of the tenant (minimum length) is what counts.

## Search

Press `Ctrl K` or `/` (or click the search box) and type.

- The results are grouped: **All**, **Pages**, **Apps** and one pill per app with the number of results.
- Items are found by their title and by the text of their fields, also by the beginning of a word.
- You only find what you can see: items not shared with you, items in the trash and apps turned off do not
  appear.
- Arrows to move, `Enter` to open, `Esc` to close. With the field empty: **Recent searches**.

## AI assistant

A chat in which you ask in plain words about your data and about Mosaikit, and ask for things to be prepared. It is
the **AI Assistant** app (**Work** group of the sidebar) and the sparkles icon in the top bar, which opens it in a
panel on the right of any page. The icon is there only when the app is on in your tenant and the Administrator has
chosen a language model; until then the app says *The assistant is not set up*.

- **Open and close**: the sparkles icon (**Open the assistant**), or **Close the assistant** / `Esc`. A chat in
  progress is kept while the panel is closed; the panel closes when you open another tenant.
- **Ask**: write in the box at the bottom or pick one of the suggestions of an empty chat (*How is my tenant doing?*,
  *Which apps are on in my tenant?*…). `Enter` sends, `Shift` `Enter` starts a new line, the box grows to about eight
  lines. The answer appears word by word; **Stop** interrupts it.
- **Steps**: when the assistant looks something up it shows a line *Used: <app> › <what>*; **Details** shows what it
  asked and what it got.
- **Changes are only proposed.** To create or change an item the assistant shows a **Proposed change**: the app, what it
  does and the values in words. Nothing happens until you press **Review and run**: the platform then shows the same
  values in its own dialog, **Confirm** runs it and cancelling runs nothing; **Dismiss** drops the proposal.
- **It sees only what you see.** Every question runs with your own rights: items not shared with you are never found
  and you cannot make it do what you cannot do. The figures of the whole tenant (KPIs) are for Tenant Managers; to
  anybody else the assistant says it cannot.
- **Chats**: **New chat** starts one; **Chats** lists the saved ones, newest first, to open, **Rename** or **Delete**
  (after a confirmation). A chat is saved after the first answer and is private to you.
- **Files**: **Attach files** (+), drag a file onto the box or paste an image. Images, PDFs and text files, at most four
  per message (5 MB for an image, 10 MB for a PDF, 200 KB for a text file); the model needs to see images to describe one.
- **Dictation**: the microphone (**Speak**) turns your voice into text and sends it when you stop talking. It works in
  Chrome and Edge, on https or on localhost; the browser sends the audio to its own speech service, and the button is
  hidden when the browser has none. If the microphone is refused, a message says how to allow it for the site.
- **Model**: when more than one model is allowed, a chooser sits next to the send button; your choice is remembered in
  this browser. Everybody can use the default and the models the Administrator allowed (Tenant Managers, all of the provider).
- **Limit**: each person has a number of requests per hour; when it is reached the assistant says so and works again
  later.
- **Outside AI clients**: **Tokens and settings** (in the assistant) lets you make a personal token to use the same
  tools from an outside client such as Claude Desktop, with your rights only. The token is read-only unless you tick
  **May change data**, is shown once (copy it at once) and can be revoked there with **Revoke**. Details in the guide of
  the Tenant Manager.

## Keyboard shortcuts

Outside the fields where you type (`?` shows the list):

| Keys | Does |
|---|---|
| `Ctrl` `K` or `/` | Search everywhere |
| `?` | Keyboard shortcuts |
| `G` then `H` | Go to the Home |
| `G` then `N` | Go to the notifications |
| `G` then `A` | Go to your account |
| `G` then `T` | Go to the trash |

## Help and About

The **Help** (?) menu has four items:

- **Guided tour of this page**: a tour of the page you are on (not every page has one; then the item is off).
- **Guide of Mosaikit**: these guides inside the app, starting from the one of your role. When the Administrator set an
  address for the guide, that address opens in a new tab instead.
- **About Mosaikit …** (with its version, for example *About Mosaikit 1.4.1*): a dialog with the name of the product and,
  under it, *Version …*; when Mosaikit is the base of another product it says *Version 2.0, based on Mosaikit 1.4.1* and
  shows the licence and the text of that product. Below there is **What is new in version …**: the notes of this
  version, in a scrollable area.
- **Keyboard shortcuts**: the list in the next section.

## Accessibility

- The interface follows WCAG 2.1 AA: it works with the keyboard and with screen readers, and every theme
  is checked for contrast.
- **High contrast** (Account › Appearance and language, or the mode menu in the top bar) darkens texts and
  borders, thickens the focus ring and underlines links, with every theme; the apps follow it too.
- The **Guided tour of this page** (Help) explains the main pages step by step; **Next**, **Back**, **Skip
  the tour**, arrows and `Esc` work.
