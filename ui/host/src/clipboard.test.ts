// @vitest-environment happy-dom
import { afterEach, describe, expect, it, vi } from 'vitest'
import { copyText } from './clipboard.ts'

describe('copyText', () => {
  afterEach(() => vi.unstubAllGlobals())

  it('uses the clipboard API when the page is a secure context', async () => {
    const writeText = vi.fn(async () => {})
    vi.stubGlobal('navigator', { clipboard: { writeText } })
    await copyText('hello')
    expect(writeText).toHaveBeenCalledWith('hello')
  })

  it('falls back to a textarea over plain HTTP, where navigator.clipboard is missing', async () => {
    vi.stubGlobal('navigator', {})
    let copied = ''
    document.execCommand = vi.fn(() => {
      copied = (document.querySelector('textarea') as HTMLTextAreaElement).value
      return true
    })
    await copyText('over http')
    expect(copied).toBe('over http')
    expect(document.querySelector('textarea')).toBeNull()
  })

  it('rejects when the browser refuses', async () => {
    vi.stubGlobal('navigator', {})
    document.execCommand = vi.fn(() => false)
    await expect(copyText('x')).rejects.toThrow()
  })
})
