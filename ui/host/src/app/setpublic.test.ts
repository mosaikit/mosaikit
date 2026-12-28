import { beforeEach, describe, expect, it, vi } from 'vitest'

const error = vi.fn()
vi.mock('sonner', () => ({ toast: { error: (...a: unknown[]) => error(...a), success: vi.fn() } }))
vi.mock('../api.ts', async (orig) => {
  const real = await orig<typeof import('../api.ts')>()
  return { ...real, api: vi.fn() }
})

import { ApiError, api } from '../api.ts'
import { setPublic } from './setpublic.ts'

describe('a publication that the app refuses', () => {
  beforeEach(() => {
    error.mockClear()
    window.location.hash = ''
  })

  it('translates the sentence, keeps the reasons and offers the link of the app', async () => {
    vi.mocked(api).mockRejectedValue(
      new ApiError('the item cannot be published: Title is missing; Contact is missing', 400, 'cannot_publish', undefined, {
        link: { plugin: 'com.x.layers', label: 'Open the metadata', route: 'item/abc/profile' },
      }),
    )
    await setPublic('acme', 'abc', true, () => {})
    const [text, opts] = error.mock.calls[0]
    expect(text).toContain('Title is missing; Contact is missing')
    expect(text).not.toContain('the item cannot be published:')
    expect(opts.action.label).toBe('Open the metadata')
    opts.action.onClick()
    expect(window.location.hash).toBe('#/t/acme/p/com.x.layers/item%2Fabc%2Fprofile')
  })

  it('has no button when the app gives no link, and leaves other errors alone', async () => {
    vi.mocked(api).mockRejectedValueOnce(new ApiError('the item cannot be published: x', 400, 'cannot_publish'))
    await setPublic('acme', 'abc', true, () => {})
    expect(error.mock.calls[0][1]).toBeUndefined()
    vi.mocked(api).mockRejectedValueOnce(new ApiError('Forbidden thing', 403, 'forbidden'))
    await setPublic('acme', 'abc', true, () => {})
    expect(error.mock.calls[1][0]).toBeTruthy()
    expect(error.mock.calls[1][1]).toBeUndefined()
  })
})
