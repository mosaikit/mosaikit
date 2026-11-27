# Plan: restricted access (one app, one resource)

Requested 2026-11-28. Some projects need a person to see one application only, without the sidebar,
the Home or any other app; sometimes only one resource of it (a Maps app with two maps: map A1 for user 1,
map A2 for user 2).

## Decisions

1. **Two separate things.** The *access scope* is the security part: what the person may reach. The
   *shell mode* is what the shell draws around it. Hiding the sidebar alone protects nothing, so the shell
   mode always follows the scope that the kernel enforces.
2. **Where it is configured.** Settings › Navigation (Identity and appearance) of the Tenant Manager gets
   a second card, «Restricted access»: a table of assignments. One setting, `access.scopes`, per tenant.
3. **Assignment.** `{ id, subject, app, resource?, level? }`.
   - `subject`: a person (`user`) or a group (`group`). The built-in group «All members» stands for a
     whole role. A Tenant Manager is never restricted (no lock-out).
   - `app`: the plugin the person is limited to.
   - `resource` (optional): the person sees only this resource of the app (and what is inside it) and
     lands on its detail, with no list.
   - `level` (with a resource): `read` (default) or `write`, given as a share if the person has none yet.
   - Several matches: an assignment to the person wins over one to a group; among groups the first of the list.
4. **Enforcement in the kernel, not in the UI.**
   - *Only app*: `access::effective_all` keeps the permissions of that app only, so every other app is
     missing from the context and every call to it fails with `missing_permission`.
   - *Only resource*: the caller carries a resource scope. It reuses the scope that the database already
     enforces for run tickets (`Ctx::scope`, `core.level_of`, `core.ctx_levels`): level 0 outside the
     resource and its descendants, whatever the plugin asks.
5. **Shell.** The context carries `scope`. With a scope the shell draws the app (or the resource detail)
   full window: no sidebar, no band with navigation, no Home, no search of other apps. Account, language
   and sign-out stay in a small person menu. Any other route returns to the landing.
6. **Not changed.** Plugins and their API stay as they are; the kernel learns no domain.

## Phases

| Phase | Content | State |
|---|---|---|
| S1 | Kernel: setting `access.scopes` (validation), module `shellscope` (resolve, save checks, grant of the resource), enforcement in `effective_all` and in the caller context, `scope` in the tenant context; kernel tests | done 2026-11-28 |
| S2 | Shell: restricted mode (no sidebar, no Home, redirect, small person menu); unit test of the route guard | done 2026-11-28 |
| S3 | Manager UI: «Restricted access» card in Settings › Navigation (subject, app, resource, level); Italian and Spanish texts | done 2026-11-28 |
| S4 | Tests and docs: e2e spec, manual checks RA-01..RA-04 with Playwright twin, architecture §14.5, changelog | done 2026-11-28 |

## Limits (said in the docs)

- A person limited to an app keeps their personal data pages (Account, Notifications), which are not an app.
- The scope applies to the sessions of the person; public links and API keys have their own limits.
- Plugin iframes served by their own origin keep the permission of the plugin, which the scope cuts as above.
