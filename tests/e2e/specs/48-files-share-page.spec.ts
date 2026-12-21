import { expect, test, type Page } from '@playwright/test'
import { PASSWORD, login } from './support'

// The sharing page of Documents (com.mosaikit.files, `[ui] share_page = "sharing"`; docs/manual-tests.md, FSP-01, FSP-02): the Share
// button of a folder opens a table with a row for each person or group, the level and the Download tick, and the public link.
// Needs the setup spec first (tenant Alfa, its Tenant Manager).

const FILES = 'api/t/alfa/p/com.mosaikit.files'

const api = (page: Page, method: string, path: string, body?: unknown) =>
  page.evaluate(
    async ([method, path, body]) => {
      const s = await (await fetch('api/session')).json()
      const r = await fetch(path as string, { method: method as string, headers: { 'content-type': 'application/json', 'x-csrf-token': s.csrf }, body: body === undefined ? undefined : JSON.stringify(body) })
      return { status: r.status, json: await r.json().catch(() => null) }
    },
    [method, path, body] as const,
  )

test.describe.serial('Sharing page of Documents', () => {
  test('a folder is shared from a table of ticks', async ({ browser }) => {
    test.setTimeout(180_000)
    const page = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    await login(page, 'Alfa', 'manager', PASSWORD)

    const made = await api(page, 'POST', `${FILES}/files/folder`, { name: 'Shared plans', parent: null })
    expect(made.status).toBe(200)
    const id: string = made.json.id
    const grants = () => api(page, 'GET', `api/t/alfa/resources/${id}/grants`)
    const frame = page.frameLocator('#main iframe.plugin-frame')

    // FSP-01: nobody else has access yet; the page says so and offers the people picker and the public link
    await page.goto(`./#/t/alfa/p/com.mosaikit.files/${encodeURIComponent(`sharing?resource=${id}`)}`)
    await expect(frame.getByRole('heading', { name: /Shared plans/ })).toBeVisible()
    await expect(frame.getByText('Only you and who manages it can see this.')).toBeVisible()
    await expect(frame.getByTestId('share-add')).toBeVisible()
    await expect(frame.getByTestId('share-link')).toBeVisible()

    // a share to every member is a row with the level Read ticked
    const put = await api(page, 'PUT', `api/t/alfa/resources/${id}/grants`, { principal_type: 'all', level: 'read' })
    expect(put.status).toBe(200)
    await page.reload()
    const row = frame.getByTestId('share-row').first()
    await expect(row).toContainText('All members')
    await expect(row.getByRole('radio', { name: /Read/ })).toBeChecked()

    // FSP-02: the ticks change the share (the server decides): Edit, then Download
    await row.getByRole('radio', { name: /Edit/ }).check()
    await expect.poll(async () => ((await grants()).json.grants as { level: string }[])[0]?.level).toBe('write')
    await row.getByRole('checkbox', { name: /Download/ }).check()
    await expect.poll(async () => ((await grants()).json.grants as { actions: string[] }[])[0]?.actions).toContain('download')

    // removing the share leaves the folder to its owner again
    await row.getByRole('button', { name: /Remove/ }).click()
    await expect(frame.getByText('Only you and who manages it can see this.')).toBeVisible()
    expect(((await grants()).json.grants as unknown[]).length).toBe(0)
  })
})
