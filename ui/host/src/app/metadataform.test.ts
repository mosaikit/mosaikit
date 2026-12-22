import { describe, expect, it } from 'vitest'
import { bodyFromForm, formFromData, type MetaField } from './metadataform.ts'

const fields: MetaField[] = [
  { key: 'keywords', label: 'Keywords', kind: 'tags' },
  { key: 'bbox', label: 'Area', kind: 'bbox' },
  { key: 'n', label: 'N', kind: 'number' },
  { key: 'd', label: 'D', kind: 'text' },
  { key: 'ok', label: 'OK', kind: 'bool' },
]

describe('metadata form', () => {
  it('turns comma words into an array and drops empties', () => {
    expect(bodyFromForm(fields, { keywords: ' a, b ,,c', bbox: ',,,', n: '', d: '', ok: '' }).data).toEqual({ keywords: ['a', 'b', 'c'] })
  })
  it('sends the bbox only when all four are filled', () => {
    expect(bodyFromForm(fields, { bbox: '1,2,,4' }).data).toEqual({})
    expect(bodyFromForm(fields, { bbox: '1,2,3,4', n: '5', ok: '1', d: 'x' }).data).toEqual({ bbox: [1, 2, 3, 4], n: 5, ok: true, d: 'x' })
  })
  it('round-trips the data', () => {
    const f = formFromData(fields, { keywords: ['a', 'b'], bbox: [1, 2, 3, 4] })
    expect(f.keywords).toBe('a, b')
    expect(bodyFromForm(fields, f).data).toEqual({ keywords: ['a', 'b'], bbox: [1, 2, 3, 4] })
  })
})
