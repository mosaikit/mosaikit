// The checks of the editor of the pages of a tenant: the same rules as `crates/kernel/src/tenant_pages.rs`, so a wrong value is
// marked on its field, with the reason, before anything is sent. The server checks again.
import { t } from './i18n.ts'
import type { Block, PageData } from './PageBlocks.tsx'

export const MAX_BLOCKS = 40
export const MAX_CARDS = 6
export const MAX_COLUMNS = 3
export const MAX_LINKS = 10
export const LIMITS = { heading: 200, text: 2000, label: 80, cardTitle: 120, cardText: 500, href: 500, heroText: 500, note: 500 }

export interface PageIssue {
  /** index of the block, or -1 for the page */
  block: number
  /** `text`, `label`, `href`, `card.<n>.title`, `card.<n>.text`, `card.<n>.href` */
  field: string
  message: string
  /** «Button 1 › Address»: where it is */
  where: string
}

/** A control character other than a line break (the server refuses them too). */
const hasControl = (s: string) => [...s].some((c) => { const n = c.codePointAt(0)!; return n !== 10 && (n < 32 || (n >= 127 && n <= 159)) })

function textIssue(v: string, max: number): string | null {
  const s = v.trim()
  if (s.length > max) return t('At most {n} characters.', { n: max })
  if (hasControl(s)) return t('No control characters.')
  return null
}

function hrefIssue(v: string, required: boolean): string | null {
  const h = v.trim()
  if (!h) return required ? t('An address is needed.') : null
  if (h.length > LIMITS.href) return t('At most {n} characters.', { n: LIMITS.href })
  if (hasControl(h)) return t('No control characters.')
  if (h.startsWith('#/') || h.startsWith('mailto:')) return null
  try {
    if (new URL(h).protocol === 'https:') return null
  } catch {
    // not an address
  }
  return t('Must start with https://, mailto: or #/')
}

const KIND: Record<Block['type'], () => string> = {
  heading: () => t('Heading'),
  text: () => t('Text'),
  button: () => t('Button'),
  cards: () => t('Cards'),
  divider: () => t('Divider'),
  spacer: () => t('Space'),
  hero: () => t('Banner'),
  columns: () => t('Columns'),
  links: () => t('Links'),
  note: () => t('Note'),
  slot: () => t('Fixed part'),
}

/** Every wrong value of the page, in the order of the page. */
export function checkPage(page: PageData): PageIssue[] {
  const out: PageIssue[] = []
  const panel = page.options?.panel
  if (panel) {
    const add = (field: string, message: string | null) => message && out.push({ block: -1, field, message, where: `${t('Side panel')} › ${field === 'panel.title' ? t('Title') : field === 'panel.text' ? t('Text') : t('Lines')}` })
    add('panel.title', textIssue(panel.title ?? '', 120))
    add('panel.text', textIssue(panel.text ?? '', 300))
    const lines = (panel.features ?? []).filter((x) => x.trim())
    add('panel.features', lines.length > 4 ? t('At most {n} lines.', { n: 4 }) : (lines.map((x) => textIssue(x, 120)).find(Boolean) ?? null))
  }
  if (page.blocks.length > MAX_BLOCKS) out.push({ block: -1, field: 'blocks', message: t('At most {n} blocks.', { n: MAX_BLOCKS }), where: t('Page') })
  const seen: Record<string, number> = {}
  page.blocks.forEach((b, i) => {
    const n = (seen[b.type] = (seen[b.type] ?? 0) + 1)
    const name = `${KIND[b.type]()} ${n}`
    const add = (field: string, what: string, message: string | null) => {
      if (message) out.push({ block: i, field, message, where: `${name} › ${what}` })
    }
    if (b.type === 'heading') add('text', t('Text'), textIssue(b.text, LIMITS.heading))
    if (b.type === 'text') add('text', t('Text'), textIssue(b.text, LIMITS.text))
    if (b.type === 'button') {
      add('label', t('Label'), b.label.trim() ? textIssue(b.label, LIMITS.label) : t('A label is needed.'))
      add('href', t('Address'), hrefIssue(b.href, true))
    }
    if (b.type === 'cards') {
      if (b.items.length > MAX_CARDS) add('cards', t('Cards'), t('At most {n} cards.', { n: MAX_CARDS }))
      b.items.forEach((c, j) => {
        const card = `${t('Card')} ${j + 1}`
        add(`card.${j}.title`, `${card} › ${t('Title')}`, textIssue(c.title, LIMITS.cardTitle))
        add(`card.${j}.text`, `${card} › ${t('Text')}`, textIssue(c.text, LIMITS.cardText))
        add(`card.${j}.href`, `${card} › ${t('Address')}`, hrefIssue(c.href ?? '', false))
      })
    }
    if (b.type === 'hero') {
      add('title', t('Title'), textIssue(b.title, LIMITS.heading))
      add('text', t('Text'), textIssue(b.text, LIMITS.heroText))
      add('label', t('Label'), textIssue(b.label, LIMITS.label))
      if (!!b.label.trim() !== !!b.href.trim()) add(b.label.trim() ? 'href' : 'label', t('Button'), t('The button needs a label and an address, or neither.'))
      else add('href', t('Address'), hrefIssue(b.href, false))
    }
    if (b.type === 'columns') {
      if (b.items.length > MAX_COLUMNS) add('columns', t('Columns'), t('At most {n} columns.', { n: MAX_COLUMNS }))
      b.items.forEach((c, j) => {
        const col = `${t('Column')} ${j + 1}`
        add(`col.${j}.title`, `${col} › ${t('Title')}`, textIssue(c.title, LIMITS.cardTitle))
        add(`col.${j}.text`, `${col} › ${t('Text')}`, textIssue(c.text, LIMITS.cardText))
        add(`col.${j}.label`, `${col} › ${t('Label')}`, textIssue(c.label ?? '', LIMITS.label))
        if (!!(c.label ?? '').trim() !== !!(c.href ?? '').trim()) add(`col.${j}.${(c.label ?? '').trim() ? 'href' : 'label'}`, col, t('The link needs a label and an address, or neither.'))
        else add(`col.${j}.href`, `${col} › ${t('Address')}`, hrefIssue(c.href ?? '', false))
      })
    }
    if (b.type === 'links') {
      add('title', t('Title'), textIssue(b.title, LIMITS.cardTitle))
      if (b.items.length > MAX_LINKS) add('links', t('Links'), t('At most {n} links.', { n: MAX_LINKS }))
      b.items.forEach((l, j) => {
        const link = `${t('Link')} ${j + 1}`
        add(`link.${j}.label`, `${link} › ${t('Label')}`, l.label.trim() ? textIssue(l.label, LIMITS.label) : t('A label is needed.'))
        add(`link.${j}.href`, `${link} › ${t('Address')}`, hrefIssue(l.href, true))
      })
    }
    if (b.type === 'note') add('text', t('Text'), textIssue(b.text, LIMITS.note))
  })
  return out
}
