// Ready-made pages for the editor: one click puts a composed page in the place of the blocks, the Tenant Manager then changes the texts.
// The texts are translated like the rest of the interface; the fixed part of the product (the catalog of the Home, the form of the
// sign-in page) is in every template, in the place the template chooses.
import { t } from './i18n.ts'
import type { PageData } from './PageBlocks.tsx'

export interface PageTemplate {
  id: string
  name: () => string
  text: () => string
  page: (name: 'login' | 'home') => PageData
}

const slot = (p: 'login' | 'home') => ({ type: 'slot' as const, slot: p === 'home' ? ('catalog' as const) : ('form' as const) })

export const TEMPLATES: PageTemplate[] = [
  {
    id: 'product',
    name: () => t('Product'),
    text: () => t('The page as the product draws it, nothing added.'),
    page: (p) => ({ options: { background: 'none', intro: 'show' }, blocks: [slot(p)] }),
  },
  {
    id: 'welcome',
    name: () => t('Welcome'),
    text: () => t('A banner with a button above the page.'),
    page: (p) => ({
      options: { background: 'none', intro: 'show' },
      blocks: [
        { type: 'hero', title: t('Welcome'), text: t('Everything you need to work together, in one place.'), label: t('Get started'), href: '#/', tone: 'soft', align: 'left' },
        slot(p),
      ],
    }),
  },
  {
    id: 'institutional',
    name: () => t('Institutional'),
    text: () => t('Introduction, three columns, useful links and a note.'),
    page: (p) => ({
      options: { background: 'none', intro: 'hide' },
      blocks: [
        { type: 'heading', text: t('Welcome'), level: 1, align: 'left' },
        { type: 'text', text: t('Say here who you are and what people find on this site.'), tone: 'muted', align: 'left' },
        { type: 'columns', items: [
          { title: t('Who we are'), text: t('A few words about the organization.') },
          { title: t('What you find'), text: t('The apps and the content that matter most.') },
          { title: t('Need help?'), text: t('Where to ask and who answers.') },
        ] },
        { type: 'divider' },
        slot(p),
        { type: 'links', title: t('Useful links'), items: [{ label: t('Contacts'), href: 'mailto:info@example.org' }] },
      ],
    }),
  },
  {
    id: 'announcement',
    name: () => t('Announcement'),
    text: () => t('A highlighted note above the page, for news or a maintenance window.'),
    page: (p) => ({
      options: { background: 'none', intro: 'show' },
      blocks: [{ type: 'note', text: t('Write here the news of the day.'), tone: 'info' }, slot(p)],
    }),
  },
  {
    id: 'minimal',
    name: () => t('Minimal'),
    text: () => t('Only the fixed part of the page, without the introduction of the product.'),
    page: (p) => ({ options: { background: 'none', intro: 'hide' }, blocks: [slot(p)] }),
  },
]
