// The Home as a catalog: what the person sees (their own items, the ones shared with them and the ones published on
// the Home), as tiles, with a collapsible panel of filters on what every item has (app, kind, owner, dates, size,
// where it comes from, who it is visible to) and the count of each value. The same page serves a visitor, who is not
// signed in and sees only what is published (mockup: docs/mockup/public-access.html).

import { keepPreviousData, useQuery, useQueryClient } from '@tanstack/react-query'
import { ChevronDown, ChevronRight, Globe, PanelLeftClose, PanelLeftOpen, Search, User, Users, X } from 'lucide-react'
import { useEffect, useState, type ReactNode } from 'react'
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
import { Empty, Loading } from './kit.tsx'
import { usePublicRefresh } from './publicrefresh.ts'
import { go, to } from './router.ts'

const enc = encodeURIComponent
const OPEN_KEY = 'msk_catalog_filters'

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
  return v.label
}

function FacetGroup({ facet, f, onToggle }: { facet: HomeCatalogFacet; f: Filters; onToggle: (key: HomeCatalogFacet['key'], value: string) => void }) {
  const [open, setOpen] = useState(true)
  const chosen = f[facet.key]
  // a value that was chosen stays on the list even when its count is zero, so it can be unticked
  const values = [...facet.values]
  for (const c of chosen) if (!values.some((v) => v.value === c)) values.push({ value: c, label: c, count: 0 })
  if (values.length === 0) return null
  return (
    <div className="grid gap-1 border-t pt-2" data-facet={facet.key}>
      <button type="button" className="flex items-center justify-between text-sm font-semibold" aria-expanded={open} onClick={() => setOpen(!open)}>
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

function Panel({ f, set, facets, open, onOpen }: { f: Filters; set: (f: Filters) => void; facets: HomeCatalogFacet[]; open: boolean; onOpen: (o: boolean) => void }) {
  const n = active(f)
  if (!open)
    return (
      <aside className="flex flex-col items-center gap-3 rounded-lg border bg-card p-2" data-testid="catalog-filters-closed">
        <Button variant="outline" size="icon" aria-label={t('Show the filters')} onClick={() => onOpen(true)}>
          <PanelLeftOpen />
        </Button>
        {n > 0 && <Badge>{n}</Badge>}
        <span className="text-xs text-muted-foreground [writing-mode:vertical-rl]">{t('Filters')}</span>
      </aside>
    )
  const toggle = (key: HomeCatalogFacet['key'], value: string) => set({ ...f, [key]: f[key].includes(value) ? f[key].filter((x) => x !== value) : [...f[key], value] })
  return (
    <aside className="grid content-start gap-3 rounded-lg border bg-card p-3" data-testid="catalog-filters" aria-label={t('Filters')}>
      <div className="flex items-center gap-2">
        <b className="text-sm">{t('Filters')}</b>
        {n > 0 && (
          <Button variant="link" size="sm" className="h-auto p-0" onClick={() => set({ ...NONE, sort: f.sort })} data-testid="catalog-clear">
            {t('Clear all ({n})', { n })}
          </Button>
        )}
        <span className="flex-1" />
        <Button variant="outline" size="icon" aria-label={t('Hide the filters')} onClick={() => onOpen(false)}>
          <PanelLeftClose />
        </Button>
      </div>
      <div className="relative">
        <Search className="pointer-events-none absolute left-2.5 top-2.5 size-4 text-muted-foreground" />
        <Input className="pl-8" value={f.q} placeholder={t('Title, owner, app…')} aria-label={t('Search in the Home')} data-testid="catalog-q" onChange={(e) => set({ ...f, q: e.target.value })} />
      </div>
      {facets.map((x) => (
        <FacetGroup key={x.key} facet={x} f={f} onToggle={toggle} />
      ))}
      <div className="grid gap-1 border-t pt-2">
        <span className="text-sm font-semibold">{t('Updated')}</span>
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
        <span className="text-sm font-semibold">{t('Size')}</span>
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
    </aside>
  )
}

function Chips({ f, set, facets }: { f: Filters; set: (f: Filters) => void; facets: HomeCatalogFacet[] }) {
  const chips: { key: string; text: string; off: () => void }[] = []
  if (f.q.trim()) chips.push({ key: 'q', text: `“${f.q.trim()}”`, off: () => set({ ...f, q: '' }) })
  for (const k of LISTS) {
    const fa = facets.find((x) => x.key === k)
    for (const v of f[k]) {
      const found = fa?.values.find((x) => x.value === v)
      chips.push({ key: `${k}:${v}`, text: `${facetTitle(k)}: ${found ? valueLabel(k, found) : v}`, off: () => set({ ...f, [k]: f[k].filter((x) => x !== v) }) })
    }
  }
  if (f.updated_days) chips.push({ key: 'u', text: t('Updated: last {n} days', { n: f.updated_days }), off: () => set({ ...f, updated_days: '' }) })
  if (f.size) chips.push({ key: 's', text: t('Size: {size}', { size: { s: '< 1 MB', m: '1–10 MB', l: '> 10 MB' }[f.size] ?? f.size }), off: () => set({ ...f, size: '' }) })
  if (chips.length === 0) return <span className="text-xs text-muted-foreground">{t('No filters. Narrow the list by any field with the panel on the left.')}</span>
  return (
    <ul className="flex flex-wrap items-center gap-1.5" aria-label={t('Active filters')}>
      {chips.map((c) => (
        <li key={c.key} className="inline-flex items-center gap-1 rounded-full bg-primary/10 py-0.5 pl-2.5 pr-1 text-xs text-primary-strong">
          {c.text}
          <button type="button" aria-label={t('Remove the filter {name}', { name: c.text })} className="rounded-full p-0.5 hover:bg-primary/20" onClick={c.off}>
            <X className="size-3" />
          </button>
        </li>
      ))}
    </ul>
  )
}

function Tile({ item, slug, anonymous, publishing }: { item: HomeCatalogItem; slug: string; anonymous: boolean; publishing: boolean }) {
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
    <li className="relative grid content-start gap-1 rounded-lg border bg-card p-3 shadow-sm transition hover:border-primary/50" data-testid="catalog-tile" data-title={item.title}>
      <a href={to.item(slug, item.id)} className="grid gap-1 after:absolute after:inset-0 after:content-['']" aria-label={item.title || t('(untitled)')}>
        <span className="flex size-9 items-center justify-center rounded-md bg-primary/10 text-primary-strong">
          <AppIcon id={item.plugin_id} name={item.icon} className="size-5" />
        </span>
        <b className="truncate text-sm">{item.title || t('(untitled)')}</b>
      </a>
      <span className="truncate text-xs text-muted-foreground">
        {item.plugin} · {item.owner} · {fmtDate(item.updated_at)}
      </span>
      {!anonymous && item.mine && (
        <span className="mt-1 flex flex-wrap gap-1">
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
            <Button variant="ghost" size="icon" className="absolute right-1.5 top-1.5 z-10 size-7" aria-label={t('More actions for {name}', { name: item.title })} data-testid="catalog-menu">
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

function Section({ title, sub, items, slug, anonymous, publishing, id }: { title: string; sub?: string; items: HomeCatalogItem[]; slug: string; anonymous: boolean; publishing: boolean; id: string }) {
  if (items.length === 0) return null
  return (
    <section aria-labelledby={id} data-section={id} className="grid gap-2">
      <div className="flex items-baseline gap-2">
        <h2 id={id} className="text-base font-semibold">
          {title}
        </h2>
        <span className="text-xs text-muted-foreground">{[t('{n} items', { n: items.length }), sub].filter(Boolean).join(' · ')}</span>
      </div>
      <ul className="grid grid-cols-[repeat(auto-fill,minmax(210px,1fr))] gap-3">
        {items.map((i) => (
          <Tile key={i.id} item={i} slug={slug} anonymous={anonymous} publishing={publishing} />
        ))}
      </ul>
    </section>
  )
}

/** The Home with nothing in it yet: what the page is for and what the person can do, instead of a bare empty box. */
function Hero({ anonymous, name, slug }: { anonymous: boolean; name: string; slug: string }) {
  const cards = [
    { icon: <User className="size-5" />, title: t('Mine'), text: t('What you create in the apps. Only you see it until you share it.') },
    { icon: <Users className="size-5" />, title: t('Shared with me'), text: t('What other people of this workspace shared with you.') },
    { icon: <Globe className="size-5" />, title: t('Public'), text: t('What is published for everybody, also without signing in.') },
  ]
  return (
    <section data-testid="catalog-hero" className="overflow-hidden rounded-2xl border bg-gradient-to-br from-primary/10 via-card to-accent/10">
      <div className="mx-auto grid max-w-3xl justify-items-center gap-4 px-6 py-14 text-center max-[620px]:py-10">
        <span className="grid size-14 place-items-center rounded-2xl bg-primary text-primary-foreground shadow-sm">
          <Globe className="size-7" />
        </span>
        <h1 className="text-3xl font-semibold tracking-tight max-[620px]:text-2xl">{anonymous ? t('Welcome to {name}', { name }) : t('Your home starts here')}</h1>
        <p className="max-w-xl text-base text-muted-foreground">
          {anonymous
            ? t('Here you find what the people of this workspace chose to share with everybody. Browse it, search it and filter it by app, owner, date or size. No account is needed to look around.')
            : t('Create items in the apps on the left. They show up here, together with what others share with you and what is published for everybody, ready to search and filter.')}
        </p>
        {anonymous ? (
          <div className="mt-2 flex flex-wrap items-center justify-center gap-3">
            <Button onClick={() => go(`#/login/${enc(slug)}`)}>{t('Sign in')}</Button>
            <span className="text-sm text-muted-foreground">{t('Items published by the people of this workspace show up here.')}</span>
          </div>
        ) : (
          <div className="mt-4 grid w-full gap-3 text-left sm:grid-cols-3">
            {cards.map((c) => (
              <div key={c.title} className="rounded-xl border bg-card/80 p-4">
                <span className="mb-2 grid size-9 place-items-center rounded-lg bg-primary/10 text-primary">{c.icon}</span>
                <b className="block text-sm">{c.title}</b>
                <span className="text-xs text-muted-foreground">{c.text}</span>
              </div>
            ))}
          </div>
        )}
      </div>
    </section>
  )
}

export default function CatalogHome({ session, slug, head }: { session: Session; slug: string; head?: ReactNode }) {
  const ctx = useTenantCtx(slug)
  const qc = useQueryClient()
  const [f, setF] = useState<Filters>(NONE)
  const [dq, setDq] = useState(f)
  const [open, setOpenState] = useState(() => {
    try {
      return localStorage.getItem(OPEN_KEY) !== '0'
    } catch {
      return true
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
  const sec = { slug, anonymous, publishing }
  if (items.length === 0 && active(f) === 0 && !cat.isError)
    return (
      <div className="p-6 max-[620px]:p-4" data-testid="catalog-home">
        {head}
        <Hero anonymous={anonymous} name={ctx.data?.tenant.name ?? slug} slug={slug} />
      </div>
    )
  return (
    <div className="p-6 max-[620px]:p-4" data-testid="catalog-home">
      {head}
      <div className={open ? 'grid grid-cols-[280px_minmax(0,1fr)] items-start gap-5 max-[820px]:grid-cols-1' : 'grid grid-cols-[48px_minmax(0,1fr)] items-start gap-5 max-[820px]:grid-cols-1'}>
        <Panel f={f} set={setF} facets={c?.facets ?? []} open={open} onOpen={setOpen} />
        <div className="grid min-w-0 content-start gap-5">
          <div className="flex flex-wrap items-center gap-3">
            <Chips f={f} set={setF} facets={c?.facets ?? []} />
            <span className="flex-1" />
            <label className="flex items-center gap-2 text-xs text-muted-foreground">
              {t('Sort')}
              <Select value={f.sort} onValueChange={(v) => setF({ ...f, sort: v })}>
                <SelectTrigger size="sm" className="w-44" aria-label={t('Sort')}>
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
          </div>
          {anonymous && (
            <div role="note" className="flex flex-wrap items-center gap-3 rounded-lg border bg-primary/5 p-3 text-sm" data-testid="visitor-banner">
              <span className="min-w-0 flex-1">
                <b>{t('Have an account?')}</b> {t('Sign in to see your own items and what was shared with you.')}
              </span>
              <Button size="sm" onClick={() => go(`#/login/${enc(slug)}`)}>
                {t('Sign in')}
              </Button>
            </div>
          )}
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
              {c && c.total > items.length && <p className="text-xs text-muted-foreground">{t('Showing {n} of {total}. Narrow the list with the filters.', { n: items.length, total: c.total })}</p>}
            </>
          )}
        </div>
      </div>
      {cat.isError && (
        <p role="alert" className="mt-3 text-sm text-destructive">
          {errText(cat.error)}{' '}
          <button type="button" className="underline" onClick={() => void qc.invalidateQueries({ queryKey: ['catalog', slug] })}>
            {t('Try again')}
          </button>
        </p>
      )}
    </div>
  )
}
