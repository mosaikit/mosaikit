// The Home as a catalog: what the person sees (their own items, the ones shared with them and the ones published on
// the Home), as tiles, with a collapsible panel of filters on what every item has (app, kind, owner, dates, size,
// where it comes from, who it is visible to) and the count of each value. The same page serves a visitor, who is not
// signed in and sees only what is published (mockup: docs/mockup/public-access.html).

import { keepPreviousData, useQuery, useQueryClient } from '@tanstack/react-query'
import { ChevronDown, ChevronRight, Globe, Filter, PanelLeftClose, Search, Users } from 'lucide-react'
import { useEffect, useState, type CSSProperties, type ReactNode } from 'react'
import { toast } from 'sonner'
import { api, errText, fmtDate } from '../api.ts'
import type { HomeCatalog, HomeCatalogFacet, HomeCatalogItem, Session } from '../types.ts'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import AppIcon from './AppIcon.tsx'
import { useTenantCtx } from './core.ts'
import { t } from './i18n.ts'
import { Empty, FillPage, Loading } from './kit.tsx'
import { ViewSwitch } from './ListTable.tsx'
import { Hero } from './OverviewKit.tsx'
import { usePublicRefresh } from './publicrefresh.ts'
import { go, to } from './router.ts'

const enc = encodeURIComponent
const OPEN_KEY = 'msk_catalog_filters'
const WIDTH_KEY = 'msk_catalog_filters_width'
const MIN_W = 220
const MAX_W = 520

interface Filters {
  q: string
  plugin: string[]
  kind: string[]
  owner: string[]
  source: string[]
  visibility: string[]
  updated_days: string
  size: string
  sort: string
}

const NONE: Filters = { q: '', plugin: [], kind: [], owner: [], source: [], visibility: [], updated_days: '', size: '', sort: 'updated' }
const LISTS = ['source', 'plugin', 'kind', 'owner', 'visibility'] as const

function query(f: Filters): string {
  const p = new URLSearchParams()
  if (f.q.trim()) p.set('q', f.q.trim())
  for (const k of LISTS) if (f[k].length) p.set(k, f[k].join(','))
  if (f.updated_days) p.set('updated_days', f.updated_days)
  if (f.size) p.set('size', f.size)
  if (f.sort !== 'updated') p.set('sort', f.sort)
  p.set('limit', '200')
  return p.toString()
}

const active = (f: Filters): number => LISTS.reduce((n, k) => n + f[k].length, 0) + (f.q.trim() ? 1 : 0) + (f.updated_days ? 1 : 0) + (f.size ? 1 : 0)

function facetTitle(key: HomeCatalogFacet['key']): string {
  return { source: t('Source'), plugin: t('App'), kind: t('Kind'), owner: t('Owner'), visibility: t('Visibility of my items') }[key]
}

function valueLabel(key: HomeCatalogFacet['key'], v: { value: string; label: string }): string {
  if (key === 'source') return { mine: t('Mine'), shared: t('Shared with me'), public: t('Public') }[v.value] ?? v.label
  if (key === 'visibility') return { public: t('Public'), shared: t('Shared by me'), private: t('Only me') }[v.value] ?? v.label
  // the kind comes from the plugin as an identifier (`notes`): shown as a word
  if (key === 'kind') return v.label.charAt(0).toUpperCase() + v.label.slice(1)
  return v.label
}

/** «1 item» / «N items». */
const count = (n: number): string => (n === 1 ? t('1 item') : t('{n} items', { n }))

function FacetGroup({ facet, f, onToggle }: { facet: HomeCatalogFacet; f: Filters; onToggle: (key: HomeCatalogFacet['key'], value: string) => void }) {
  const [open, setOpen] = useState(true)
  const chosen = f[facet.key]
  // a value that was chosen stays on the list even when its count is zero, so it can be unticked
  const values = [...facet.values]
  for (const c of chosen) if (!values.some((v) => v.value === c)) values.push({ value: c, label: c, count: 0 })
  if (values.length === 0) return null
  return (
    <div className="grid gap-1 border-t pt-2" data-facet={facet.key}>
      <button type="button" className="flex items-center justify-between text-xs font-semibold uppercase tracking-wide text-muted-foreground" aria-expanded={open} onClick={() => setOpen(!open)}>
        <span>{facetTitle(facet.key)}</span>
        {open ? <ChevronDown className="size-4 text-muted-foreground" /> : <ChevronRight className="size-4 text-muted-foreground" />}
      </button>
      {open && (
        <ul className="grid gap-1">
          {values.map((v) => {
            const id = `cf-${facet.key}-${v.value}`
            return (
              <li key={v.value} className="flex items-center gap-2 text-sm">
                <Checkbox id={id} checked={chosen.includes(v.value)} onCheckedChange={() => onToggle(facet.key, v.value)} />
                <label htmlFor={id} className="min-w-0 flex-1 truncate">
                  {valueLabel(facet.key, v)}
                </label>
                <span className="text-xs text-muted-foreground">{v.count}</span>
              </li>
            )
          })}
        </ul>
      )}
    </div>
  )
}

function Panel({ f, set, facets, open, width }: { f: Filters; set: (f: Filters) => void; facets: HomeCatalogFacet[]; open: boolean; width: number }) {
  const n = active(f)
  if (!open) return null
  const toggle = (key: HomeCatalogFacet['key'], value: string) => set({ ...f, [key]: f[key].includes(value) ? f[key].filter((x) => x !== value) : [...f[key], value] })
  return (
    <aside className="flex min-h-0 w-(--pw) shrink-0 flex-col max-[820px]:max-h-[45%] max-[820px]:w-auto max-[820px]:border-b" style={{ '--pw': `${width}px` } as CSSProperties} data-testid="catalog-filters" aria-label={t('Filters')}>
      <div className="flex h-14 shrink-0 items-center gap-2 border-b px-4">
        <b className="text-base font-semibold">{t('Filters')}</b>
        {n > 0 && (
          <Button variant="link" size="sm" className="h-auto p-0" onClick={() => set({ ...NONE, sort: f.sort })} data-testid="catalog-clear">
            {t('Clear all ({n})', { n })}
          </Button>
        )}
      </div>
      <div className="msk-hoverscroll grid min-h-0 flex-1 content-start gap-3 overflow-y-auto p-4">
      <div className="relative">
        <Search className="pointer-events-none absolute left-2.5 top-2.5 size-4 text-muted-foreground" />
        <Input className="pl-8" value={f.q} placeholder={t('Title, owner, app…')} aria-label={t('Search in the Home')} data-testid="catalog-q" onChange={(e) => set({ ...f, q: e.target.value })} />
      </div>
      <label className="grid gap-1">
        <span className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">{t('Sort')}</span>
        <Select value={f.sort} onValueChange={(v) => set({ ...f, sort: v })}>
          <SelectTrigger aria-label={t('Sort')}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="updated">{t('Recently updated')}</SelectItem>
            <SelectItem value="created">{t('Newest')}</SelectItem>
            <SelectItem value="title">{t('Title')}</SelectItem>
            <SelectItem value="owner">{t('Owner')}</SelectItem>
          </SelectContent>
        </Select>
      </label>
      {facets.map((x) => (
        <FacetGroup key={x.key} facet={x} f={f} onToggle={toggle} />
      ))}
      <div className="grid gap-1 border-t pt-2">
        <span className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">{t('Updated')}</span>
        <Select value={f.updated_days || 'any'} onValueChange={(v) => set({ ...f, updated_days: v === 'any' ? '' : v })}>
          <SelectTrigger aria-label={t('Updated')} data-testid="catalog-updated">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="any">{t('Any time')}</SelectItem>
            <SelectItem value="7">{t('Last 7 days')}</SelectItem>
            <SelectItem value="30">{t('Last 30 days')}</SelectItem>
            <SelectItem value="365">{t('Last year')}</SelectItem>
          </SelectContent>
        </Select>
      </div>
      <div className="grid gap-1 border-t pt-2">
        <span className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">{t('Size')}</span>
        <Select value={f.size || 'any'} onValueChange={(v) => set({ ...f, size: v === 'any' ? '' : v })}>
          <SelectTrigger aria-label={t('Size')}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="any">{t('Any size')}</SelectItem>
            <SelectItem value="s">{t('Under 1 MB')}</SelectItem>
            <SelectItem value="m">{t('1 – 10 MB')}</SelectItem>
            <SelectItem value="l">{t('Over 10 MB')}</SelectItem>
          </SelectContent>
        </Select>
      </div>
      </div>
    </aside>
  )
}

/** The line between the filters and the list: dragged (or moved with the arrow keys) it sets the width of the filters. */
function Resizer({ width, onChange }: { width: number; onChange: (w: number) => void }) {
  const start = (e: React.PointerEvent<HTMLDivElement>) => {
    e.preventDefault()
    const x0 = e.clientX
    const w0 = width
    const move = (m: PointerEvent) => onChange(w0 + m.clientX - x0)
    const stop = () => {
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', stop)
    }
    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', stop)
  }
  return (
    <div
      role="separator"
      aria-orientation="vertical"
      aria-label={t('Resize the filters')}
      aria-valuenow={width}
      aria-valuemin={MIN_W}
      aria-valuemax={MAX_W}
      tabIndex={0}
      data-testid="catalog-resizer"
      onPointerDown={start}
      onDoubleClick={() => onChange(288)}
      onKeyDown={(e) => {
        if (e.key === 'ArrowLeft') onChange(width - 16)
        if (e.key === 'ArrowRight') onChange(width + 16)
      }}
      className="group relative w-px shrink-0 cursor-col-resize touch-none bg-border outline-none max-[820px]:hidden before:absolute before:inset-y-0 before:-left-1.5 before:w-3 before:content-[''] hover:bg-primary focus-visible:bg-primary"
    />
  )
}

function Tile({ item, slug, anonymous, publishing, view }: { item: HomeCatalogItem; slug: string; anonymous: boolean; publishing: boolean; view: 'cards' | 'table' }) {
  const refresh = usePublicRefresh(slug)
  const url = `/api/t/${enc(slug)}/resources/${item.id}/public`
  async function publish(on: boolean) {
    try {
      const r = await api<{ inside?: number }>(on ? 'PUT' : 'DELETE', url)
      toast.success(on ? (r?.inside ? t('Published on the home, with the {n} items inside it', { n: r.inside }) : t('Published on the home')) : t('Removed from the home'))
      refresh()
    } catch (e) {
      toast.error(errText(e))
    }
  }
  const canPublish = !anonymous && item.mine && item.level === 'manage' && publishing
  return (
    <li
      className={view === 'cards' ? 'group relative flex flex-col gap-3 overflow-hidden rounded-xl border bg-card p-4 pt-5 shadow-sm transition duration-150 before:absolute before:inset-x-0 before:top-0 before:h-1 before:bg-gradient-to-r before:from-primary before:to-primary/20 hover:-translate-y-0.5 hover:border-primary/40 hover:shadow-md' : 'relative flex items-center gap-3 px-3 py-2 pr-12 transition hover:bg-accent/50 max-[620px]:flex-wrap'}
      data-testid="catalog-tile"
      data-title={item.title}
    >
      <a href={to.item(slug, item.id)} className={view === 'cards' ? "grid gap-3 after:absolute after:inset-0 after:content-['']" : "flex min-w-0 flex-1 items-center gap-3 after:absolute after:inset-0 after:content-['']"} aria-label={item.title || t('(untitled)')}>
        <span className={view === 'cards' ? 'flex size-11 items-center justify-center rounded-xl bg-gradient-to-br from-primary/20 to-primary/5 text-primary-strong ring-1 ring-primary/15 transition group-hover:from-primary/30' : 'flex size-9 shrink-0 items-center justify-center rounded-lg bg-primary/10 text-primary-strong'}>
          <AppIcon id={item.plugin_id} name={item.icon} className={view === 'cards' ? 'size-6' : 'size-5'} />
        </span>
        <b className={view === 'cards' ? 'line-clamp-2 text-[15px] leading-snug font-semibold' : 'truncate text-sm'}>{item.title || t('(untitled)')}</b>
      </a>
      {view === 'cards' ? (
        <span className="mt-auto flex items-center gap-2 text-xs text-muted-foreground">
          <span aria-hidden="true" className="flex size-6 shrink-0 items-center justify-center rounded-full bg-primary/10 text-[11px] font-semibold text-primary-strong">
            {(item.owner || '?').charAt(0).toUpperCase()}
          </span>
          <span className="min-w-0 flex-1 truncate">
            {item.owner} · {fmtDate(item.updated_at)}
          </span>
          <Badge variant="outline" className="shrink-0 font-normal">
            {item.plugin}
          </Badge>
        </span>
      ) : (
        <span className="w-72 shrink-0 truncate text-xs text-muted-foreground max-[820px]:hidden">
          {item.plugin} · {item.owner} · {fmtDate(item.updated_at)}
        </span>
      )}
      {!anonymous && item.mine && (
        <span className={view === 'cards' ? 'mt-1 flex flex-wrap gap-1' : 'flex flex-wrap gap-1'}>
          {item.public && (
            <Badge variant="secondary" className="gap-1" title={t('Visible to everybody, also without signing in')}>
              <Globe className="size-3" />
              {t('Public')}
            </Badge>
          )}
          {item.shared_by_me && (
            <Badge variant="outline" className="gap-1" title={t('Shared privately with people or groups')}>
              <Users className="size-3" />
              {t('Shared')}
            </Badge>
          )}
        </span>
      )}
      {(canPublish || item.published) && !anonymous && (
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button variant="ghost" size="icon" className={view === 'cards' ? 'absolute right-1.5 top-1.5 z-10 size-7' : 'absolute right-2 top-1/2 z-10 size-7 -translate-y-1/2'} aria-label={t('More actions for {name}', { name: item.title })} data-testid="catalog-menu">
              ⋯
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem onSelect={() => go(to.item(slug, item.id))}>{t('Open')}</DropdownMenuItem>
            {item.published ? (
              <DropdownMenuItem onSelect={() => void publish(false)} data-testid="catalog-unpublish">
                {t('Remove from the home')}
              </DropdownMenuItem>
            ) : (
              <DropdownMenuItem onSelect={() => void publish(true)} data-testid="catalog-publish">
                {t('Publish on the home')}
              </DropdownMenuItem>
            )}
          </DropdownMenuContent>
        </DropdownMenu>
      )}
    </li>
  )
}

function Section({ title, sub, items, slug, anonymous, publishing, view, id }: { title: string; sub?: string; items: HomeCatalogItem[]; slug: string; anonymous: boolean; publishing: boolean; view: 'cards' | 'table'; id: string }) {
  if (items.length === 0) return null
  return (
    <section aria-labelledby={id} data-section={id} className="grid gap-2">
      <div className={anonymous ? 'sr-only' : 'flex items-baseline gap-2'}>
        <h2 id={id} className="text-base font-semibold">
          {title}
        </h2>
        <span className="text-xs text-muted-foreground">{[count(items.length), sub].filter(Boolean).join(' · ')}</span>
      </div>
      <ul className={view === 'cards' ? 'grid grid-cols-[repeat(auto-fill,minmax(210px,1fr))] gap-3' : 'divide-y overflow-hidden rounded-lg border bg-card'}>
        {items.map((i) => (
          <Tile key={i.id} item={i} slug={slug} anonymous={anonymous} publishing={publishing} view={view} />
        ))}
      </ul>
    </section>
  )
}

/** The top of the Home: what the page shows and what the person can do with it (the strip of the overviews, inset). */
function CatalogHero({ anonymous, name, slug }: { anonymous: boolean; name: string; slug: string }) {
  return (
    <div className="shrink-0 px-6 pt-6 pb-4 max-[620px]:px-4 max-[620px]:pt-4" data-testid="catalog-hero">
      <h1 className="sr-only">{t('Overview')}</h1>
      <Hero
        id="catalog-hero-title"
        eyebrow={anonymous ? undefined : name}
        title={anonymous ? t('Welcome to {name}', { name }) : t('Your home starts here')}
        sub={
          <>
            {anonymous
              ? t('Here you find what the people of this workspace chose to share with everybody. Browse it, search it and filter it by app, owner, date or size. No account is needed to look around.')
              : t('Create items in the apps on the left. They show up here, together with what others share with you and what is published for everybody, ready to search and filter.')}
            {anonymous && (
              <span className="mt-2 block" role="note" data-testid="visitor-banner">
                <a href={`#/login/${enc(slug)}`} className="font-semibold underline underline-offset-4">
                  {t('Sign in')}
                </a>{' '}
                {t('to see your own items and what was shared with you.')}
              </span>
            )}
          </>
        }
      />
    </div>
  )
}

export default function CatalogHome({ session, slug, head }: { session: Session; slug: string; head?: ReactNode }) {
  const ctx = useTenantCtx(slug)
  const qc = useQueryClient()
  const [f, setF] = useState<Filters>(NONE)
  const [dq, setDq] = useState(f)
  const [open, setOpenState] = useState(() => {
    try {
      // collapsed until the person opens them (the choice is kept)
      return localStorage.getItem(OPEN_KEY) === '1'
    } catch {
      return false
    }
  })
  const setOpen = (o: boolean) => {
    setOpenState(o)
    try {
      localStorage.setItem(OPEN_KEY, o ? '1' : '0')
    } catch {
      /* storage not available */
    }
  }
  // the server is asked once the person stops typing for a moment; a click on a filter asks at once
  useEffect(() => {
    const h = setTimeout(() => setDq(f), f.q === dq.q ? 0 : 250)
    return () => clearTimeout(h)
  }, [f, dq.q])
  const [view, setViewState] = useState<'cards' | 'table'>(() => {
    try {
      return localStorage.getItem('msk_catalog_view') === 'table' ? 'table' : 'cards'
    } catch {
      return 'cards'
    }
  })
  const setView = (v: 'cards' | 'table') => {
    setViewState(v)
    try {
      localStorage.setItem('msk_catalog_view', v)
    } catch {
      /* storage not available */
    }
  }
  const [width, setWidthState] = useState(() => {
    try {
      const w = Number(localStorage.getItem(WIDTH_KEY))
      return w >= MIN_W && w <= MAX_W ? w : 288
    } catch {
      return 288
    }
  })
  const setWidth = (w: number) => {
    const v = Math.min(MAX_W, Math.max(MIN_W, Math.round(w)))
    setWidthState(v)
    try {
      localStorage.setItem(WIDTH_KEY, String(v))
    } catch {
      /* storage not available */
    }
  }
  const anonymous = !!session.anonymous
  const cat = useQuery({
    queryKey: ['catalog', slug, query(dq)],
    queryFn: () => api<HomeCatalog>('GET', `/api/t/${enc(slug)}/catalog?${query(dq)}`),
    placeholderData: keepPreviousData,
  })
  if (cat.isLoading || ctx.isLoading) return <Loading />
  const c = cat.data
  const publishing = !!ctx.data?.tenant.settings.public_access_enabled
  const items = c?.items ?? []
  const mine = items.filter((i) => i.mine)
  const shared = items.filter((i) => !i.mine && i.shared_with_me)
  const pub = items.filter((i) => !i.mine && !i.shared_with_me && i.public)
  const sec = { slug, anonymous, publishing, view }
  const total = c?.total ?? items.length
  const what = anonymous ? t('Public items of this workspace') : t('Your items, the ones shared with you and the public ones')
  return (
    <div data-testid="catalog-home">
      <FillPage>
        {head && <div className="shrink-0 px-6 pt-4 max-[620px]:px-4">{head}</div>}
        <CatalogHero anonymous={anonymous} name={ctx.data?.tenant.name ?? slug} slug={slug} />
        <div className="flex min-h-0 flex-1 px-6 pb-6 max-[620px]:px-4 max-[620px]:pb-4">
         <div className="flex min-h-0 min-w-0 flex-1 overflow-hidden rounded-xl border bg-card max-[820px]:flex-col">
          <Panel f={f} set={setF} facets={c?.facets ?? []} open={open} width={width} />
          {open && <Resizer width={width} onChange={setWidth} />}
          <div className="flex min-h-0 min-w-0 flex-1 flex-col">
            <div className="flex h-14 shrink-0 items-center gap-3 border-b px-4">
              <Button variant="outline" size="icon" aria-label={open ? t('Hide the filters') : t('Show the filters')} aria-expanded={open} data-testid="catalog-filters-toggle" onClick={() => setOpen(!open)}>
                {open ? <PanelLeftClose /> : <Filter />}
                {!open && active(f) > 0 && <Badge className="ml-1">{active(f)}</Badge>}
              </Button>
              <p className="min-w-0 truncate text-sm text-muted-foreground" data-testid="catalog-summary">
                <b className="text-foreground">{active(f) > 0 ? t('{n} of {total} items', { n: items.length, total }) : count(total)}</b> · {what}
                {active(f) > 0 && <> · {t('filtered')}</>}
              </p>
              <span className="flex-1" />
              <ViewSwitch view={view} onChange={setView} />
            </div>
            <div className="msk-hoverscroll grid min-h-0 flex-1 content-start gap-5 overflow-y-auto p-6 max-[620px]:p-4">
              {items.length === 0 ? (
                active(f) > 0 ? (
                  <Empty filtered title={t('No item matches the filters.')} onClear={() => setF({ ...NONE, sort: f.sort })} />
                ) : (
                  <Empty art="documents" title={anonymous ? t('Nothing public yet') : t('Nothing here yet')}>
                    {anonymous ? t('Items published by the people of this workspace show up here.') : t('Items you create, and the ones shared with you or published, show up here.')}
                  </Empty>
                )
              ) : (
                <>
                  <Section id="cat-mine" title={t('Mine')} items={mine} {...sec} />
                  <Section id="cat-shared" title={t('Shared with me')} items={shared} {...sec} />
                  <Section id="cat-public" title={t('Public')} sub={t('visible to everybody, also without signing in')} items={pub} {...sec} />
                  {c && c.total > items.length && active(f) === 0 && <p className="text-xs text-muted-foreground">{t('Showing {n} of {total}. Narrow the list with the filters.', { n: items.length, total: c.total })}</p>}
                </>
              )}
            </div>
          </div>
        </div>
        </div>
      </FillPage>
      {cat.isError && (
        <p role="alert" className="px-6 pb-4 text-sm text-destructive">
          {errText(cat.error)}{' '}
          <button type="button" className="underline" onClick={() => void qc.invalidateQueries({ queryKey: ['catalog', slug] })}>
            {t('Try again')}
          </button>
        </p>
      )}
    </div>
  )
}
