import { describe, expect, it } from 'vitest'
import { parse } from './router.ts'
import { scopeTarget } from './scope.ts'

const app = { app: 'com.mosaikit.maps' }
const one = { app: 'com.mosaikit.maps', resource: '7f1c' }

describe('restricted access', () => {
  it('lets a person stay in the app and in the personal pages', () => {
    expect(scopeTarget(parse('#/t/alfa/p/com.mosaikit.maps'), app)).toBeNull()
    expect(scopeTarget(parse('#/t/alfa/p/com.mosaikit.maps/abc'), one)).toBeNull()
    expect(scopeTarget(parse('#/t/alfa/account'), one)).toBeNull()
    expect(scopeTarget(parse('#/t/alfa/notifications'), one)).toBeNull()
  })
  it('sends everything else back to the app, or to the resource', () => {
    expect(scopeTarget(parse('#/t/alfa'), app)).toBe('#/t/alfa/p/com.mosaikit.maps')
    expect(scopeTarget(parse('#/t/alfa/p/com.mosaikit.notes'), app)).toBe('#/t/alfa/p/com.mosaikit.maps')
    expect(scopeTarget(parse('#/t/alfa/trash'), one)).toBe('#/t/alfa/p/com.mosaikit.maps/7f1c')
    expect(scopeTarget(parse('#/t/alfa/item/9'), one)).toBe('#/t/alfa/p/com.mosaikit.maps/7f1c')
  })
  it('does nothing for a person who is not restricted', () => {
    expect(scopeTarget(parse('#/t/alfa'), null)).toBeNull()
    expect(scopeTarget(parse('#/t/alfa'), undefined)).toBeNull()
  })
})
