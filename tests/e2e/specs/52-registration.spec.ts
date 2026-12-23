import { expect, test } from '@playwright/test'
import { PASSWORD, adminLogin, fresh, login } from './support'

// Registration (docs/manual-tests.md, PA-30; docs/architecture.md "Registration"): the Tenant Manager lets people ask for an
// account by request, the sign-in page offers it, the visitor asks and is told to look in their mailbox, and a link that is
// not valid says so.

test.describe.serial('Registration', () => {
  test('a tenant lets people create an account from the sign-in page', async ({ browser }) => {
    test.setTimeout(180_000)
    // the platform can send email (the registration needs it); the server does not have to answer
    const a = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    await adminLogin(a)
    const status = await a.evaluate(async () => {
      const s = await (await fetch('api/session')).json()
      const r = await fetch('api/admin/email', {
        method: 'PUT',
        headers: { 'content-type': 'application/json', 'x-csrf-token': s.csrf },
        body: JSON.stringify({ settings: { host: '127.0.0.1', port: 1, security: 'none', username: '', sender: 'Mosaikit <noreply@example.org>', footer: 'Automatic message' }, password: null }),
      })
      return r.status
    })
    expect(status).toBe(200)

    const m = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    await login(m, 'Alfa', 'manager', PASSWORD)
    await m.goto('./#/t/alfa/settings/sharing')
    const card = m.getByTestId('registration')
    await expect(card).toBeVisible()
    await card.getByTestId('registration-request').check()
    await card.getByTestId('registration-domains').fill('example.org')
    await m.getByRole('button', { name: 'Save' }).click()
    await expect(m.getByText('Settings saved').first()).toBeVisible()
    await m.reload()
    await expect(m.getByTestId('registration').getByTestId('registration-request')).toBeChecked()
    await expect(m.getByTestId('registration-requests')).toContainText('No request is waiting.')

    // the visitor: the sign-in page offers it; an address outside the domain is refused, a valid one is told to look in the mailbox
    const v = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    await fresh(v, '#/login/alfa')
    await v.getByTestId('login-register').click()
    await expect(v.getByTestId('register-form')).toBeVisible()
    await v.getByLabel('Username').fill('newbie')
    await v.getByLabel('Email address').fill('newbie@other.net')
    await v.getByRole('button', { name: 'Create the account' }).click()
    await expect(v.getByRole('alert')).toContainText('example.org')
    await v.getByLabel('Email address').fill('newbie@example.org')
    await v.getByRole('button', { name: 'Create the account' }).click()
    await expect(v.getByTestId('register-sent')).toBeVisible()

    // a link that is not valid says so
    await fresh(v, '#/register/not-a-token')
    await expect(v.getByRole('alert')).toBeVisible()

    // off again: the sign-in page does not offer it any more
    await m.getByTestId('registration-off').check()
    await m.getByRole('button', { name: 'Save' }).click()
    await expect(m.getByText('Settings saved').first()).toBeVisible()
    await fresh(v, '#/login/alfa')
    await expect(v.getByLabel('Username')).toBeVisible()
    await expect(v.getByTestId('login-register')).toHaveCount(0)
  })
})
