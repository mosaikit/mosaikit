// Checks of the generated data against itself. Written once by `mosaikit-plugin gen`; add your own tests next to it.
import { describe, expect, it } from 'vitest'
import { ENTITIES, TEXTS } from './entities.ts'

describe('generated entities', () => {
  it('every relation points at an entity of the model', () => {
    const names = ENTITIES.map((e) => e.name)
    for (const e of ENTITIES) for (const to of Object.values(e.refs)) expect(names).toContain(to)
  })

  it('a board is made of the options of a choice field', () => {
    for (const e of ENTITIES.filter((x) => x.board)) expect(Object.keys(e.options)).toContain(e.board)
  })

  it('a calendar is placed by a field of the entity', () => {
    for (const e of ENTITIES.filter((x) => x.calendar)) expect(Object.keys(TEXTS.en[e.name].fields)).toContain(e.calendar)
  })

  it('every language has the texts of every entity, field and option', () => {
    for (const [lang, per] of Object.entries(TEXTS)) {
      for (const e of ENTITIES) {
        const t = per[e.name]
        expect(t, `${lang}/${e.name}`).toBeDefined()
        expect(t.label).not.toBe('')
        for (const [field, options] of Object.entries(e.options)) {
          for (const o of options) expect(t.options[field][o], `${lang}/${e.name}.${field}.${o}`).toBeTruthy()
        }
      }
    }
  })

  it('the columns and the title are fields of the entity', () => {
    for (const e of ENTITIES) {
      const fields = Object.keys(TEXTS.en[e.name].fields)
      expect(fields).toContain(e.title)
      for (const c of e.columns) expect(fields).toContain(c)
    }
  })
})
