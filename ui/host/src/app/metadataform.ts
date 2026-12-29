// Pure helpers of the metadata sheet: the sheet of the server <-> the text state of the form.

export interface MetaField {
  key: string
  label: string
  kind: 'text' | 'number' | 'bool' | 'date' | 'choice' | 'tags' | 'bbox' | string
  required?: boolean
  from?: 'base' | 'plugin'
  multiline?: boolean
  options?: string[]
  option_labels?: Record<string, string>
}

export interface MetaSheet {
  profile: { fields: MetaField[] }
  data: Record<string, unknown>
  published: null | { version: number; data: Record<string, unknown>; published_at?: string }
  can_edit: boolean
}

/** Form state: one string per field, the bbox as four strings joined by a comma (west,south,east,north). */
export type MetaForm = Record<string, string>

export function formFromData(fields: MetaField[], data: Record<string, unknown>): MetaForm {
  const out: MetaForm = {}
  for (const f of fields) {
    const v = data[f.key]
    if (v == null) out[f.key] = ''
    else if (f.kind === 'tags') out[f.key] = Array.isArray(v) ? v.join(', ') : String(v)
    else if (f.kind === 'bbox') out[f.key] = Array.isArray(v) && v.length === 4 ? v.join(',') : ',,,'
    else if (f.kind === 'bool') out[f.key] = v === true ? '1' : ''
    else out[f.key] = String(v)
  }
  return out
}

export function bboxParts(s: string): string[] {
  const p = (s || ',,,').split(',')
  while (p.length < 4) p.push('')
  return p.slice(0, 4)
}

/** The body of the PUT: empty values are left out, tags become an array, a bbox is sent only when complete. */
export function bodyFromForm(fields: MetaField[], form: MetaForm): { data: Record<string, unknown> } {
  const data: Record<string, unknown> = {}
  for (const f of fields) {
    const raw = form[f.key] ?? ''
    if (f.kind === 'tags') {
      const words = raw.split(',').map((w) => w.trim()).filter(Boolean)
      if (words.length) data[f.key] = words
    } else if (f.kind === 'bbox') {
      const p = bboxParts(raw).map((x) => x.trim())
      if (p.every((x) => x !== '' && Number.isFinite(Number(x)))) data[f.key] = p.map(Number)
    } else if (f.kind === 'number') {
      if (raw.trim() !== '' && Number.isFinite(Number(raw))) data[f.key] = Number(raw)
    } else if (f.kind === 'bool') {
      if (raw === '1') data[f.key] = true
    } else if (raw.trim() !== '') {
      data[f.key] = raw
    }
  }
  return { data }
}

/** The text of a value for the read-only view; '' when there is none. */
export function displayValue(f: MetaField, v: unknown): string {
  if (v == null || v === '') return ''
  if (Array.isArray(v)) return v.length ? v.join(f.kind === 'bbox' ? ', ' : ', ') : ''
  if (f.kind === 'bool') return v === true ? 'Yes' : ''
  if (f.kind === 'choice') return f.option_labels?.[String(v)] ?? String(v)
  return String(v)
}

/** What every item has before anybody fills the sheet: when it was made and changed, the language of the page, who owns it
 *  (the contact). The panel of the Home shows them, the form starts from them. */
export function defaultsOf(item: { created_at: string; updated_at: string; owner?: string }, language: string): Record<string, unknown> {
  const out: Record<string, unknown> = { created: item.created_at.slice(0, 10), updated: item.updated_at.slice(0, 10), language }
  if (item.owner) out.contact_name = item.owner
  return out
}

/** The stored values over the defaults: a value the person left empty does not hide the default. */
export function withDefaults(data: Record<string, unknown>, defaults: Record<string, unknown>): Record<string, unknown> {
  const out = { ...defaults }
  for (const [k, v] of Object.entries(data)) if (v != null && v !== '' && !(Array.isArray(v) && v.length === 0)) out[k] = v
  return out
}
