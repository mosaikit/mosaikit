import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { expect, test } from '@playwright/test'
import { PASSWORD, adminLogin, login, logout } from './support'

// The browser twin of the generator (DK-38 to DK-44): a plugin made by `mosaikit-plugin new --model` with `logic = true` is
// built, packed, installed by the Administrator, drawn by the shell and enforces the rules of its model. Needs tenant Alfa
// (spec 01) and the signing key of the installation (.dev/signing.key, the one the registry is signed with).

const ROOT = path.resolve(import.meta.dirname, '..', '..', '..')
const ID = 'com.test.tracker'

const MODEL = `logic = true
[[entity]]
name = "project"
[[entity.field]]
key = "name"
kind = "text"
required = true
[[entity]]
name = "task"
views = ["list", "calendar"]
[[entity.field]]
key = "title"
kind = "text"
required = true
[[entity.field]]
key = "due"
kind = "date"
[[entity.field]]
key = "project"
kind = "ref"
to = "project"
on_delete = "restrict"
[[entity.field]]
key = "points"
kind = "number"
min = 1
max = 13
default = "3"
`

/** The kit as a developer runs it: from the checkout, with the folder of the plugin as the working directory. */
function kit(cwd: string, args: string[]) {
  const r = spawnSync('cargo', ['run', '-q', '--manifest-path', path.join(ROOT, 'Cargo.toml'), '-p', 'mosaikit-plugin-cli', '--', ...args], {
    cwd,
    encoding: 'utf8',
    env: { ...process.env, CARGO_NET_OFFLINE: 'true' },
  })
  expect(r.status, `${args.join(' ')}\n${r.stdout}\n${r.stderr}`).toBe(0)
  return r.stdout
}

test.describe.serial('46-generated-plugin', () => {
  // the build takes minutes, the actions of the browser must not
  test.use({ actionTimeout: 30_000 })

  test('a plugin made from a model installs, draws its pages and keeps the rules of the model', async ({ page }) => {
    test.setTimeout(900_000)
    const tmp = process.env.MOSAIKIT_TEMP ?? os.tmpdir()
    fs.mkdirSync(tmp, { recursive: true })
    const work = fs.mkdtempSync(path.join(tmp, 'generated-plugin-'))
    try {
      fs.writeFileSync(path.join(work, 'm.toml'), MODEL)
      kit(work, [
        'new', 'tracker', '--id', ID, '--model', 'm.toml',
        '--sdk-path', path.join(ROOT, 'crates', 'plugin-sdk'),
        '--plugin-api-path', path.join(ROOT, 'ui', 'plugin-api'),
      ])
      const dir = path.join(work, 'tracker')
      kit(dir, ['pack', '--out', path.join(work, 'out'), '--key', path.join(ROOT, '.dev', 'signing.key')])
      const pkg = fs.readFileSync(path.join(work, 'out', `${ID}-0.1.0.mskp`)).toString('base64')

      // the Administrator installs it, turns it on and makes it available to the tenants
      await adminLogin(page)
      const status = await page.evaluate(async (b64) => {
        const s = await (await fetch('api/session')).json()
        const h = { 'x-csrf-token': s.csrf }
        const bytes = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0))
        const out: number[] = []
        out.push((await fetch('api/admin/plugins', { method: 'POST', headers: { ...h, 'content-type': 'application/octet-stream' }, body: bytes })).status)
        out.push((await fetch('api/admin/plugins/com.test.tracker/activate', { method: 'POST', headers: h })).status)
        out.push(
          (await fetch('api/admin/plugins/com.test.tracker/default', { method: 'PUT', headers: { ...h, 'content-type': 'application/json' }, body: JSON.stringify({ available: true }) })).status,
        )
        return out
      }, pkg)
      expect(status).toEqual([200, 200, 200])
      await logout(page)

      // the Tenant Manager of Alfa: the app is in the navigation with one page per entity
      await login(page, 'Alfa', 'manager', PASSWORD)
      await page.goto(`./#/t/alfa/p/${ID}/project`)
      await page.reload() // a page of the same app opened by its address: the frame draws it from the start
      const frame = page.frameLocator('iframe.plugin-frame')
      await expect(frame.getByRole('heading', { name: 'Project' }).first()).toBeVisible({ timeout: 30_000 })
      const seen = (msg: string) => expect(frame.getByText(msg).first()).toBeVisible()
      const add = async (v: Record<string, string>) => {
        await frame.getByRole('button', { name: /New/ }).first().click()
        for (const [k, val] of Object.entries(v)) {
          // a relation is a chooser of the items it points at (a hidden field: no data-key), the others are plain fields
          if (k === 'project') await frame.getByLabel('Project', { exact: true }).selectOption({ label: val })
          else await frame.locator(`[data-key="${k}"]`).first().fill(val)
        }
        await frame.getByRole('button', { name: 'Save' }).click()
      }

      // the text is trimmed by the logic of the model
      await add({ name: '  Website  ' })
      await expect(frame.locator('tbody tr', { hasText: 'Website' }).first()).toBeVisible()
      // the detail of the saved item shows the value as stored (a text match would ignore the spaces)
      await expect(frame.locator('[data-key="name"]').first()).toHaveValue('Website')

      // a task: the relation is a chooser of the projects, the default of the model fills the points
      await page.goto(`./#/t/alfa/p/${ID}/task`)
      await page.reload() // a page of the same app opened by its address: the frame draws it from the start
      await expect(frame.getByRole('heading', { name: 'Task' }).first()).toBeVisible()
      const day = new Date()
      const today = `${day.getFullYear()}-${String(day.getMonth() + 1).padStart(2, '0')}-${String(day.getDate()).padStart(2, '0')}`
      await add({ title: 'Design', project: 'Website', due: today })
      // the page of an entity with a relation draws its items with the title of the project it points at
      const row = frame.locator('.msk-item', { hasText: 'Design' }).first()
      await expect(row).toBeVisible()
      await expect(row).toContainText('Website')
      await row.click()
      await expect(frame.locator('[data-key="points"]').first()).toHaveValue('3')

      // the calendar view puts the task on its day, and it opens the detail
      await frame.getByRole('button', { name: 'Calendar' }).click()
      const cell = frame.locator(`[data-day="${today}"]`)
      await expect(cell).toContainText('Design')
      // the item that is open is marked; a click closes its detail (as in the list) and the next one opens it again
      const chip = cell.getByRole('button', { name: 'Design' })
      await expect(chip).toHaveAttribute('aria-current', 'true')
      await chip.click()
      await expect(chip).not.toHaveAttribute('aria-current', 'true')
      await chip.click()
      await expect(chip).toHaveAttribute('aria-current', 'true')
      await expect(frame.locator('[data-key="title"]').first()).toHaveValue('Design')
      await frame.getByRole('button', { name: 'List' }).click()

      // a number outside its range is refused with the words of the rule
      await add({ title: 'Too big', points: '14' })
      await seen('Points: at most 13')
      await frame.getByRole('button', { name: 'Cancel' }).first().click()
      await expect(frame.locator('.msk-item', { hasText: 'Too big' })).toHaveCount(0)

      // a project that tasks point at cannot be deleted
      await page.goto(`./#/t/alfa/p/${ID}/project`)
      await page.reload()
      await expect(frame.getByRole('heading', { name: 'Project' }).first()).toBeVisible()
      await frame.locator('tbody tr', { hasText: 'Website' }).first().click()
      await frame.getByRole('button', { name: 'Delete' }).first().click()
      // the shell asks for the confirmation, outside the page of the plugin
      await page.getByRole('button', { name: 'Confirm' }).click()
      await seen('Project is used by Task')
    } finally {
      fs.rmSync(work, { recursive: true, force: true })
    }
  })
})
