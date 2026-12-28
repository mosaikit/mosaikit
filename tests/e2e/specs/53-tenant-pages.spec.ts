import { expect, test } from '@playwright/test'
import { PASSWORD, fresh, login } from './support'

// Pages of the tenant (docs/manual-tests.md, PA-32; docs/architecture.md "Pages of the tenant"): the Tenant Manager composes the
// sign-in page and the pages they add (each with a pill on the Home) with blocks, previews a draft, publishes it, and people and visitors see it; a draft is never public.

test.describe.serial('Pages of the tenant', () => {
  test('compose, preview, publish and take down the sign-in page and a page of its own', async ({ browser }) => {
    test.setTimeout(180_000)
    const m = await (await browser.newContext({ viewport: { width: 1400, height: 1000 } })).newPage()
    await login(m, 'Alfa', 'manager', PASSWORD)
    await m.goto('./#/t/alfa/settings/pages')
    const ed = m.getByTestId('page-editor')
    await expect(ed).toBeVisible()

    // a heading and a text, with the preview following
    await ed.getByTestId('palette-heading').click()
    await ed.getByTestId('block-text').first().fill('Welcome to Alfa e2e')
    await ed.getByTestId('palette-text').click()
    await ed.getByTestId('block-text').nth(1).fill('Services of the city')
    await ed.getByTestId('palette-button').click()
    await ed.getByTestId('block-label').fill('Open data')
    await ed.getByTestId('block-href').fill('javascript:alert(1)')
    await expect(ed.getByTestId('page-preview')).toContainText('Welcome to Alfa e2e')
    // an address that runs a script is refused by the server
    await ed.getByTestId('page-save').click()
    await expect(m.getByText(/invalid request|address must be/i).first()).toBeVisible()
    await ed.getByTestId('block-href').fill('https://example.org/data')
    await ed.getByTestId('page-background').selectOption('soft')
    await ed.getByTestId('page-save').click()
    await expect(ed.getByTestId('page-state')).toContainText('Draft saved, not published')

    // the draft is not public
    const v = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    await fresh(v, '#/login/alfa')
    await expect(v.getByLabel('Username')).toBeVisible()
    await expect(v.getByTestId('tenant-page-login')).toHaveCount(0)

    // published: the visitor sees it on the sign-in page
    await ed.getByTestId('page-publish').click()
    await expect(ed.getByTestId('page-state')).toContainText('Published')
    const v2 = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    await fresh(v2, '#/login/alfa')
    await expect(v2.getByTestId('tenant-page-login')).toContainText('Welcome to Alfa e2e')
    await expect(v2.getByTestId('tenant-page-login').getByRole('link', { name: 'Open data' })).toHaveAttribute('href', 'https://example.org/data')

    // a page of its own: the Home stays the one of the product, a pill on the Home leads to the new page
    await m.goto('./#/t/alfa')
    await expect(m.getByTestId('page-pills')).toHaveCount(0)
    await m.goto('./#/t/alfa/settings/pages')
    await ed.getByTestId('page-select').selectOption('__new')
    await ed.getByTestId('page-new-title').fill('News e2e')
    await ed.getByTestId('page-new-create').click()
    await ed.getByTestId('palette-heading').click()
    await ed.getByTestId('block-text').first().fill('News of the week e2e')
    await ed.getByTestId('page-publish').click()
    await expect(ed.getByTestId('page-state')).toContainText('Published')
    await m.goto('./#/t/alfa')
    await expect(m.getByTestId('pill-home')).toHaveAttribute('aria-current', 'page')
    await m.getByTestId('pill-x-news-e2e').click()
    await expect(m.getByTestId('tenant-page-custom')).toContainText('News of the week e2e')
    await expect(m.getByTestId('pill-x-news-e2e')).toHaveAttribute('aria-current', 'page')
    await m.getByTestId('pill-home').click()
    await expect(m.getByTestId('catalog-home')).toBeVisible()

    // taken down: gone from the sign-in page
    await m.goto('./#/t/alfa/settings/pages')
    await m.getByTestId('page-editor').getByTestId('page-unpublish').click()
    await fresh(v, '#/login/alfa')
    await expect(v.getByLabel('Username')).toBeVisible()
    await expect(v.getByTestId('tenant-page-login')).toHaveCount(0)
    // and the page of its own: its pill is gone from the Home
    await m.goto('./#/t/alfa/settings/pages')
    await m.getByTestId('page-select').selectOption('x-news-e2e')
    await m.getByTestId('page-unpublish').click()
    await m.goto('./#/t/alfa')
    await expect(m.getByTestId('page-pills')).toHaveCount(0)
  })
})
