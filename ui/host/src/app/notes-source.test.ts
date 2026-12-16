import { describe, expect, it } from 'vitest'
import { notesSource, notesVersion, releaseNotes } from './help.ts'

const shell = { en: '## 1.5.5\n\n- shell notes\n', it: '## 1.5.5\n\n- note della shell\n' }
const brand = (about: unknown, version = '0.1.0') => ({ version, kernel_version: '1.5.5', about }) as never

describe('the notes of the About dialog', () => {
  it('a product is looked up by its own version, the same as the title', () => {
    const b = brand({ product: 'Geo', version: '0.3.2', base: '1.5.5' }, '0.1.0')
    expect(notesVersion(b)).toBe('0.3.2')
  })

  it('the shell is looked up by the version of the brand', () => {
    expect(notesVersion(brand({ product: null, version: null, base: '1.5.5' }, '1.5.5'))).toBe('1.5.5')
    expect(notesVersion(brand(undefined, '1.5.5'))).toBe('1.5.5')
  })

  it('a product that brings its changelog is read in the language of the person, else in English', () => {
    const b = brand({ product: 'Geo', version: '0.3.2', changelog: '## 0.3.2\n\n- own\n', changelog_it: '## 0.3.2\n\n- mio\n' })
    expect(releaseNotes(notesSource(b, 'it', shell), '0.3.2')[0].items).toEqual(['mio'])
    expect(releaseNotes(notesSource(b, 'en', shell), '0.3.2')[0].items).toEqual(['own'])
    expect(releaseNotes(notesSource(b, 'fr', shell), '0.3.2')[0].items).toEqual(['own'])
    const only = brand({ product: 'Geo', version: '0.3.2', changelog: '## 0.3.2\n\n- own\n' })
    expect(releaseNotes(notesSource(only, 'it', shell), '0.3.2')[0].items).toEqual(['own'])
  })

  it('without a file of its own the product keeps the changelog of the shell', () => {
    const b = brand({ product: 'Geo', version: '0.3.2' })
    expect(notesSource(b, 'en', shell)).toBe(shell.en)
    expect(notesSource(b, 'it', shell)).toBe(shell.it)
  })
})
