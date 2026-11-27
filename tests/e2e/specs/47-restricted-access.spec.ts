import { expect, test } from '@playwright/test'
import { PASSWORD, appearanceTab, login, nav } from './support'

// Restricted access (docs/manual-tests.md, RA-01..03; docs/shell-scope-plan.md): the Tenant Manager limits a person to
// one app (Settings › Identity and appearance › Navigation › Restricted access). The person gets the app without the
// sidebar or the Home, every other address leads back to it, and the server refuses the other apps.

test.describe.serial('Restricted access', () => {
  test('a person limited to Notes sees only Notes, and the server agrees', async ({ browser }) => {
    test.setTimeout(180_000)
    const m = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    await login(m, 'Alfa', 'manager', PASSWORD)

    // a person to limit, made through Manage
    await nav(m, 'Manage').click()
    await m.getByRole('button', { name: 'New user' }).click()
    const d = m.getByRole('dialog', { name: 'New user' })
    await d.getByLabel('Username').fill('scopeuser')
    await d.getByLabel('Display name').fill('Scope User')
    await d.getByLabel('Email', { exact: true }).fill('scopeuser@example.org')
    await d.getByLabel('Initial password').fill(PASSWORD)
    await d.getByLabel('Repeat the password').fill(PASSWORD)
    await d.getByRole('button', { name: 'Create user' }).click()
    await expect(m.getByRole('row', { name: /Scope User/ })).toBeVisible()

    // RA-01: nobody is restricted yet; add the person with the app Notes
    await m.getByRole('link', { name: 'Tenant settings' }).click()
    await appearanceTab(m, 'Navigation')
    const card = m.locator('[data-slot="card"]', { hasText: 'Restricted access' }).first()
    await expect(card).toContainText('Everybody sees the whole tenant')
    await card.getByTestId('scope-add').click()
    const row = card.getByTestId('scope-row').first()
    await row.getByRole('combobox', { name: 'Person or group' }).click()
    await m.getByRole('option', { name: 'Scope User' }).click()
    await row.getByRole('combobox', { name: 'App' }).click()
    await m.getByRole('option', { name: 'Notes', exact: true }).click()
    await m.getByRole('button', { name: 'Save' }).click()
    await expect(m.getByText('Settings saved').first()).toBeVisible()

    // RA-02: the person sees the app alone: no sidebar, no Home; other addresses lead back to it
    const p = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    await login(p, 'Alfa', 'scopeuser', PASSWORD)
    await expect(p.getByTestId('restricted-shell')).toBeVisible()
    await expect(p.locator('[data-sidebar="sidebar"]')).toHaveCount(0)
    await expect(p).toHaveURL(/#\/t\/alfa\/p\/com\.mosaikit\.notes/)
    for (const hash of ['#/t/alfa', '#/t/alfa/p/com.mosaikit.contacts', '#/t/alfa/manage', '#/t/alfa/trash']) {
      await p.goto('./' + hash)
      await expect(p).toHaveURL(/#\/t\/alfa\/p\/com\.mosaikit\.notes/)
      await expect(p.locator('[data-sidebar="sidebar"]')).toHaveCount(0)
    }
    // the menu of the person keeps Account and Sign out, nothing of the tenant
    await p.getByRole('button', { name: /person menu/ }).click()
    await expect(p.getByRole('menuitem', { name: 'Account' })).toBeVisible()
    await expect(p.getByRole('menuitem', { name: 'Trash' })).toHaveCount(0)
    await p.keyboard.press('Escape')

    // RA-03: the server refuses the other apps, it does not only hide them
    const seen = await p.evaluate(async () => {
      const ctx = await (await fetch('api/t/alfa/context')).json()
      const other = await fetch('api/t/alfa/p/com.mosaikit.contacts/r/contacts')
      return { apps: (ctx.plugins as { id: string }[]).map((x) => x.id), scope: ctx.scope, other: other.status }
    })
    expect(seen.apps).toEqual(['com.mosaikit.notes'])
    expect(seen.scope).toEqual({ app: 'com.mosaikit.notes' })
    expect(seen.other).toBeGreaterThanOrEqual(400)

    // removing the access gives the whole tenant back
    await row.getByRole('button', { name: 'Remove' }).click()
    await m.getByRole('button', { name: 'Save' }).click()
    await expect(m.getByText('Settings saved').first()).toBeVisible()
    await p.goto('./#/t/alfa')
    await expect(p.locator('[data-sidebar="sidebar"]').first()).toBeVisible()
  })
})
