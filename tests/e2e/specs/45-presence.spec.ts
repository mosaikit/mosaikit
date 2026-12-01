import { expect, test } from '@playwright/test'
import { BASE, PASSWORD, login, logout, nav } from './support'

// Platform-wide presence (docs/manual-tests.md, PRS-01 and PRS-02): a member who has the shell open is online for the others
// although they never opened Chat, and is offline as soon as they sign out. The manager listens to the presence stream the
// way a plugin page does through the host (one more tab of the same person).

test.describe.serial('Platform presence', () => {
  test('a person on the Notes page is online for the others; signing out makes them offline', async ({ browser }) => {
    const mctx = await browser.newContext({ viewport: { width: 1280, height: 900 } })
    const manager = await mctx.newPage()
    await login(manager, 'Alfa', 'manager', PASSWORD)
    // the manager's own shell is already a tab of the manager: this probe is a second one that records what arrives
    await manager.evaluate(
      ([base]) => {
        const w = window as unknown as { __presence: { type: string; data: any }[] }
        w.__presence = []
        const es = new EventSource(`${base}/api/t/alfa/presence/stream?tab=probe-e2e`)
        for (const type of ['presence', 'join', 'state', 'leave']) {
          es.addEventListener(type, (e) => w.__presence.push({ type, data: JSON.parse((e as MessageEvent).data) }))
        }
      },
      [BASE] as const,
    )
    await expect.poll(() => manager.evaluate(() => (window as any).__presence.length)).toBeGreaterThan(0)

    // the person who goes online is made here: `anna` has a different password depending on which specs ran before in the group
    // (PASSWORD in a group that only has the setup spec, the one of spec 06 in the others), so the test does not depend on it
    await manager.evaluate(
      async ([base, pw]) => {
        const s = await (await fetch(`${base}/api/session`)).json()
        await fetch(`${base}/api/t/alfa/manage/members`, {
          method: 'POST',
          headers: { 'content-type': 'application/json', 'x-csrf-token': s.csrf },
          body: JSON.stringify({ username: 'annapresence', display_name: 'Anna Presence', email: 'annapresence@alfa.example.org', password: pw, role: 'user' }),
        })
      },
      [BASE, PASSWORD] as const,
    )
    const actx = await browser.newContext({ viewport: { width: 1280, height: 900 } })
    const anna = await actx.newPage()
    await login(anna, 'Alfa', 'annapresence', PASSWORD)
    await nav(anna, 'Notes').click()
    // anna never opened Chat: the manager still sees her join, available
    await expect
      .poll(() =>
        manager.evaluate(() =>
          (window as any).__presence.some(
            (e: any) =>
              (e.type === 'join' || e.type === 'presence') &&
              [e.data.from, ...(e.data.people ?? [])].some((p: any) => p?.name?.toLowerCase().includes('anna') && p.state?.status === 'available'),
          ),
        ),
      )
      .toBe(true)
    await logout(anna)
    await expect
      .poll(() => manager.evaluate(() => (window as any).__presence.some((e: any) => e.type === 'leave' && e.data.from?.name?.toLowerCase().includes('anna'))))
      .toBe(true)
    await actx.close()
    await mctx.close()
  })
})
