// The Home as a catalog: what the person sees (their own items, the ones shared with them and the ones published on
// the Home), as tiles, with a collapsible panel of filters on what every item has (app, kind, owner, dates, size,
// where it comes from, who it is visible to) and the count of each value. The same page serves a visitor, who is not
// signed in and sees only what is published (mockup: docs/mockup/public-access.html).

import { keepPreviousData, useQuery, useQueryClient } from '@tanstack/react-query'
import { ChevronDown, ChevronRight, Globe, Filter, PanelLeftClose, Search, Users } from 'lucide-react'
import { useEffect, useState, type CSSProperties, type MouseEvent, type PointerEvent as ReactPointerEvent, type ReactNode } from 'react'
import { api, errText, fmtBytes, fmtDate } from '../api.ts'
import type { HomeCatalog, HomeCatalogFacet, HomeCatalogItem, Session } from '../types.ts'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import AppIcon from './AppIcon.tsx'
import BboxMap from './BboxMap.tsx'
import type { Box } from './BboxMap.tsx'
import { useTenantCtx } from './core.ts'
import { t } from './i18n.ts'
import { Empty, FillPage, Loading } from './kit.tsx'
import { ViewSwitch } from './ListTable.tsx'
import ItemDetails from './ItemDetails.tsx'
import { Hero } from './OverviewKit.tsx'
import { usePublicRefresh } from './publicrefresh.ts'
import { to } from './router.ts'
import { PageRun } from './PageBlocks.tsx'
import PagePills from './PagePills.tsx'
import { useTenantPage } from './tenantpage.ts'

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
  /** values of the filters of an app, `field=value` */
  attr: string[]
  /** ranges of a number or date filter of an app, `field=from..to` */
  range: string[]
  /** boxes of a map filter of an app, `field=west,south,east,north` */
  bbox: string[]
  updated_days: string
  size: string
  sort: string
}

const NONE: Filters = { q: '', plugin: [], kind: [], owner: [], source: [], visibility: [], attr: [], range: [], bbox: [], updated_days: '', size: '', sort: 'updated' }
const LISTS = ['source', 'plugin', 'kind', 'owner', 'visibility'] as const

function query(f: Filters): string {
  const p = new URLSearchParams()
  if (f.q.trim()) p.set('q', f.q.trim())
  for (const k of LISTS) if (f[k].length) p.set(k, f[k].join(','))
  if (f.attr.length) p.set('attr', f.attr.join('|'))
  if (f.range.length) p.set('range', f.range.join('|'))
  if (f.bbox.length) p.set('bbox', f.bbox.join('|'))
  if (f.updated_days) p.set('updated_days', f.updated_days)
  if (f.size) p.set('size', f.size)
  if (f.sort !== 'updated') p.set('sort', f.sort)
  p.set('limit', '200')
  return p.toString()
}

const active = (f: Filters): number => LISTS.reduce((n, k) => n + f[k].length, 0) + f.attr.length + f.range.length + f.bbox.length + (f.q.trim() ? 1 : 0) + (f.updated_days ? 1 : 0) + (f.size ? 1 : 0)

/** The chosen values of a filter: the lists of the host, or the values `field=value` of an app's filter. */
function chosenOf(f: Filters, key: HomeCatalogFacet['key']): string[] {
  if (!key.startsWith('attr:')) return f[key as (typeof LISTS)[number]]
  const p = `${key.slice(5)}=`
  return f.attr.filter((x) => x.startsWith(p)).map((x) => x.slice(p.length))
}

/** The panels the kernel names itself for the fields of the metadata sheet (the host translates them). */
const KERNEL_GROUPS = ['Description', 'Licence', 'Contact', 'Time', 'Area', 'Metadata']

function facetTitle(facet: HomeCatalogFacet): string {
  // the labels of the apps come translated by the server; the ones of the sheet of the kernel are the host's
  if (facet.label) return facet.key.startsWith('attr:meta.') ? t(facet.label) : facet.label
  const key = facet.key as (typeof LISTS)[number]
  return { source: t('Source'), plugin: t('App'), kind: t('Kind'), owner: t('Owner'), visibility: t('Visibility of my items') }[key] ?? key
}

function valueLabel(key: HomeCatalogFacet['key'], v: { value: string; label: string }): string {
  if (key.startsWith('attr:')) return v.label === 'Yes' ? t('Yes') : v.label === 'No' ? t('No') : v.label
  if (key === 'source') return { mine: t('Mine'), shared: t('Shared with me'), public: t('Public') }[v.value] ?? v.label
  if (key === 'visibility') return { public: t('Public'), shared: t('Shared by me'), private: t('Only me') }[v.value] ?? v.label
  // the kind comes from the plugin as an identifier (`notes`): shown as a word
  if (key === 'kind') return v.label.charAt(0).toUpperCase() + v.label.slice(1)
  return v.label
}

/** «1 item» / «N items». */
const count = (n: number): string => (n === 1 ? t('1 item') : t('{n} items', { n }))

/** The entry of a range or box filter of `field` in `list` (`field=<value>`), or ''. */
const entryOf = (list: string[], field: string): string => list.find((x) => x.startsWith(`${field}=`))?.slice(field.length + 1) ?? ''
const withEntry = (list: string[], field: string, value: string): string[] => [...list.filter((x) => !x.startsWith(`${field}=`)), ...(value ? [`${field}=${value}`] : [])]

/** From and to of a number or a date; the smallest and largest there are are the hints. */
function RangeBody({ facet, f, set }: { facet: HomeCatalogFacet; f: Filters; set: (f: Filters) => void }) {
  const field = facet.key.slice(5)
  const [from, to] = entryOf(f.range, field).split('..')
  const type = facet.kind === 'date' ? 'date' : 'number'
  const put = (a: string, b: string) => set({ ...f, range: withEntry(f.range, field, a || b ? `${a}..${b}` : '') })
  return (
    <div className="grid grid-cols-2 gap-2" data-testid={`range-${field}`}>
      <label className="grid gap-0.5 text-xs text-muted-foreground">
        {t('From')}
        <Input type={type} value={from ?? ''} placeholder={facet.min} aria-label={`${facetTitle(facet)}: ${t('From')}`} data-testid={`range-${field}-from`} onChange={(e) => put(e.target.value, to ?? '')} />
      </label>
      <label className="grid gap-0.5 text-xs text-muted-foreground">
        {t('To')}
        <Input type={type} value={to ?? ''} placeholder={facet.max} aria-label={`${facetTitle(facet)}: ${t('To')}`} data-testid={`range-${field}-to`} onChange={(e) => put(from ?? '', e.target.value)} />
      </label>
    </div>
  )
}

/** The box of the map: west, south, east, north; what there is stays as a hint. */
function BboxBody({ facet, f, set }: { facet: HomeCatalogFacet; f: Filters; set: (f: Filters) => void }) {
  const field = facet.key.slice(5)
  const cur = entryOf(f.bbox, field).split(',')
  const nums = cur.map((x) => (x.trim() === '' ? NaN : Number(x)))
  const box = nums.length === 4 && nums.every(Number.isFinite) ? (nums as Box) : null
  return (
    <div className="grid gap-2" data-testid={`bbox-${field}`}>
      <BboxMap box={box} onChange={(b) => set({ ...f, bbox: withEntry(f.bbox, field, b ? b.join(',') : '') })} testid={`bbox-map-${field}`} />
    </div>
  )
}

/** The values of a filter with their count; tags have a search box, as there may be many. */
function ValuesBody({ facet, f, onToggle }: { facet: HomeCatalogFacet; f: Filters; onToggle: (key: HomeCatalogFacet['key'], value: string) => void }) {
  const [find, setFind] = useState('')
  const chosen = chosenOf(f, facet.key)
  // a value that was chosen stays on the list even when its count is zero, so it can be unticked
  const values = [...facet.values]
  for (const c of chosen) if (!values.some((v) => v.value === c)) values.push({ value: c, label: c, count: 0 })
  const shown = facet.kind === 'tags' && find.trim() ? values.filter((v) => v.label.toLowerCase().includes(find.trim().toLowerCase())) : values
  return (
    <>
      {facet.kind === 'tags' && values.length > 6 && <Input value={find} placeholder={t('Search…')} aria-label={`${facetTitle(facet)}: ${t('Search…')}`} data-testid={`tags-find-${facet.key.slice(5)}`} onChange={(e) => setFind(e.target.value)} />}
      <ul className="grid gap-1">
        {shown.map((v) => {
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
    </>
  )
}

/** A word to find in a text (the description of the sheet). */
function TextBody({ facet, f, set }: { facet: HomeCatalogFacet; f: Filters; set: (f: Filters) => void }) {
  const field = facet.key.slice(5)
  const value = chosenOf(f, facet.key)[0] ?? ''
  return (
    <Input value={value} placeholder={t('Search…')} aria-label={facetTitle(facet)} data-testid={`text-${field}`} onChange={(e) => set({ ...f, attr: [...f.attr.filter((x) => !x.startsWith(`${field}=`)), ...(e.target.value ? [`${field}=${e.target.value}`] : [])] })} />
  )
}

function FacetBody({ facet, f, set, onToggle }: { facet: HomeCatalogFacet; f: Filters; set: (f: Filters) => void; onToggle: (key: HomeCatalogFacet['key'], value: string) => void }) {
  if (facet.kind === 'number' || facet.kind === 'date') return <RangeBody facet={facet} f={f} set={set} />
  if (facet.kind === 'bbox') return <BboxBody facet={facet} f={f} set={set} />
  if (facet.kind === 'text') return <TextBody facet={facet} f={f} set={set} />
  return <ValuesBody facet={facet} f={f} onToggle={onToggle} />
}

const hasContent = (facet: HomeCatalogFacet, f: Filters): boolean =>
  facet.kind === 'text' || facet.kind === 'number' || facet.kind === 'date' || facet.kind === 'bbox' || facet.values.length > 0 || chosenOf(f, facet.key).length > 0

/** One filter, or several of an app that share a `group`, in one collapsible panel. */
function FacetGroup({ title, facets, f, set, onToggle }: { title: string; facets: HomeCatalogFacet[]; f: Filters; set: (f: Filters) => void; onToggle: (key: HomeCatalogFacet['key'], value: string) => void }) {
  // closed at first; what the person opens or closes is remembered for the next visit, by the name of the panel
  const memo = `msk.facet-open.${facets[0].group || facets[0].key}`
  const [open, setOpenState] = useState(() => {
    try {
      const v = localStorage.getItem(memo)
      // a panel with a filter on stays open, so the filter can be seen
      return v === null ? facets.some((x) => chosenOf(f, x.key).length > 0) : v === '1'
    } catch {
      return false
    }
  })
  const setOpen = (v: boolean) => {
    setOpenState(v)
    try {
      localStorage.setItem(memo, v ? '1' : '0')
    } catch {
      /* storage not available: the state lasts for the visit */
    }
  }
  const shown = facets.filter((x) => hasContent(x, f))
  if (shown.length === 0) return null
  return (
    <div className="grid gap-1 border-t pt-2" data-facet={facets[0].key} data-group={facets[0].group ?? undefined}>
      <button type="button" className="flex items-center justify-between text-xs font-semibold uppercase tracking-wide text-muted-foreground" aria-expanded={open} onClick={() => setOpen(!open)}>
        <span>{title}</span>
        {open ? <ChevronDown className="size-4 text-muted-foreground" /> : <ChevronRight className="size-4 text-muted-foreground" />}
      </button>
      {open && (
        <div className="grid gap-3">
          {shown.map((x) => (
            <div key={x.key} className="grid gap-1" data-facet-field={x.key}>
              {shown.length > 1 && <span className="text-xs font-medium">{facetTitle(x)}</span>}
              <FacetBody facet={x} f={f} set={set} onToggle={onToggle} />
            </div>
          ))}
        </div>
      )}
    </div>
  )
}

function Panel({ f, set, facets, open, width }: { f: Filters; set: (f: Filters) => void; facets: HomeCatalogFacet[]; open: boolean; width: number }) {
  const n = active(f)
  if (!open) return null
  const toggle = (key: HomeCatalogFacet['key'], value: string) => {
    if (key.startsWith('attr:')) {
      const e = `${key.slice(5)}=${value}`
      return set({ ...f, attr: f.attr.includes(e) ? f.attr.filter((x) => x !== e) : [...f.attr, e] })
    }
    const k = key as (typeof LISTS)[number]
    const next = f[k].includes(value) ? f[k].filter((x) => x !== value) : [...f[k], value]
    // the filters of an app belong to the one app chosen: another choice of apps drops them
    set({ ...f, [k]: next, ...(k === 'plugin' ? { attr: [], range: [], bbox: [] } : {}) })
  }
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
          <SelectTrigger className="w-full" aria-label={t('Sort')}>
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
      {facets
        // no Kind while every app has only one (it would repeat App); kept when a kind is chosen, to clear it
        .filter((x) => x.key !== 'kind' || f.kind.length > 0 || x.values.length > (facets.find((y) => y.key === 'plugin')?.values.length ?? 0))
        .reduce<HomeCatalogFacet[][]>((rows, x) => {
          // the filters of an app with the same group share a panel (the first one places it)
          const same = x.group ? rows.find((r) => r[0].group === x.group) : undefined
          if (same) same.push(x)
          else rows.push([x])
          return rows
        }, [])
        .map((row) => (
          <FacetGroup key={row[0].key} title={row[0].group ? (KERNEL_GROUPS.includes(row[0].group) ? t(row[0].group) : row[0].group) : facetTitle(row[0])} facets={row} f={f} set={set} onToggle={toggle} />
        ))}
      <div className="grid gap-1 border-t pt-2">
        <span className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">{t('Updated')}</span>
        <Select value={f.updated_days || 'any'} onValueChange={(v) => set({ ...f, updated_days: v === 'any' ? '' : v })}>
          <SelectTrigger className="w-full" aria-label={t('Updated')} data-testid="catalog-updated">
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
          <SelectTrigger className="w-full" aria-label={t('Size')}>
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

/** A description on at most three lines; cut, the pointer over it shows the whole text as a tooltip. */
function ClampedText({ text, className }: { text: string; className?: string }) {
  return (
    <p
      className={`line-clamp-3 break-words whitespace-pre-line ${className ?? ''}`}
      onPointerEnter={(e) => {
        const el = e.currentTarget
        if (el.scrollHeight > el.clientHeight + 1) el.title = text
        else el.removeAttribute('title')
      }}
    >
      {text}
    </p>
  )
}

function Tile({ item, slug, anonymous, view, onSelect, selected, eager }: { eager?: boolean; item: HomeCatalogItem; slug: string; anonymous: boolean; view: 'cards' | 'table'; onSelect: (id: string) => void; selected: boolean }) {
  // a click shows the details of the item; a click with a modifier key still goes to the item
  // the light of the card follows the pointer
  const spotlight = (e: ReactPointerEvent<HTMLLIElement>) => {
    const b = e.currentTarget.getBoundingClientRect()
    e.currentTarget.style.setProperty('--mx', `${e.clientX - b.left}px`)
    e.currentTarget.style.setProperty('--my', `${e.clientY - b.top}px`)
  }
  const pick = (e: MouseEvent<HTMLAnchorElement>) => {
    if (e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return
    e.preventDefault()
    onSelect(item.id)
  }
  // the picture of the item, unless it cannot be loaded: then the cover of the app
  const [broken, setBroken] = useState(false)
  // the picture fades in when it has loaded; until then a neutral skeleton shows, not the cover of the app
  const [loaded, setLoaded] = useState(false)
  // the name of the app in the language of the person (the catalog carries the one of the manifest)
  const appName = useTenantCtx(slug).data?.plugins.find((p) => p.id === item.plugin_id)?.label ?? item.plugin
  const kind = item.kind ? item.kind.charAt(0).toUpperCase() + item.kind.slice(1) : appName
  // the whole text of the card, for the tooltip: what is cut with an ellipsis can be read in full
  const full = [
    item.title || t('(untitled)'),
    [kind, item.size_bytes > 0 ? fmtBytes(item.size_bytes) : '', fmtDate(item.updated_at)].filter(Boolean).join(' · '),
    anonymous ? '' : item.owner,
  ]
    .filter(Boolean)
    .join('\n')
  if (view === 'cards') {
    // a cover in the colour of the app (the items have no picture of their own), the title, what it is and who owns it
    const hasPic = item.thumb && !broken
    let h = 0
    for (const ch of item.plugin_id) h = (h * 31 + ch.charCodeAt(0)) % 360
    return (
      <li className="msk-spot group relative rounded-[10px] bg-foreground/15 p-px hover:-translate-y-[3px] data-[selected=true]:-translate-y-[3px]" data-selected={selected} onPointerMove={spotlight} data-testid="catalog-tile" data-title={item.title}>
       <div className="relative flex h-full flex-col overflow-hidden rounded-[9px] bg-card">
        <div className="relative m-2.5 mb-0 flex h-[163px] flex-none items-center justify-center overflow-hidden rounded-md text-white" style={{ background: hasPic ? undefined : `hsl(${h} 65% 46%)` }}>
          {hasPic ? (
            <>
              {!loaded && <span aria-hidden="true" className="msk-shimmer absolute inset-0" data-testid="thumb-skeleton" />}
              <img
                src={`api/t/${enc(slug)}/resources/${item.id}/thumb?v=${enc(item.updated_at)}`}
                alt=""
                decoding="async"
                loading={eager ? 'eager' : 'lazy'}
                fetchPriority={eager ? 'high' : undefined}
                onLoad={() => setLoaded(true)}
                onError={() => setBroken(true)}
                className={`absolute inset-0 size-full object-cover transition duration-200 group-hover:scale-105 ${loaded ? 'opacity-100' : 'opacity-0'}`}
              />
            </>
          ) : (
            <>
              <span aria-hidden="true" className="absolute -top-8 -right-6 size-32 rounded-full bg-white/15" />
              <span aria-hidden="true" className="absolute -bottom-10 -left-8 size-28 rounded-full bg-black/10" />
              <svg aria-hidden="true" viewBox="0 0 200 60" preserveAspectRatio="none" className="pointer-events-none absolute inset-0 size-full opacity-20">
                {[0, 1, 2, 3].map((i) => (
                  <path key={i} d={`M-5 ${15 + i * 12} C 50 ${i * 8}, 110 ${40 + i * 4}, 205 ${20 + i * 10}`} fill="none" stroke="#fff" strokeWidth="0.8" />
                ))}
              </svg>
              <AppIcon id={item.plugin_id} name={item.icon_name ?? item.icon} className="relative size-14 drop-shadow transition duration-200 group-hover:scale-110" />
            </>
          )}
          <span className="absolute top-2.5 left-2.5 rounded-full bg-black/25 px-2.5 py-0.5 text-[11px] font-medium backdrop-blur-sm">{appName}</span>
          {!anonymous && item.mine && (item.public || item.shared_by_me) && (
            <span className="absolute bottom-2.5 left-2.5 flex gap-1">
              {item.public && (
                <span className="inline-flex items-center gap-1 rounded-full bg-white/90 px-2 py-0.5 text-[11px] font-semibold text-slate-800" title={t('Visible to everybody, also without signing in')}>
                  <Globe className="size-3" />
                  {t('Public (item)', { defaultValue: 'Public' })}
                </span>
              )}
              {item.shared_by_me && (
                <span className="inline-flex items-center gap-1 rounded-full bg-white/90 px-2 py-0.5 text-[11px] font-semibold text-slate-800" title={t('Shared privately with people or groups')}>
                  <Users className="size-3" />
                  {t('Shared (item)', { defaultValue: 'Shared' })}
                </span>
              )}
            </span>
          )}
        </div>
        <div className="flex min-w-0 flex-1 flex-col gap-1 px-3.5 pt-3 pb-3.5">
          <a href={to.item(slug, item.id)} onClick={pick} title={full} className="flex items-start gap-2 after:absolute after:inset-0 after:content-['']" aria-label={item.title || t('(untitled)')}>
            <AppIcon id={item.plugin_id} name={item.icon_name ?? item.icon} className="mt-0.5 size-4 shrink-0 text-primary" />
            <b className="line-clamp-2 min-w-0 text-base leading-snug font-semibold">{item.title || t('(untitled)')}</b>
          </a>
          {item.description && <ClampedText text={item.description} className="text-sm leading-snug text-muted-foreground" />}
          <div className="mt-auto flex items-center pt-1 gap-2 text-xs text-muted-foreground">
            <span className="min-w-0 flex-1 truncate">
              {kind}
              {item.size_bytes > 0 && <> · {fmtBytes(item.size_bytes)}</>} · {fmtDate(item.updated_at)}
            </span>
            {!anonymous && (
              <span className="inline-flex min-w-0 max-w-[45%] shrink-0 items-center gap-1.5 rounded-full bg-primary/10 py-0.5 pr-2.5 pl-0.5 font-medium text-primary-strong">
                <span aria-hidden="true" className="flex size-5 items-center justify-center rounded-full bg-primary/20 text-[10px] font-bold">
                  {(item.owner || '?').charAt(0).toUpperCase()}
                </span>
                <span className="min-w-0 truncate">{item.owner}</span>
              </span>
            )}
          </div>
        </div>
       </div>
      </li>
    )
  }
  return (
    <li className="relative flex items-center gap-3 px-3 py-2 pr-12 transition hover:bg-accent/50 data-[selected=true]:bg-accent max-[620px]:flex-wrap" data-selected={selected} data-testid="catalog-tile" data-title={item.title}>
      <a href={to.item(slug, item.id)} onClick={pick} title={full} className="flex min-w-0 flex-1 items-center gap-3 after:absolute after:inset-0 after:content-['']" aria-label={item.title || t('(untitled)')}>
        <span className="flex size-9 shrink-0 items-center justify-center overflow-hidden rounded-lg bg-primary/10 text-primary-strong">
          {item.thumb && !broken ? (
            <img src={`api/t/${enc(slug)}/resources/${item.id}/thumb?v=${enc(item.updated_at)}`} alt="" loading="lazy" onError={() => setBroken(true)} className="size-full object-cover" />
          ) : (
            <AppIcon id={item.plugin_id} name={item.icon_name ?? item.icon} className="size-5" />
          )}
        </span>
        <b className="truncate text-sm">{item.title || t('(untitled)')}</b>
      </a>
      <span className="w-72 shrink-0 truncate text-xs text-muted-foreground max-[820px]:hidden">
        {[appName, anonymous ? '' : item.owner, fmtDate(item.updated_at)].filter(Boolean).join(' · ')}
      </span>
      {!anonymous && item.mine && (
        <span className="flex flex-wrap gap-1">
          {item.public && (
            <Badge variant="secondary" className="gap-1" title={t('Visible to everybody, also without signing in')}>
              <Globe className="size-3" />
              {t('Public (item)', { defaultValue: 'Public' })}
            </Badge>
          )}
          {item.shared_by_me && (
            <Badge variant="outline" className="gap-1" title={t('Shared privately with people or groups')}>
              <Users className="size-3" />
              {t('Shared (item)', { defaultValue: 'Shared' })}
            </Badge>
          )}
        </span>
      )}
    </li>
  )
}

function Section({ title, sub, items, slug, anonymous, view, id, onSelect, selectedId }: { onSelect: (id: string) => void; selectedId: string | null; title: string; sub?: string; items: HomeCatalogItem[]; slug: string; anonymous: boolean; view: 'cards' | 'table'; id: string }) {
  if (items.length === 0) return null
  return (
    <section aria-labelledby={id} data-section={id} className="grid gap-2">
      <div className={anonymous ? 'sr-only' : 'flex items-baseline gap-2'}>
        <h2 id={id} className="text-base font-semibold">
          {title}
        </h2>
        <span className="text-xs text-muted-foreground">{[count(items.length), sub].filter(Boolean).join(' · ')}</span>
      </div>
      <ul className={view === 'cards' ? 'grid grid-cols-[repeat(auto-fill,min(284px,100%))] justify-start gap-5' : 'divide-y overflow-hidden rounded-lg border bg-card'}>
        {items.map((i, n) => (
          <Tile key={i.id} eager={n < 8} item={i} slug={slug} anonymous={anonymous} view={view} onSelect={onSelect} selected={i.id === selectedId} />
        ))}
      </ul>
    </section>
  )
}

/** The top of the Home: what the page shows and what the person can do with it (the strip of the overviews, inset). */
function CatalogHero({ anonymous, name, slug, pg }: { anonymous: boolean; name: string; slug: string; pg: ReturnType<typeof useTenantPage> }) {
  return (
    <div className="shrink-0 px-6 pt-6 pb-4 max-[620px]:px-4 max-[620px]:pt-4" data-testid="catalog-hero">
      <h1 className="sr-only">{t('Overview')}</h1>
      <div className="mb-4 empty:hidden">
        <PagePills slug={slug} current="home" />
      </div>
      {pg.intro && <Hero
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
      />}
      <div className={pg.intro ? 'mt-4 empty:hidden' : 'empty:hidden'}>
        <PageRun page={pg.before} at={0} testid="tenant-page-home" />
      </div>
    </div>
  )
}

export default function CatalogHome({ session, slug, head }: { session: Session; slug: string; head?: ReactNode }) {
  const ctx = useTenantCtx(slug)
  const pg = useTenantPage(slug, 'home')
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
  const [sel, setSel] = useState<string | null>(null)
  const refreshHome = usePublicRefresh(slug)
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
  // the apps of the filter by the name the person sees on the cards (the tenant's translated label), not the manifest's
  const plugins = ctx.data?.plugins
  const appFacets = (c?.facets ?? []).map((x) => (x.key === 'plugin' ? { ...x, values: x.values.map((v) => ({ ...v, label: plugins?.find((p) => p.id === v.value)?.label ?? v.label })) } : x))
  const sec = { slug, anonymous, view, onSelect: setSel, selectedId: sel }
  const selected = items.find((i) => i.id === sel) ?? null
  const total = c?.total ?? items.length
  const what = anonymous ? t('Public items of this workspace') : t('Your items, the ones shared with you and the public ones')
  return (
    <div data-testid="catalog-home">
      <FillPage>
        {head && <div className="shrink-0 px-6 pt-4 max-[620px]:px-4">{head}</div>}
        <CatalogHero anonymous={anonymous} name={ctx.data?.tenant.name ?? slug} slug={slug} pg={pg} />
        <div className="flex min-h-0 flex-1 px-6 pb-6 max-[620px]:px-4 max-[620px]:pb-4" data-block={pg.slotAt >= 0 ? pg.slotAt : undefined}>
         <div className="relative flex min-h-0 min-w-0 flex-1 overflow-hidden rounded-xl border bg-card max-[820px]:flex-col">
          <Panel f={f} set={setF} facets={appFacets} open={open} width={width} />
          {open && <Resizer width={width} onChange={setWidth} />}
          {selected && <ItemDetails key={selected.id} item={selected} slug={slug} anonymous={anonymous} publishing={publishing} width={width} refresh={refreshHome} onClose={() => setSel(null)} />}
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
      {pg.after.blocks.length > 0 && (
        <div className="px-6 pb-6 max-[620px]:px-4">
          <PageRun page={pg.after} at={pg.offset} testid="tenant-page-home-after" />
        </div>
      )}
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
