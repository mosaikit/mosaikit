// The preview of the page editor: the whole page as people see it (the Home with its banner and catalog, the sign-in page with its
// form), read only, with the draft in the place of the published page. Nothing in it answers a click or a key (`inert`). The page is
// laid out as in a window of `WINDOW` pixels and drawn smaller to fit the width of its container.
import { useEffect, useRef, useState } from 'react'
import { t } from './i18n.ts'
import CatalogHome from './Catalog.tsx'
import { useSessionValue } from './core.ts'
import Login from './Login.tsx'
import type { PageData } from './PageBlocks.tsx'
import { PagePreview } from './pagepreview.ts'

const WINDOW = 1280

export default function PageFullPreview({ slug, page, data }: { slug: string; page: 'login' | 'home'; data: PageData }) {
  const session = useSessionValue()
  const box = useRef<HTMLDivElement>(null)
  const page_ = useRef<HTMLDivElement>(null)
  const [zoom, setZoom] = useState(0.6)
  const [height, setHeight] = useState(0)
  useEffect(() => {
    const el = box.current
    if (!el) return
    const fit = () => setZoom(Math.round(Math.min(1, Math.max(0.2, el.clientWidth / WINDOW)) * 100) / 100)
    fit()
    const ro = new ResizeObserver(fit)
    ro.observe(el)
    return () => ro.disconnect()
  }, [])
  // the box is as tall as the page drawn in it (no empty band under it), up to a limit; then it scrolls
  useEffect(() => {
    const el = page_.current
    if (!el) return
    const measure = () => setHeight(Math.ceil(el.getBoundingClientRect().height))
    measure()
    const ro = new ResizeObserver(measure)
    ro.observe(el)
    return () => ro.disconnect()
  }, [])
  return (
    <div className="grid gap-2" data-testid="page-full-preview">
      <div className="flex items-center gap-2">
        <b className="text-sm">{t('Preview')}</b>
        <span className="text-xs text-muted-foreground">{t('The whole page, read only')}</span>
      </div>
      <div ref={box} className="overflow-x-hidden overflow-y-auto rounded-lg border bg-background" style={{ scrollbarGutter: 'stable', height: height ? `min(${height}px, 75svh)` : undefined, maxHeight: '75svh' }}>
        <div ref={page_} inert aria-hidden="true" className="relative isolate overflow-hidden" style={{ zoom }}>
          <PagePreview.Provider value={data}>{page === 'home' ? <CatalogHome session={session} slug={slug} /> : <Login door="tenant" tenant={slug} preview />}</PagePreview.Provider>
        </div>
      </div>
    </div>
  )
}
