import { describe, expect, it } from 'vitest'
import { returnTarget } from './router.ts'

const origin = 'https://mosaikit.example'

describe('returnTarget', () => {
  it('accepts a hash route, plain or inside an address of this origin', () => {
    expect(returnTarget('?return=%23%2Ft%2Falfa%2Fp%2Fx', origin)).toBe('#/t/alfa/p/x')
    expect(returnTarget('?return=https%3A%2F%2Fmosaikit.example%2F%23%2Ft%2Falfa', origin)).toBe('#/t/alfa')
  })
  it('ignores another origin, a missing parameter and the sign-in routes', () => {
    expect(returnTarget('?return=https%3A%2F%2Fevil.example%2F%23%2Ft%2Falfa', origin)).toBeNull()
    expect(returnTarget('?return=%2F%2Fevil.example%2F%23%2Ft%2Falfa', origin)).toBeNull()
    expect(returnTarget('?return=javascript%3Aalert(1)', origin)).toBeNull()
    expect(returnTarget('?return=%23%2F%2Fevil.example', origin)).toBeNull()
    expect(returnTarget('?return=%23%2Flogin%2Falfa', origin)).toBeNull()
    expect(returnTarget('', origin)).toBeNull()
  })
})
