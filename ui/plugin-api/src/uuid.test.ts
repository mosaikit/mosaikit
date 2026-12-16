import { afterEach, describe, expect, it, vi } from 'vitest'
import { newUuid } from './uuid.ts'

const real = globalThis.crypto
const V4 = /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/

describe('newUuid', () => {
  afterEach(() => vi.unstubAllGlobals())

  it('makes a v4 UUID without crypto.randomUUID (page over plain HTTP)', () => {
    vi.stubGlobal('crypto', { getRandomValues: (a: Uint8Array<ArrayBuffer>) => real.getRandomValues(a) })
    const ids = new Set(Array.from({ length: 50 }, () => newUuid()))
    expect(ids.size).toBe(50)
    for (const id of ids) expect(id).toMatch(V4)
  })

  it('still works with no crypto at all', () => {
    vi.stubGlobal('crypto', undefined)
    expect(newUuid()).toMatch(V4)
  })
})
