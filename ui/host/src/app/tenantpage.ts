// What the page of a tenant says about where its blocks go: above and below the part of the product, and whether the introduction of
// the product shows. Read by the Home and the sign-in page, which draw the part of the product themselves.
import { useContext } from 'react'
import { useApi } from './core.ts'
import { useLang } from './i18n.ts'
import type { PageData, SidePanel } from './PageBlocks.tsx'
import { PagePreview } from './pagepreview.ts'

/** The blocks above and below the part of the product, each with its place in the page (the editor selects by it). A page
 *  without a slot has everything above it, as pages always were. */
export function splitPage(p: PageData | null | undefined): { before: PageData; after: PageData; slotAt: number; offset: number } {
  const empty: PageData = { options: {}, blocks: [] }
  if (!p) return { before: empty, after: empty, slotAt: -1, offset: 0 }
  const at = p.blocks.findIndex((b) => b.type === 'slot')
  if (at < 0) return { before: p, after: empty, slotAt: -1, offset: 0 }
  return { before: { ...p, blocks: p.blocks.slice(0, at) }, after: { ...p, blocks: p.blocks.slice(at + 1) }, slotAt: at, offset: at + 1 }
}

/** The published page of a tenant for the language of the person: the blocks above and below the part of the product, and
 *  whether the product's own introduction shows. Nothing when the tenant did not compose it. */
export function useTenantPage(slug: string, page: string): ReturnType<typeof splitPage> & { intro: boolean; panel: SidePanel | undefined; loading: boolean; found: boolean; title: string } {
  const preview = useContext(PagePreview)
  const lang = useLang()
  const path = !slug ? null : page === 'login' ? `/api/auth/tenants/${encodeURIComponent(slug)}/page/login?lang=${lang}` : `/api/t/${encodeURIComponent(slug)}/page/${encodeURIComponent(page)}?lang=${lang}`
  const q = useApi<{ page: PageData | null }>(['tenant-page', slug, page, lang], path)
  const p = preview !== undefined ? preview : q.data?.page
  return { ...splitPage(p), intro: p?.options?.intro !== 'hide', panel: p?.options?.panel, loading: p === undefined, found: !!p, title: p?.options?.title ?? '' }
}


/** The pages the tenant added that are published, for the pills of the Home: `{ id, title }` in the order they were published. */
export function useTenantPageList(slug: string): { id: string; title: string }[] {
  const lang = useLang()
  const q = useApi<{ pages: { id: string; title: string }[] }>(['tenant-pages', slug, lang], slug ? `/api/t/${encodeURIComponent(slug)}/pages?lang=${lang}` : null)
  return q.data?.pages ?? []
}
