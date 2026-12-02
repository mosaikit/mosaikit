# Monetization plan

Status: proposal, decisions agreed with the maintainer on 2026-12-02. Nothing is implemented.
Principle: the kernel gets three generic building blocks (entitlements, credits, signed inbound
hooks) plus a buyer identity; everything commercial (Stripe, plans, shop, invoices) lives in plugins.
The kernel knows no distribution and no payment provider.

## 1. Requirements

1. **Shop**: public catalogue (items, prices) and a private side to sell and buy; buyer registration,
   orders, payments with Stripe, invoicing, refunds and credit notes.
2. **Paid use**:
   2.1 resources created through plugins (e.g. a map) sold by their creator, one-off or time-limited
   (also subscription);
   2.2 plugins published by the Administrator, paid by the tenant that uses them;
   2.3 metered use (quotas, analysis processes).
3. **Tenant plans**: quotas, duration, premium plugins, monthly credits for metered processes.

## 2. Decisions

| Topic | Decision |
|---|---|
| Gateway | Stripe only; test-mode account available; no gateway abstraction yet |
| Card data | Never touched: Stripe Checkout (hosted), PCI SAQ-A |
| Buyer | `buyer` principal in the kernel: verified email, magic link, no password; guest checkout; optional upgrade to user |
| Price kinds | `one_time`, `subscription`, `time_pass` (all produce an entitlement with an end date) |
| Marketplace money | Stripe Connect Express, separate charges and transfers: creator, host tenant, platform |
| Revenue rules | `revenue_rules`: platform default, tenant, plugin, resource (most specific wins); frozen on the order |
| Who sets what | Administrator: platform share and cap. Tenant Manager: tenant share within the cap (may be 0). Creator: price and kind |
| First marketplace sellers | Only businesses with VAT number (and the tenants themselves); private individuals later |
| Credits | Two buckets: plan credits (expire at period end) and top-ups (valid 12 months); consume the earliest expiry first; hard stop when empty |
| Metering | Plugin manifest declares meters (unit: seconds, MB, rows, tokens); Administrator price list per resource: `cost = base + units x rate`; reserve, then commit the real use |
| Plan price | Per tenant, N seats included (`people` quota), extra seats as per-user add-on |
| Plugin price | `pricing.model = tenant | per_seat | per_user`; seats = people holding `use` on the plugin; `per_user`: each person buys their own licence, pays with their own card (the person is the Stripe customer, the invoice and refunds are theirs) |
| Two things for sale | An **app** (plugin) is sold to a tenant or a user and needs no viewer: the gate is the entitlement on the plugin. A **resource** is sold to anyone; only a buyer who is not a member of the tenant needs a public viewer (`public_view`) to open it; a member opens it in the app itself |
| Upgrade / downgrade | Upgrade at once with proration (Stripe); downgrade at the end of the period |
| Trial | Stripe trial, one per tenant, no card at first, reduced credits; then grace, then read only |
| Expiry | `active`, then `grace` (read only), then `expired`; data is never deleted |
| Currency | Each price has its own currency; base EUR; no automatic conversion |
| VAT | Stripe Tax; reverse charge B2B with VIES check; fiscal setup to be reviewed with an accountant |
| Distributions | A plan has a `catalog` field so a distribution can have its own price list |

## 3. Kernel extensions

- **K1 Entitlements** (`core.entitlements`): subject (tenant, user or buyer), object (plugin, resource,
  quota pack), `valid_from`/`valid_to`, source (plan, purchase, manual). A plugin marked `paid` is
  usable only with a valid entitlement (extends section 8.8). A paid resource opens only to subjects
  holding a valid entitlement.
- **K2 Credits** (`core.credit_ledger`): append-only (`grant`, `reserve`, `commit`, `release`,
  `refund`, `expire`); the balance is derived, never a drifting counter. Host ops `credits.reserve`,
  `credits.commit`, `credits.release`, all with an `idempotency_key`. `SELECT ... FOR UPDATE` on the
  tenant balance against concurrency.
- **K3 Signed inbound hooks**: `[[webhooks]]` in the manifest, route `POST /api/hooks/{plugin}/{name}`.
  The host verifies the HMAC signature (platform secret), the timestamp (anti replay) and dedups the
  event id; then runs a command of the plugin in a write transaction with a system identity.
- **K4 Buyer identity**: `core.buyers` (email verified, tenant scope), magic-link sign-in, a limited
  session (see section 5).

## 4. Plugins (mosaikit-plugins)

- `billing`: price list, plans, subscriptions, trials, top-ups, orders, refunds; Stripe adapter
  (Checkout, Customer Portal, Connect); writes entitlements and credits through K1/K2; consumes K3.
- `shop`: public catalogue, cart in the browser, checkout through Stripe Checkout, orders, customers.
- `marketplace`: a creator publishes a resource with a price (kind and revenue rules applied).
- `invoicing`: numbering, PDF, FatturaPA XML, credit notes (see section 6).
Each plugin ships `CARD.md`, the site card and screenshots.

## 5. The buyer after the purchase

- **Orders and status**: the buyer receives an email with a magic link. It opens the **buyer portal**
  (page of the untrusted origin, session of kind `buyer`): orders and their state (paid, refunded,
  expired), receipts and invoices, active entitlements with their end date, a button to the Stripe
  Customer Portal (cancel or change a subscription, payment method), and the purchased resources.
  No password: a new link by email at any time.
- **Using what was bought**: yes, the buyer enters, but only the buyer portal and the resources of
  their entitlements, never the tenant shell (no navigation, no other items). The check is the
  entitlement, on every call, like a public link.
- **Release 1 scope**: read-only use through the public viewer of the plugin (a map, a document, a
  download). Interactive services that write or consume credits for a buyer need a buyer context for
  commands (today public commands are read only and have no user); it is a later phase and a kernel
  decision of its own.

## 6. Electronic invoicing, at no cost

No paid provider in the first release.
1. **Release 1**: the plugin builds a valid FatturaPA XML (checked against the official schema),
   a PDF copy and the credit-note XML. The seller downloads them and sends them to SDI with the free
   web service or app of the Agenzia delle Entrate, or hands them to their accountant. Nothing to pay.
2. **Later (optional, per seller)**: `InvoiceProvider` driver that sends through the API of a provider;
   the cost is the seller's own account, never the platform's. Candidates to check (prices and limits
   not verified): Fatture in Cloud, Aruba, Invoicetronic.
3. **Later (optional)**: own SDI channel (accreditation is free, but needs a public web service,
   certificates and operations).
Non-Italian sellers: PDF only. Extra-EU buyers: invoice with the foreign recipient code.
The numbering has no gaps, an issued invoice is immutable, a correction is a credit note, and
invoices are kept 10 years outside the lifecycle of the tenant.

## 7. Phases

| Phase | Content | Checks |
|---|---|---|
| M1 | K2 credits + K1 entitlements: tables, API, host ops, quota check reads the plan | unit, concurrency (reserve/commit), `P<n>` manual checks |
| M2 | K3 hooks + `billing` with Stripe test mode: plans, subscriptions, trial, proration, grace and expiry | recorded Stripe events replayed in e2e; dedup and replay refused |
| M3 | Premium plugins (`paid`, per tenant and per seat) + metering and top-ups | a paid plugin is off without entitlement; credits consumed by a run |
| M4 | K4 buyer + portal + `shop` (guest checkout, orders, refunds) | buyer sees only own orders and entitled resources |
| M5 | `marketplace` + Connect + `revenue_rules` | split of one order into 3 transfers; refund reverses them |
| M6 | `invoicing` (XML, PDF, credit notes) | XML validates against the schema; numbering without gaps |
| M7 | Interactive services for buyers (buyer context for commands), optional invoice provider driver | decided after M4 |

Commit at the end of each phase once its checks pass. Each phase also adds `docs/manual-tests.md`
checks and their Playwright twins.

## 8. Details to keep in view

- **Stripe**: Stripe is the truth for the payment state, Mosaikit for the rights. Events to handle:
  `checkout.session.completed`, `invoice.paid`, `invoice.payment_failed`,
  `customer.subscription.updated|deleted`, `charge.refunded`, `charge.dispute.*`. Amounts in integer
  minor units. Test and live keys never mixed.
- **Refund**: full or partial; the entitlement is revoked at once or at the end of the period (a
  per-product choice); credits already consumed are not returned; transfers are reversed.
- **Security**: webhook signature, replay, idempotency; rate limit and captcha on the public
  checkout; magic links are single use, short lived, stored hashed.
- **Multi-tenant**: RLS on every table; the customers of one seller never reach another tenant.
- **GDPR**: buyer data versus the duty to keep fiscal records: anonymise personal fields after the
  retention need ends, keep the invoice.
- **Legal**: terms of sale, right of withdrawal (B2C), receipts. To be reviewed by a lawyer.
- **KPIs and log**: revenue, MRR, churn, credits consumed; every money event is in the audit log.
