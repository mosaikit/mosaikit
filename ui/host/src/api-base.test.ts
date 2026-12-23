import { describe, expect, it } from 'vitest'

describe('base path of the app', () => {
  it('follows the <base href> of the page, not the address of the page', async () => {
    const base = document.createElement('base')
    base.href = `${window.location.origin}/`
    document.head.prepend(base)
    window.history.replaceState(null, '', '/app/')
    const { BASE, appUrl } = await import('./api.ts')
    expect(BASE).toBe('')
    expect(appUrl('/api/auth/tenants')).toBe('/api/auth/tenants')
    base.remove()
  })
})
