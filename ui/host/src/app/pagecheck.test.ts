import { describe, expect, it } from 'vitest'
import { checkPage } from './pagecheck.ts'
import type { PageData } from './PageBlocks.tsx'

const page = (blocks: PageData['blocks']): PageData => ({ options: { background: 'none' }, blocks })
const fields = (p: PageData) => checkPage(p).map((i) => `${i.block}:${i.field}`)

describe('the checks of a page, as the server makes them', () => {
  it('accepts https, mailto and places of the app, and a card without address', () => {
    expect(
      checkPage(
        page([
          { type: 'button', label: 'Go', href: 'https://example.org/a' },
          { type: 'button', label: 'Write', href: 'mailto:a@example.org' },
          { type: 'button', label: 'In', href: '#/t/acme/p/files' },
          { type: 'cards', items: [{ title: 'A', text: 'b' }] },
        ]),
      ),
    ).toEqual([])
  })

  it('marks the block and the field that are wrong, and says where', () => {
    const p = page([
      { type: 'heading', text: 'ok', level: 1 },
      { type: 'button', label: '', href: 'http://example.org' },
      { type: 'cards', items: [{ title: 'A', text: 'b', href: 'ftp://x' }, { title: 'B\u0007', text: '' }] },
    ])
    expect(fields(p)).toEqual(['1:label', '1:href', '2:card.0.href', '2:card.1.title'])
    const href = checkPage(p).find((i) => i.block === 1 && i.field === 'href')!
    expect(href.where).toBe('Button 1 › Address')
    expect(href.message).toMatch(/https/)
  })

  it('counts lengths and blocks', () => {
    expect(fields(page([{ type: 'heading', text: 'x'.repeat(201), level: 2 }]))).toEqual(['0:text'])
    expect(fields(page([{ type: 'text', text: 'x'.repeat(2000) }]))).toEqual([])
    expect(fields(page(Array.from({ length: 41 }, () => ({ type: 'divider' as const }))))).toEqual(['-1:blocks'])
    expect(fields(page([{ type: 'cards', items: Array.from({ length: 7 }, () => ({ title: '', text: '' })) }]))).toEqual(['0:cards'])
  })

  it('checks the banner, the columns, the links and the note', () => {
    const p = page([
      { type: 'hero', title: 'Hi', text: '', label: 'Go', href: '' },
      { type: 'columns', items: [{ title: 'a', text: 'b', label: 'x', href: 'http://no' }, { title: 'c', text: 'd' }] },
      { type: 'links', title: '', items: [{ label: '', href: 'https://ok.example' }, { label: 'l', href: '' }] },
      { type: 'note', text: 'x'.repeat(501) },
      { type: 'slot', slot: 'catalog' },
    ])
    expect(fields(p)).toEqual(['0:href', '1:col.0.href', '2:link.0.label', '2:link.1.href', '3:text'])
    expect(fields(page([{ type: 'hero', title: 'Hi', text: '', label: '', href: '' }, { type: 'links', title: 'T', items: [{ label: 'a', href: '#/x' }] }]))).toEqual([])
  })
})
