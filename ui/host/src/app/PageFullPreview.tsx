// The preview of the page editor: the whole page as people see it (the Home with its banner and catalog, the sign-in page with its
// form), read only, with the draft in the place of the published page. Nothing in it answers a click or a key (`inert`).
import { useState } from 'react'
import { t } from './i18n.ts'
import CatalogHome from './Catalog.tsx'
import { useSessionValue } from './core.ts'
import Login from './Login.tsx'
import type { PageData } from './PageBlocks.tsx'
import { PagePreview } from './pagepreview.ts'

const SIZES = [
  { id: 'wide', label: () => t('Wide'), zoom: 0.5 },
  { id: 'narrow', label: () => t('Narrow'), zoom: 0.65 },
] as const

export default function PageFullPreview({ slug, page, data }: { slug: string; page: 'login' | 'home'; data: PageData }) {
  const session = useSessionValue()
  const [size, setSize] = useState<(typeof SIZES)[number]['id']>('wide')
  const s = SIZES.find((x) => x.id === size)!
  return (
    <div className="grid gap-2" data-testid="page-full-preview">
      <div className="flex items-center gap-2">
        <b className="text-sm">{t('Preview')}</b>
        <span className="text-xs text-muted-foreground">{t('The whole page, read only')}</span>
        <span className="ml-auto flex gap-1" role="group" aria-label={t('Size of the preview')}>
          {SIZES.map((x) => (
            <button key={x.id} type="button" aria-pressed={size === x.id} className={`rounded-md border px-2 py-0.5 text-xs ${size === x.id ? 'bg-accent font-medium' : ''}`} onClick={() => setSize(x.id)}>
              {x.label()}
            </button>
          ))}
        </span>
      </div>
      <div className="h-[34rem] overflow-auto rounded-lg border bg-background">
        {/* `zoom` lays the page out as in a wide window and draws it smaller, to fit the column */}
        <div inert aria-hidden="true" className="relative isolate overflow-hidden" style={{ zoom: s.zoom }}>
          <PagePreview.Provider value={data}>{page === 'home' ? <CatalogHome session={session} slug={slug} /> : <Login door="tenant" tenant={slug} preview />}</PagePreview.Provider>
        </div>
      </div>
    </div>
  )
}
