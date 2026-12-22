import { describe, expect, it } from 'vitest'
import { href, parse, to } from './router.ts'

describe('route of the reviews', () => {
  it('parses the page and its tab', () => {
    expect(parse('#/t/alfa/reviews')).toMatchObject({ area: 'tenant', tenant: 'alfa', page: 'reviews' })
    expect(parse('#/t/alfa/reviews/decided')).toMatchObject({ page: 'reviews', section: 'decided' })
  })
  it('builds the address back', () => {
    expect(to.tenant('alfa', 'reviews')).toBe('#/t/alfa/reviews')
    expect(href(parse('#/t/alfa/reviews/published'))).toBe('#/t/alfa/reviews/published')
  })
})
