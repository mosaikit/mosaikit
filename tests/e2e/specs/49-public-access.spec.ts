import { expect, test } from '@playwright/test'
import { PASSWORD, login, nav } from './support'

// Public access (docs/manual-tests.md, PA-01..05; docs/architecture.md "Public access"): the same Home for a visitor and a
// person, with other content. The Tenant Manager turns public access on, a person publishes a note from the Home, a visitor
// sees only that note, and the Tenant Manager removes it again as an exception.

test.describe.serial('Public access', () => {
  test('publish a note, see it as a visitor, search and filter, remove it', async ({ browser }) => {
    test.setTimeout(240_000)
    const m = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    await login(m, 'Alfa', 'manager', PASSWORD)

    // PA-01: a visitor is refused while public access is off
    const v0 = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    const off = await v0.request.get('./api/t/alfa/context')
    expect(off.status()).toBe(401)
    await v0.context().close()

    // two notes: one to publish, one that stays private
    await m.goto('./#/t/alfa/p/com.mosaikit.notes')
    const frame = m.frameLocator('#main iframe.plugin-frame')
    for (const title of ['Public sample note', 'Private sample note']) {
      await frame.getByRole('button', { name: /New/ }).first().click()
      await frame.locator('[data-key="title"]').fill(title)
      await frame.locator('[data-key="body"]').fill('Written by the e2e test')
      await frame.getByRole('button', { name: 'Save' }).click()
      await expect(frame.locator('.msk-item', { hasText: title })).toBeVisible()
    }

    // the Tenant Manager turns public access on (Tenant settings › Sharing › Public access)
    await m.goto('./#/t/alfa/settings/sharing')
    await expect(m.getByTestId('public-access-switch')).toBeVisible()
    await m.getByTestId('public-access-switch').click()
    await m.getByRole('button', { name: 'Save' }).click()
    await expect(m.getByText('Settings saved').first()).toBeVisible()

    // PA-02: publish from the tile menu of the Home; the person sees the pill only on their own published item
    await m.goto('./#/t/alfa')
    const mine = m.getByTestId('catalog-tile').filter({ hasText: 'Public sample note' }).first()
    await expect(mine).toBeVisible()
    await mine.getByRole('link').first().click()
    await m.getByTestId('details-publish').click()
    await expect(m.getByText('Published on the home').first()).toBeVisible()
    await m.getByTestId('details-close').click()
    await expect(m.getByTestId('catalog-tile').filter({ hasText: 'Private sample note' }).first()).not.toContainText('Public')

    // PA-24: a click on the card opens the details panel on the right, with Open and, for the owner, Remove from the home
    await m.getByTestId('catalog-tile').filter({ hasText: 'Public sample note' }).first().getByRole('link').first().click()
    await expect(m.getByTestId('item-details')).toBeVisible()
    await expect(m.getByTestId('details-open')).toBeVisible()
    await expect(m.getByTestId('details-unpublish')).toBeVisible()
    await m.getByTestId('details-close').click()
    await expect(m.getByTestId('item-details')).toHaveCount(0)
    // a click outside the panel closes it
    await m.getByTestId('catalog-tile').filter({ hasText: 'Public sample note' }).first().getByRole('link').first().click()
    await expect(m.getByTestId('item-details')).toBeVisible()
    await m.getByTestId('catalog-hero').click({ position: { x: 5, y: 5 } })
    await expect(m.getByTestId('item-details')).toHaveCount(0)

    // PA-03: the visitor sees the same Home with the public item only, a Sign in button and no person menu
    const v = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    await v.goto('./#/t/alfa')
    await expect(v.getByTestId('catalog-home')).toBeVisible()
    await expect(v.getByTestId('visitor-banner')).toBeVisible()
    await expect(v.getByTestId('visitor-sign-in')).toBeVisible()
    await expect(v.getByTestId('catalog-tile').filter({ hasText: 'Public sample note' })).toHaveCount(1)
    await expect(v.getByTestId('catalog-tile').filter({ hasText: 'Private sample note' })).toHaveCount(0)
    await expect(v.getByRole('button', { name: /person menu/ })).toHaveCount(0)
    // PA-10: nothing to filter by source, owner or visibility when everything is public
    await v.getByTestId('catalog-filters-toggle').click()
    await expect(v.getByTestId('catalog-filters')).toBeVisible()
    await expect(v.locator('[data-facet="plugin"]')).toBeVisible()
    for (const k of ['source', 'owner', 'visibility']) await expect(v.locator(`[data-facet="${k}"]`)).toHaveCount(0)
    await v.getByTestId('catalog-filters-toggle').click()
    // the server agrees: no write, no management
    const refused = await v.evaluate(async () => {
      const r = await Promise.all([
        fetch('api/t/alfa/overview'),
        fetch('api/t/alfa/manage/public'),
        fetch('api/t/alfa/p/com.mosaikit.notes/r/notes', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '{}' }),
      ])
      return r.map((x) => x.status)
    })
    expect(refused.every((s) => s === 401 || s === 403)).toBe(true)

    // PA-04: search and the filter panel work for the visitor
    // the filters start collapsed
    await expect(v.getByTestId('catalog-filters')).toHaveCount(0)
    await v.getByRole('button', { name: 'Show the filters' }).click()
    await v.getByTestId('catalog-q').fill('Private sample')
    await expect(v.getByText('No item matches the filters.')).toBeVisible()
    await v.getByTestId('catalog-q').fill('Public sample')
    await expect(v.getByTestId('catalog-tile').filter({ hasText: 'Public sample note' })).toHaveCount(1)
    await v.getByRole('button', { name: 'Hide the filters' }).click()
    await expect(v.getByTestId('catalog-filters')).toHaveCount(0)
    await v.getByRole('button', { name: 'Show the filters' }).click()
    await expect(v.getByTestId('catalog-filters')).toBeVisible()

    // PA-08: the apps open to visitors load for them, and offer no way to create (the server refuses writes anyway)
    const open = await v.evaluate(async () => {
      const ctx = await (await fetch('api/t/alfa/context')).json()
      return (ctx.plugins as { id: string }[]).map((x) => x.id)
    })
    expect(open).toContain('com.mosaikit.notes')
    const allowed = ['notes', 'bookmarks', 'snippets', 'tasks', 'maps', 'whiteboard', 'static-site', 'files', 'announcements'].map((x) => `com.mosaikit.${x}`)
    expect(open.every((id: string) => allowed.includes(id))).toBe(true)
    const offering: string[] = []
    for (const id of open) {
      await v.goto(`./#/t/alfa/p/${id}`)
      await expect(v.locator('#main iframe.plugin-frame')).toBeVisible()
      await expect(v.getByTestId('visitor-sign-in')).toBeVisible()
      await v.waitForTimeout(1500)
      const names = await v.locator('#main iframe.plugin-frame').contentFrame().getByRole('button', { name: /^New\b/ }).allInnerTexts()
      if (names.length) offering.push(`${id}: ${names.join(' | ')}`)
    }
    expect(offering).toEqual([])
    await v.goto('./#/t/alfa')

    // PA-05: the Tenant Manager lists the published items and removes one with a reason; the owner keeps the note
    await m.goto('./#/t/alfa/settings/sharing')
    const table = m.getByTestId('published-items')
    await expect(table.getByTestId('published-row').filter({ hasText: 'Public sample note' })).toHaveCount(1)
    await table.getByTestId('published-row').filter({ hasText: 'Public sample note' }).getByTestId('published-remove').click()
    await expect(m.getByTestId('published-confirm')).toBeDisabled()
    await m.getByTestId('published-reason').fill('Contains a personal address')
    await m.getByTestId('published-confirm').click()
    await expect(m.getByText('Removed from the Home. The owner is notified.').first()).toBeVisible()
    await v.reload()
    await expect(v.getByTestId('catalog-tile')).toHaveCount(0)
    await m.goto('./#/t/alfa')
    await expect(m.getByTestId('catalog-tile').filter({ hasText: 'Public sample note' }).first()).toBeVisible()
  })

  // PA-13 / PA-14: with review on, publishing asks a reviewer; approving publishes, refusing needs a reason
  test('publications wait for a reviewer and are decided on the Reviews page', async ({ browser }) => {
    test.setTimeout(300_000)
    const ctx = () => browser.newContext({ viewport: { width: 1280, height: 900 } }).then((c) => c.newPage())
    const m = await ctx()
    await login(m, 'Alfa', 'manager', PASSWORD)
    await nav(m, 'Manage').click()
    await m.getByRole('button', { name: 'New user' }).click()
    const d = m.getByRole('dialog', { name: 'New user' })
    await d.getByLabel('Username').fill('revauthor')
    await d.getByLabel('Display name').fill('Rita Author')
    await d.getByLabel('Email', { exact: true }).fill('revauthor@example.org')
    await d.getByLabel('Initial password').fill(PASSWORD)
    await d.getByLabel('Repeat the password').fill(PASSWORD)
    await d.getByRole('button', { name: 'Create user' }).click()
    await expect(m.getByRole('row', { name: /Rita Author/ })).toBeVisible()

    // the Tenant Manager turns the review on
    await m.goto('./#/t/alfa/settings/sharing')
    await expect(m.getByTestId('review-settings')).toBeVisible()
    await m.getByTestId('review-required-switch').click()
    await m.getByRole('button', { name: 'Save' }).first().click()
    await expect(m.getByText('Settings saved').first()).toBeVisible()

    // the author has two notes and asks to publish both
    const a = await ctx()
    await login(a, 'Alfa', 'revauthor', PASSWORD)
    await a.goto('./#/t/alfa/p/com.mosaikit.notes')
    const frame = a.frameLocator('#main iframe.plugin-frame')
    for (const title of ['Reviewed note one', 'Reviewed note two']) {
      await frame.getByRole('button', { name: /New/ }).first().click()
      await frame.locator('[data-key="title"]').fill(title)
      await frame.locator('[data-key="body"]').fill('Written by the e2e test')
      await frame.getByRole('button', { name: 'Save' }).click()
      await expect(frame.locator('.msk-item', { hasText: title })).toBeVisible()
    }
    await a.goto('./#/t/alfa')
    for (const title of ['Reviewed note one', 'Reviewed note two']) {
      const tile = a.getByTestId('catalog-tile').filter({ hasText: title }).first()
      await expect(tile).toBeVisible()
      await tile.getByRole('link').first().click()
      await a.getByTestId('details-publish').click()
      await expect(a.getByText('Asked for review').first()).toBeVisible()
      await a.getByTestId('details-close').click()
    }

    // a visitor does not see them yet
    const v = await ctx()
    await v.goto('./#/t/alfa')
    await expect(v.getByTestId('catalog-home')).toBeVisible()
    await expect(v.getByTestId('catalog-tile').filter({ hasText: 'Reviewed note' })).toHaveCount(0)

    // the reviewer finds both on the Reviews page; the entry of the icon bar has a count
    await m.goto('./#/t/alfa/reviews')
    await expect(m.getByTestId('reviews-page')).toBeVisible()
    await expect(m.getByTestId('review-row')).toHaveCount(2)
    await expect(m.getByTestId('nav-count').first()).toBeVisible()

    // PA-14: approve the first
    const one = m.getByTestId('review-row').filter({ hasText: 'Reviewed note one' })
    await one.getByTestId('review-approve').click()
    await expect(m.getByTestId('review-row')).toHaveCount(1)
    await v.reload()
    await expect(v.getByTestId('catalog-tile').filter({ hasText: 'Reviewed note one' })).toHaveCount(1)

    // refuse the second: a reason is required
    const two = m.getByTestId('review-row').filter({ hasText: 'Reviewed note two' })
    await two.getByTestId('review-refuse').click()
    await expect(m.getByTestId('review-confirm-refuse')).toBeDisabled()
    await m.getByTestId('review-reason').fill('Not ready to be public')
    await m.getByTestId('review-confirm-refuse').click()
    await expect(m.getByTestId('review-row')).toHaveCount(0)
    await m.getByTestId('reviews-tab-decided').click()
    await expect(m.getByTestId('review-row').filter({ hasText: 'Not ready to be public' })).toHaveCount(1)
    await v.reload()
    await expect(v.getByTestId('catalog-tile').filter({ hasText: 'Reviewed note two' })).toHaveCount(0)

    // the author sees the answer on the share state of the refused item
    const refused = await a.evaluate(async () => {
      const cat = await (await fetch('api/t/alfa/catalog?q=Reviewed%20note%20two')).json()
      const id = cat.items[0].id
      const st = await (await fetch(`api/t/alfa/resources/${id}/public`)).json()
      return st.review
    })
    expect(refused.state).toBe('refused')
    expect(refused.reason).toBe('Not ready to be public')

    // review back off, so the next tests find the Home as before
    await m.goto('./#/t/alfa/settings/sharing')
    await m.getByTestId('review-required-switch').click()
    await m.getByRole('button', { name: 'Save' }).first().click()
    await expect(m.getByText('Settings saved').first()).toBeVisible()
  })

  // PA-08: signing out of a tenant open to visitors goes to its public Home without a flash of the sign-in page
  test('sign out leads to the public Home without showing the sign-in page', async ({ browser }) => {
    const page = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    await login(page, 'Alfa', 'manager', PASSWORD)
    await expect(page.getByRole('button', { name: /person menu/ })).toBeVisible()
    // from here on, record whether the sign-in form is ever drawn
    await page.evaluate(() => {
      const w = window as unknown as { __login: boolean }
      w.__login = false
      new MutationObserver(() => {
        if (document.querySelector('input[type=password]')) w.__login = true
      }).observe(document, { childList: true, subtree: true })
    })
    await page.getByRole('button', { name: /person menu/ }).click()
    await page.getByRole('menuitem', { name: 'Sign out' }).click()
    await expect(page.getByTestId('visitor-sign-in')).toBeVisible()
    await expect(page.getByTestId('catalog-home')).toBeVisible()
    expect(await page.evaluate(() => (window as unknown as { __login: boolean }).__login)).toBe(false)
  })
})
