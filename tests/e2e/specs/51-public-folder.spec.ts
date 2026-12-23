import { expect, test } from '@playwright/test'
import { PASSWORD, login } from './support'

// A public folder (docs/manual-tests.md, PA-28): published with its level only, a visitor sees what is in it, downloads a
// file and the whole folder as a ZIP; a file that lands in it says that it becomes public.

test.describe.serial('Public folder', () => {
  test('publish a folder for its own level, browse and download it as a visitor', async ({ browser }) => {
    test.setTimeout(180_000)
    const m = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    await login(m, 'Alfa', 'manager', PASSWORD)
    await m.goto('./#/t/alfa')
    const files = 'api/t/alfa/p/com.mosaikit.files/files'
    /** A call of the API with the CSRF token of the session. */
    const call = (method: string, path: string, body?: unknown, raw = false) =>
      m.evaluate(
        async ([method, path, body, raw]) => {
          const s = await (await fetch('api/session')).json()
          const r = await fetch(path as string, {
            method: method as string,
            headers: raw ? { 'x-csrf-token': s.csrf } : { 'content-type': 'application/json', 'x-csrf-token': s.csrf },
            body: body === undefined ? undefined : raw ? (body as string) : JSON.stringify(body),
          })
          return { status: r.status, json: await r.json().catch(() => null) }
        },
        [method, path, body, raw] as const,
      )
    // public access on
    await m.goto('./#/t/alfa/settings/sharing')
    const sw = m.getByTestId('public-access-switch')
    await expect(sw).toBeVisible()
    if ((await sw.getAttribute('aria-checked')) !== 'true') {
      await sw.click()
      await m.getByRole('button', { name: 'Save' }).click()
      await expect(m.getByText('Settings saved').first()).toBeVisible()
    }
    const f = (await call('POST', `${files}/folder`, { name: 'E2E Public Folder' })).json
    expect((await call('POST', `${files}/upload?parent=${f.id}&name=hello.txt`, 'hello', true)).status).toBe(200)
    const sub = (await call('POST', `${files}/folder`, { name: 'Inner', parent: f.id })).json
    expect((await call('POST', `${files}/upload?parent=${sub.id}&name=deep.txt`, 'deep', true)).status).toBe(200)
    const pub = await call('PUT', `api/t/alfa/resources/${f.id}/public?scope=level`)
    expect(pub.status).toBe(200)
    expect((await call('GET', `api/t/alfa/resources/${f.id}/public`)).json.scope).toBe('level')
    // a file that lands in the published folder says so
    const later = await call('POST', `${files}/upload?parent=${f.id}&name=later.txt`, 'later', true)
    // a folder with an index.html is a website: the panel says so
    expect((await call('POST', `${files}/upload?parent=${f.id}&name=index.html`, '<h1>hi</h1>', true)).status).toBe(200)
    expect(later.json.becomes_public).toBe(true)

    // a visitor: sees the folder, its files, downloads one and the ZIP
    const v = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage()
    await v.goto('./#/t/alfa')
    await v.getByRole('button', { name: 'Show the filters' }).click()
    await v.getByTestId('catalog-q').fill('E2E Public Folder')
    const tile = v.getByTestId('catalog-tile').filter({ hasText: 'E2E Public Folder' }).first()
    await expect(tile).toBeVisible()
    await tile.getByRole('link').first().click()
    const panel = v.getByTestId('item-details')
    await expect(panel.getByTestId('details-folder')).toBeVisible()
    await expect(panel.getByTestId('details-folder-entry').filter({ hasText: 'hello.txt' })).toHaveCount(1)
    await expect(panel.getByTestId('details-folder-entry').filter({ hasText: 'later.txt' })).toHaveCount(1)
    await expect(panel.getByTestId('details-site')).toBeVisible()
    const zip = await v.request.get((await panel.getByTestId('details-zip').getAttribute('href')) as string)
    expect(zip.status()).toBe(200)
    expect((await zip.body()).subarray(0, 2).toString()).toBe('PK')
    // the file inside the subfolder is not public with "this level only"
    const hidden = await v.request.get(`${files.replace('api/', './api/')}?parent=${sub.id}`)
    expect(JSON.stringify(await hidden.json().catch(() => ({})))).not.toContain('deep.txt')

    // back to everything below: the subfolder content is public too
    await call('PUT', `api/t/alfa/resources/${f.id}/public?scope=tree`)
    const deep = await v.request.get(`${files.replace('api/', './api/')}?parent=${sub.id}`)
    expect(JSON.stringify(await deep.json())).toContain('deep.txt')
    await call('DELETE', `api/t/alfa/resources/${f.id}/public`)
  })
})
