import { expect, test } from '@playwright/test'
import { PASSWORD, login } from './support'

// Service keys (docs/manual-tests.md, PA-26; docs/architecture.md "Feed and events"): the Tenant Manager makes a key, a machine
// reads the public feed with it, and a revoked key is refused.

test.describe.serial('Service keys', () => {
  test('make a key, read the feed with it, revoke it', async ({ browser }) => {
    test.setTimeout(120_000)
    const m = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    await login(m, 'Alfa', 'manager', PASSWORD)
    await m.goto('./#/t/alfa/settings/sharing')
    // public access on (the feed and the keys belong to it)
    const sw = m.getByTestId('public-access-switch')
    await expect(sw).toBeVisible()
    if ((await sw.getAttribute('aria-checked')) !== 'true') {
      await sw.click()
      await m.getByRole('button', { name: 'Save' }).click()
      await expect(m.getByText('Settings saved').first()).toBeVisible()
    }
    const card = m.getByTestId('service-keys')
    await expect(card).toBeVisible()
    await m.getByTestId('service-key-add').click()
    await m.getByLabel('Name').fill('e2e catalog service')
    await m.getByTestId('service-key-create').click()
    const secret = (await m.getByTestId('service-key-secret').textContent())?.trim() ?? ''
    expect(secret).toMatch(/^msk_svc_/)
    await m.getByRole('button', { name: 'Close' }).first().click()
    await expect(card.getByTestId('service-key-row').filter({ hasText: 'e2e catalog service' })).toBeVisible()

    // a machine reads the feed with the key
    const feed = () => m.request.get('./api/feed/alfa/items', { headers: { Authorization: `Bearer ${secret}` } })
    const ok = await feed()
    expect(ok.status()).toBe(200)
    expect((await ok.json()).enabled).toBe(true)
    // no key: refused
    expect((await m.request.get('./api/feed/alfa/items')).status()).toBe(401)

    // revoked: refused
    await card.getByTestId('service-key-row').filter({ hasText: 'e2e catalog service' }).getByTestId('service-key-revoke').click()
    await m.getByRole('alertdialog').getByRole('button', { name: 'Confirm' }).click()
    await expect(card.getByTestId('service-key-row').filter({ hasText: 'e2e catalog service' })).toHaveCount(0)
    expect((await feed()).status()).toBe(401)
  })
})
