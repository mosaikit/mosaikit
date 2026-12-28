// Building blocks of the pages (docs/refactoring-ui.md §9): header with breadcrumb, status badge, a
// single primary action and the «⋯» menu; page with sections (settings) or tabs (detail of an
// object); save bar only with changes; settings managed by the platform; dialogs
// with a form, empty and loading states.

import { Fragment, useEffect, useRef, useState, useSyncExternalStore, type FormEvent, type ReactNode, type RefObject } from 'react'
import { ChevronRight, Loader2, Lock, MoreHorizontal, PanelLeftClose, PanelLeftOpen } from 'lucide-react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { cn } from '@/lib/utils'
import type { PluginKpi } from '../types.ts'
import { t } from './i18n.ts'
import { go } from './router.ts'
import { EmptyArt, type ArtName } from './EmptyArt.tsx'
import { ListTable } from './ListTable.tsx'

export interface Crumb {
  label: string
  href?: string
}

/** The subsection selected in the page (the `Sections` of the page say it): the header shows it after the title,
 *  «Page › Subsection», so that both are always in sight. */
let headerSection: string | null = null
const sectionListeners = new Set<() => void>()
function setHeaderSection(v: string | null) {
  if (headerSection === v) return
  headerSection = v
  sectionListeners.forEach((l) => l())
}
const useHeaderSection = () =>
  useSyncExternalStore(
    (l) => (sectionListeners.add(l), () => void sectionListeners.delete(l)),
    () => headerSection,
  )

/** The list of sections of a page can be folded away to give the content the whole width (the choice is kept). */
const FOLD_KEY = 'msk_sections_folded'
let folded = (() => {
  try {
    return localStorage.getItem(FOLD_KEY) === '1'
  } catch {
    return false
  }
})()
const foldListeners = new Set<() => void>()
function setFolded(v: boolean) {
  folded = v
  try {
    localStorage.setItem(FOLD_KEY, v ? '1' : '0')
  } catch {
    /* storage not available */
  }
  foldListeners.forEach((l) => l())
}
const useFolded = () =>
  useSyncExternalStore(
    (l) => (foldListeners.add(l), () => void foldListeners.delete(l)),
    () => folded,
  )

/** Header of the page: breadcrumb, title with the status badge, a single primary action and,
 *  in the «⋯» menu, the other actions and the change of state (DropdownMenu items). */
export function PageHeader({ title, section: own, sub, crumbs, badge, lead, bar, filter, actions, more }: { title: string; section?: string; sub?: ReactNode; crumbs?: Crumb[]; badge?: ReactNode; lead?: ReactNode; bar?: ReactNode; filter?: ReactNode; actions?: ReactNode; more?: ReactNode }) {
  const stored = useHeaderSection()
  const fold = useFolded()
  // the subsection selected in the page (given, or announced by its `Sections`)
  const section = own ?? stored
  // a page with a list of sections (`Sections`): the header is split like the page, the name of the page over the list and the section over the content
  const split = own === undefined && !!stored && !fold
  // the height of the header is the offset of what is pinned under it (--msk-head)
  const box = useRef<HTMLDivElement>(null)
  useEffect(() => {
    const el = box.current
    if (!el || typeof ResizeObserver === 'undefined') return
    const set = () => document.documentElement.style.setProperty('--msk-head', `${Math.round(el.getBoundingClientRect().height)}px`)
    set()
    const ro = new ResizeObserver(set)
    ro.observe(el)
    return () => {
      ro.disconnect()
      document.documentElement.style.removeProperty('--msk-head')
    }
  }, [])
  return (
    // under the band, and it stays there while the page scrolls
    <div ref={box} data-tour="page-header" className={cn('msk-page-header sticky top-(--msk-top) z-10 flex min-h-(--msk-head) flex-wrap items-center border-b bg-background', split ? 'items-stretch' : 'gap-3 px-6 py-2 max-[620px]:px-4')}>
      {split && (
        <div className="flex w-60 shrink-0 items-center gap-2 border-r bg-pane px-6 py-2 max-[760px]:w-auto max-[760px]:border-r-0 max-[760px]:bg-transparent max-[760px]:pr-0 max-[620px]:px-4">
          <h1 className="truncate text-base font-semibold max-[760px]:font-medium max-[760px]:text-muted-foreground">{title}</h1>
          {badge}
        </div>
      )}
      <div className={split ? 'flex min-w-0 flex-1 flex-wrap items-center gap-3 px-6 py-2 max-[760px]:pl-2 max-[620px]:px-4' : 'contents'}>
      {own === undefined && !!stored && (
        <Button variant="ghost" size="icon" className="-ml-2 size-8 shrink-0 max-[760px]:hidden" data-testid="sections-fold" aria-expanded={!fold} aria-label={fold ? t('Show the sections') : t('Hide the sections')} title={fold ? t('Show the sections') : t('Hide the sections')} onClick={() => setFolded(!fold)}>
          {fold ? <PanelLeftOpen /> : <PanelLeftClose />}
        </Button>
      )}
      {lead}
      <div className="min-w-0 flex-1">
        {crumbs && crumbs.length > 0 && (
          <nav aria-label={t('Breadcrumb')} className="mb-0.5 flex min-w-0 items-center gap-1 text-xs text-muted-foreground">
            {crumbs.map((c, i) => (
              <span key={i} className="flex min-w-0 items-center gap-1">
                {c.href ? (
                  <a href={c.href} className="truncate hover:text-foreground hover:underline">
                    {c.label}
                  </a>
                ) : (
                  <span className="truncate">{c.label}</span>
                )}
                <ChevronRight className="size-3 shrink-0" />
              </span>
            ))}
          </nav>
        )}
        <div className="flex min-w-0 items-center gap-2">
          {split ? (
            <>
              <span className="hidden shrink-0 text-base text-muted-foreground max-[760px]:inline" aria-hidden="true">
                ›
              </span>
              <span data-testid="header-section" className="min-w-0 truncate text-base font-semibold">
                {section}
              </span>
            </>
          ) : (
            <h1 className={cn('truncate text-base font-semibold', section && 'min-w-0 shrink font-medium text-muted-foreground')}>{title}</h1>
          )}
          {section && !split && (
            <>
              <span className="shrink-0 text-base text-muted-foreground" aria-hidden="true">
                ›
              </span>
              <span data-testid="header-section" className="min-w-0 truncate text-base font-semibold">
                {section}
              </span>
            </>
          )}
          {!split && badge}
        </div>
        {sub && <p className="truncate text-xs text-muted-foreground">{sub}</p>}
      </div>
      {bar}
      {(filter || actions || more) && (
        <div data-tour="page-actions" className="flex flex-wrap items-center gap-2">
          {filter}
          {actions}
          {more && (
            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button variant="outline" size="icon" aria-label={t('More actions')}>
                  <MoreHorizontal />
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end" className="w-56">
                {more}
              </DropdownMenuContent>
            </DropdownMenu>
          )}
        </div>
      )}
      </div>
    </div>
  )
}

/** Horizontal tabs of the detail of an object (person, group, tenant, plugin). */
export function Tabs({ tabs, current, href }: { tabs: { id: string; label: string; count?: number; testid?: string }[]; current: string; href: (id: string) => string }) {
  return (
    <nav aria-label={t('Tabs')} className="msk-tabs sticky top-[calc(var(--msk-top)+var(--msk-head))] z-[9] flex gap-1 overflow-x-auto border-b bg-background px-6 max-[620px]:px-4">
      {tabs.map((t) => (
        <a
          key={t.id}
          href={href(t.id)}
          data-testid={t.testid}
          aria-current={t.id === current ? 'page' : undefined}
          className={cn(
            'msk-tab relative flex h-10 shrink-0 items-center gap-1.5 px-3 text-sm text-muted-foreground hover:text-foreground',
            t.id === current && "font-medium text-foreground after:absolute after:inset-x-2 after:bottom-0 after:h-0.5 after:rounded-full after:bg-primary after:content-['']",
          )}
        >
          {t.label}
          {t.count != null && <span className="text-xs tabular-nums">{t.count}</span>}
        </a>
      ))}
    </nav>
  )
}

/** Pill filters above a list («Show: All · Public»). */
/** `first`: the row opens its page (first child of the padded content): it sits right under the header and stays there.
 *  `plain`: a row inside a bar with other things (a selection bar beside it): it is not pinned, so it never covers them. */
export function Pills({ items, value, onChange, label = t('Show'), first, plain }: { items: { id: string; label: string; count?: number }[]; value: string; onChange: (id: string) => void; label?: string; first?: boolean; plain?: boolean }) {
  return (
    <div role="radiogroup" aria-label={label} className={cn('msk-pills -mx-1 flex flex-wrap items-center gap-1.5 px-1 py-1.5', plain ? 'bg-transparent' : 'sticky top-[calc(var(--msk-top)+var(--msk-head))] z-[5] bg-background', first && 'msk-pills-top')}>
      <span className="mr-1 text-xs text-muted-foreground">{label}</span>
      {items.map((it) => (
        <button
          key={it.id}
          type="button"
          role="radio"
          aria-checked={it.id === value}
          onClick={() => onChange(it.id)}
          className={cn(
            'h-7 rounded-full border px-3 text-xs outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring',
            it.id === value && 'border-primary bg-primary text-primary-foreground hover:bg-primary',
          )}
        >
          {it.label}
          {it.count != null && <span className={cn("ml-1.5 tabular-nums", it.id !== value && "opacity-80")}>{it.count}</span>}
        </button>
      ))}
    </div>
  )
}

/** «Unsaved changes» bar: it appears only when something changed. */
export function SaveBar({ dirty, busy, onSave, onCancel }: { dirty: boolean; busy?: boolean; onSave: () => void; onCancel: () => void }) {
  if (!dirty) return null
  return (
    <div role="region" aria-label={t('Unsaved changes')} className="sticky bottom-0 z-10 -mx-6 mt-6 flex items-center gap-3 border-t bg-background/95 px-6 py-3 backdrop-blur max-[620px]:-mx-4 max-[620px]:px-4">
      {/* at the left: the messages (toasts) come at the bottom right and must not cover the buttons */}
      <span className="text-sm font-medium">{t('Unsaved changes')}</span>
      <Button variant="outline" onClick={onCancel} disabled={busy}>
        {t('Cancel')}
      </Button>
      <Button onClick={onSave} disabled={busy}>
        {busy && <Loader2 className="animate-spin" />}
        {t('Save')}
      </Button>
    </div>
  )
}

/** A setting managed by the platform: the value read only, with the padlock. */
export function Locked({ label, value, hint }: { label: string; value: ReactNode; hint?: ReactNode }) {
  return (
    <div className="flex items-start justify-between gap-4 rounded-lg border bg-muted/40 p-3">
      <span className="min-w-0">
        <b className="block text-sm">{label}</b>
        <span className="text-sm">{value}</span>
        {hint && <span className="block text-xs text-muted-foreground">{hint}</span>}
      </span>
      <Badge variant="secondary" className="shrink-0 gap-1 font-normal">
        <Lock className="size-3" />
        {t('Managed by the Administrator')}
      </Badge>
    </div>
  )
}

export interface Section {
  id: string
  label: string
  icon: ReactNode
  count?: number
  /** group heading before the section */
  group?: string
}

/** A page with sections: the list on the left (a drop-down menu on the phone), one section at a time. */
export function Sections({ sections, current, href, children }: { sections: Section[]; current: string; href: (id: string) => string; children: ReactNode }) {
  const label = sections.find((x) => x.id === current)?.label ?? null
  const fold = useFolded()
  useEffect(() => {
    setHeaderSection(label)
    return () => setHeaderSection(null)
  }, [label])
  return (
    <div className="flex min-h-0 flex-1 max-[760px]:flex-col">
      <nav
        data-tour="sections"
        aria-label={t('Sections')}
        // the list of sections stays where it is while the page scrolls; if it does not fit it scrolls by itself
        className={cn(fold && 'min-[761px]:hidden', 'msk-hoverscroll sticky top-[calc(var(--msk-top)+var(--msk-head))] h-[calc(100svh-var(--msk-top)-var(--msk-head))] w-60 shrink-0 self-start overflow-y-auto border-r bg-pane p-3 max-[760px]:static max-[760px]:self-stretch max-[760px]:h-auto max-[760px]:w-auto max-[760px]:border-r-0 max-[760px]:border-b')}
      >
        <div className="hidden max-[760px]:block">
          <Select value={current} onValueChange={(v) => go(href(v))}>
            <SelectTrigger className="w-full bg-background" aria-label={t('Section')}>
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {sections.map((s) => (
                <SelectItem key={s.id} value={s.id}>
                  {s.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
        <ul className="grid gap-0.5 max-[760px]:hidden">
          {sections.map((s) => (
            <li key={s.id}>
              {s.group && <div className="px-3 pt-3 pb-1 text-[11px] font-semibold tracking-wide text-muted-foreground uppercase first:pt-0">{s.group}</div>}
              <a
                href={href(s.id)}
                aria-current={s.id === current ? 'page' : undefined}
                className={cn(
                  'flex h-9 items-center gap-2.5 rounded-md px-3 text-sm text-foreground/85 hover:bg-accent [&>svg]:size-4 [&>svg]:shrink-0',
                  // under a group heading the sections are indented
                  sections.some((x) => x.group) && 'pl-7',
                  s.id === current && 'bg-primary/10 font-medium text-primary-strong hover:bg-primary/10',
                )}
              >
                {s.icon}
                <span className="flex-1 truncate">{s.label}</span>
                {s.count != null && <span className="text-xs text-muted-foreground tabular-nums">{s.count}</span>}
              </a>
            </li>
          ))}
        </ul>
      </nav>
      <div className="min-w-0 flex-1 overflow-x-clip p-6 max-[620px]:p-4 [&>.grid]:grid-cols-[minmax(0,1fr)] [&_[data-slot=card]]:min-w-0">{children}</div>
    </div>
  )
}

/** The foot of a long list: how many rows are shown of how many. The next page loads by itself when
 *  the foot comes into view (infinite scroll); «Load more» stays for the keyboard and for browsers
 *  without IntersectionObserver. */
export function MoreRows({ shown, total, more, loading, onMore, label, inTable }: { shown: number; total: number | null; more: boolean; loading?: boolean; onMore: () => void; label?: string; inTable?: boolean }) {
  const foot = useRef<HTMLElement>(null)
  const act = useRef(onMore)
  useEffect(() => {
    act.current = onMore
  })
  useEffect(() => {
    const el = foot.current
    if (!el || !more || loading || typeof IntersectionObserver === 'undefined') return
    // inside a page that scrolls its list, the list is the root (the window does not scroll)
    const root = el.closest('[data-listscroll]')
    const io = new IntersectionObserver((e) => e.some((x) => x.isIntersecting) && act.current(), { root, rootMargin: '200px' })
    io.observe(el)
    return () => io.disconnect()
    // a page that arrived and left the foot in view must ask for the next: observe again
  }, [more, loading, shown])
  if (total === 0) return null
  const body = (
    <>
      <span className="tabular-nums">
        {total === null ? t('{shown} loaded', { shown: String(shown) }) : t('{shown} of {total}', { shown: String(shown), total: String(total) })}
      </span>
      {more && (
        <Button variant="outline" size="sm" disabled={loading} onClick={onMore}>
          {loading && <Loader2 className="animate-spin" />}
          {label ?? t('Load more')}
        </Button>
      )}
    </>
  )
  const cls = 'flex flex-wrap items-center justify-center gap-3 py-2 text-sm text-muted-foreground'
  // in a table the foot is the last row of the rows that scroll: it comes into view only at their end
  return inTable ? (
    <tr ref={foot as RefObject<HTMLTableRowElement>} role="row" data-foot style={{ gridColumn: '1 / -1' }}>
      <td role="cell" className={cls} style={{ gridColumn: '1 / -1' }}>
        {body}
      </td>
    </tr>
  ) : (
    <div ref={foot as RefObject<HTMLDivElement>} className={cls}>
      {body}
    </div>
  )
}

/** A page whose main part is a list or a table: it never scrolls itself. The header (and the filters) stay on
 *  top, the list (`FillBody`) takes the rest of the height and scrolls inside. */
export function FillPage({ children }: { children: ReactNode }) {
  return <div className="msk-fill flex h-[calc(100svh-var(--msk-top))] min-h-0 flex-col overflow-hidden">{children}</div>
}

/** The scrolling part of a `FillPage`: the tables inside keep their header row in sight and the foot of a
 *  list (`MoreRows`) loads more when it comes into view here. */
export function FillBody({ className, children }: { className?: string; children: ReactNode }) {
  return (
    <div data-listscroll className={cn('msk-listscroll min-h-0 min-w-0 flex-1 overflow-auto', className)}>
      {children}
    </div>
  )
}

/** A list that is already whole in memory, shown a page at a time: the first `step` rows, then more as the foot comes
 *  into view (or by the button), with the count «shown of total». It starts again from the first page when the
 *  list changes (another filter). No foot when everything fits in the first page. */
export function Sliced<T>({ items, step = 50, children }: { items: T[]; step?: number; children: (rows: T[]) => ReactNode }) {
  const [n, setN] = useState(step)
  const [prev, setPrev] = useState(items.length)
  // the list shrank or grew by a filter: back to the first page
  if (prev !== items.length) {
    setPrev(items.length)
    if (items.length < n) setN(step)
  }
  const rows = items.slice(0, n)
  return (
    <>
      {children(rows)}
      {items.length > step && <MoreRows shown={rows.length} total={items.length} more={rows.length < items.length} onMore={() => setN((x) => x + step)} />}
    </>
  )
}

/** With a whole page selected and more rows matching: «Select all N». The selection then holds every
 *  row of the filter (up to 10,000), loaded or not; the actions apply to all of them. */
export function SelectAllRows({ selected, total, onAll }: { selected: number; total: number; onAll: () => Promise<void> }) {
  const [busy, setBusy] = useState(false)
  if (selected >= total) return null
  return (
    <Button
      variant="link"
      size="sm"
      className="h-auto p-0"
      disabled={busy}
      onClick={() => {
        setBusy(true)
        void onAll().finally(() => setBusy(false))
      }}
    >
      {t('Select all {total}', { total: String(total) })}
    </Button>
  )
}

export function Loading() {
  return (
    <div className="flex flex-1 items-center justify-center p-10 text-muted-foreground">
      <Loader2 className="size-5 animate-spin" />
    </div>
  )
}

/** A page or list with nothing in it. With `art` it is the illustrated empty state of Mosaikit (rule «Empty states»):
 *  centred in the content area, a picture, a bold title, a short grey text and the buttons of what to do (the primary
 *  action of the page is repeated here). With `filtered` it is the small plain message of a filter that matches nothing,
 *  with «Clear filters» when `onClear` is given. `compact` (with `art`) is the small variant for a widget, a card or a
 *  section of a page that has other things in it: small picture, title, one line of text, the action; not centred in the
 *  area. Without either it is the plain box (errors, reserved pages). */
export function Empty({ icon, art, title, children, actions, filtered, onClear, compact }: { icon?: ReactNode; art?: ArtName; title: string; children?: ReactNode; actions?: ReactNode; filtered?: boolean; onClear?: () => void; compact?: boolean }) {
  if (filtered)
    return (
      <div role="status" data-testid="empty-filtered" className="flex flex-wrap items-center justify-center gap-2 p-8 text-center text-sm text-muted-foreground">
        <span>{title}</span>
        {onClear && (
          <Button variant="link" size="sm" onClick={onClear}>
            {t('Clear filters')}
          </Button>
        )}
      </div>
    )
  if (art && compact)
    return (
      <section data-testid="empty-compact" className="flex flex-col items-center justify-center gap-1 px-4 py-5 text-center">
        <EmptyArt name={art} className="h-16 w-24" />
        <h3 className="text-sm font-semibold">{title}</h3>
        {children && <div className="max-w-md text-xs text-muted-foreground">{children}</div>}
        {actions && <div className="mt-1 flex flex-wrap items-center justify-center gap-2">{actions}</div>}
      </section>
    )
  if (art)
    return (
      <section data-testid="empty-state" className="flex min-h-64 flex-1 flex-col items-center justify-center gap-2 px-6 py-8 text-center">
        <EmptyArt name={art} />
        <h2 className="text-lg font-semibold">{title}</h2>
        {children && <div className="max-w-md text-sm text-muted-foreground">{children}</div>}
        {actions && <div className="mt-2 flex flex-wrap items-center justify-center gap-2">{actions}</div>}
      </section>
    )
  return (
    <div className="flex flex-col items-center gap-2 rounded-xl border border-dashed p-10 text-center text-sm text-muted-foreground [&>svg]:size-7">
      {icon}
      <b className="text-foreground">{title}</b>
      {children}
    </div>
  )
}

export function ErrorBox({ error }: { error: unknown }) {
  return <p className="rounded-md border border-destructive/30 bg-destructive/5 p-3 text-sm text-destructive">{error instanceof Error ? error.message : String(error)}</p>
}

export function StatusBadge({ status }: { status: string }) {
  const map: Record<string, [string, string]> = {
    active: [t('active'), 'bg-ok/10 text-ok'],
    suspended: [t('suspended'), 'bg-destructive/10 text-destructive dark:text-red-300'],
    disabled: [t('disabled'), 'bg-destructive/10 text-destructive dark:text-red-300'],
    pending: [t('pending'), 'bg-warn/10 text-warn'],
    installed: [t('installed'), 'bg-warn/10 text-warn'],
    blocked: [t('blocked'), 'bg-destructive/10 text-destructive dark:text-red-300'],
  }
  const [label, cls] = map[status] ?? [status, '']
  return (
    <Badge variant="secondary" className={cn('font-normal', cls)}>
      {label}
    </Badge>
  )
}

export interface FieldDef {
  name: string
  label: string
  type?: 'text' | 'password' | 'number' | 'email'
  required?: boolean
  hint?: string
  options?: [string, string][]
  initial?: string
  /** minimum length of a password (default: none) */
  min?: number
  /** a password asked twice, with the bar of its strength */
  repeat?: boolean
}

/** Strength of a password, 0 (empty) to 4: length and variety of characters, and a penalty for repeated ones. */
function passwordScore(p: string): number {
  if (!p) return 0
  let s = 0
  if (p.length >= 8) s++
  if (p.length >= 12) s++
  if (/[a-z]/.test(p) && /[A-Z]/.test(p)) s++
  if (/\d/.test(p)) s++
  if (/[^A-Za-z0-9]/.test(p)) s++
  if (p.length >= 16) s++
  if (new Set(p).size < 5) s = Math.min(s, 1)
  return Math.max(1, Math.min(4, Math.ceil(s * 0.7)))
}

/** The bar and the word of the strength of a password. */
export function PasswordStrength({ value }: { value: string }) {
  const score = passwordScore(value)
  const label = ['', t('Weak'), t('Fair'), t('Good'), t('Strong')][score]
  const color = ['bg-muted', 'bg-destructive', 'bg-warn', 'bg-primary/70', 'bg-primary'][score]
  return (
    <div className="grid gap-1" aria-live="polite">
      <div className="flex gap-1" aria-hidden="true">
        {[1, 2, 3, 4].map((i) => (
          <span key={i} className={cn('h-1.5 flex-1 rounded-full', i <= score ? color : 'bg-muted')} />
        ))}
      </div>
      <p className="text-xs text-muted-foreground">
        {t('Password strength')}: <b className="text-foreground">{value ? label : '—'}</b>
      </p>
    </div>
  )
}

const REPEAT = '__repeat'

/** A dialog with a form: the fields are text, password or a choice. */
export function FormDialog({
  open,
  onOpenChange,
  title,
  description,
  fields,
  submit,
  onSubmit,
}: {
  open: boolean
  onOpenChange: (v: boolean) => void
  title: string
  description?: string
  fields: FieldDef[]
  submit: string
  onSubmit: (v: Record<string, string>) => Promise<unknown>
}) {
  const init = () => Object.fromEntries(fields.map((f) => [f.name, f.initial ?? (f.options ? f.options[0][0] : '')]))
  const [v, setV] = useState<Record<string, string>>(init)
  const [busy, setBusy] = useState(false)
  // fields the person has left, and whether the button was pressed: only then an error is shown
  const [touched, setTouched] = useState<Set<string>>(new Set())
  const [tried, setTried] = useState(false)
  const reset = () => {
    setV(init())
    setTouched(new Set())
    setTried(false)
  }
  // what is missing or wrong, by field (the repeat of a password is `<name>__repeat`)
  const errs: Record<string, string> = {}
  for (const f of fields) {
    const val = v[f.name] ?? ''
    if (f.options) continue
    if (f.required && !val.trim()) errs[f.name] = t('This field is required')
    else if (f.type === 'email' && val.trim() && !/^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(val.trim())) errs[f.name] = t('Enter a valid email address, like name@example.org')
    else if (f.min && val && val.length < f.min) errs[f.name] = t('Use at least {n} characters', { n: f.min })
    if (f.repeat) {
      const r = v[f.name + REPEAT] ?? ''
      if (f.required && !r) errs[f.name + REPEAT] = t('This field is required')
      else if (r !== val) errs[f.name + REPEAT] = t('The two passwords are not the same')
    }
  }
  const shown = (k: string) => (errs[k] && (tried || touched.has(k)) ? errs[k] : undefined)
  const touch = (k: string) => setTouched((s) => new Set(s).add(k))
  async function send(e: FormEvent) {
    e.preventDefault()
    const first = Object.keys(errs)[0]
    if (first) {
      setTried(true)
      e.currentTarget.querySelector<HTMLElement>(`[name="${first}"]`)?.focus()
      return
    }
    setBusy(true)
    try {
      await onSubmit(Object.fromEntries(Object.entries(v).filter(([k]) => !k.endsWith(REPEAT))))
      onOpenChange(false)
      reset()
    } catch {
      /* the caller shows the error message (toast) */
    } finally {
      setBusy(false)
    }
  }
  return (
    <Dialog
      open={open}
      onOpenChange={(o) => {
        if (o) reset()
        onOpenChange(o)
      }}
    >
      <DialogContent>
        <form onSubmit={(e) => void send(e)} noValidate className="grid gap-4">
          <DialogHeader>
            <DialogTitle>{title}</DialogTitle>
            {description && <DialogDescription>{description}</DialogDescription>}
          </DialogHeader>
          {fields.some((f) => f.required) && <p className="text-xs text-muted-foreground">{t('Fields marked with * are required.')}</p>}
          {fields.map((f) => (
            <Fragment key={f.name}>
            <div className="grid gap-1.5">
              <Label htmlFor={`f-${f.name}`} className={f.required ? "after:ml-1 after:text-destructive after:content-['*']" : undefined}>
                {f.label}
              </Label>
              {f.options ? (
                <Select value={v[f.name]} onValueChange={(x) => setV({ ...v, [f.name]: x })}>
                  <SelectTrigger id={`f-${f.name}`} className="w-full">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {f.options.map(([val, lab]) => (
                      <SelectItem key={val} value={val}>
                        {lab}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              ) : (
                <Input
                  id={`f-${f.name}`}
                  name={f.name}
                  type={f.type ?? 'text'}
                  autoComplete={f.type === 'password' ? 'new-password' : 'off'}
                  aria-required={f.required}
                  aria-invalid={shown(f.name) ? true : undefined}
                  onBlur={() => touch(f.name)}
                  value={v[f.name] ?? ''}
                  onChange={(e) => setV({ ...v, [f.name]: e.target.value })}
                />
              )}
              {shown(f.name) ? (
                <p role="alert" className="text-xs text-destructive">
                  {shown(f.name)}
                </p>
              ) : (
                f.hint && <p className="text-xs text-muted-foreground">{f.hint}</p>
              )}
            </div>
            {f.repeat && (
              <>
                <PasswordStrength value={v[f.name] ?? ''} />
                <div className="grid gap-1.5">
                  <Label htmlFor={`f-${f.name}${REPEAT}`} className="after:ml-1 after:text-destructive after:content-['*']">
                    {t('Repeat the password')}
                  </Label>
                  <Input
                    id={`f-${f.name}${REPEAT}`}
                    name={f.name + REPEAT}
                    type="password"
                    autoComplete="new-password"
                    aria-required
                    aria-invalid={shown(f.name + REPEAT) ? true : undefined}
                    onBlur={() => touch(f.name + REPEAT)}
                    value={v[f.name + REPEAT] ?? ''}
                    onChange={(e) => setV({ ...v, [f.name + REPEAT]: e.target.value })}
                  />
                  {shown(f.name + REPEAT) && (
                    <p role="alert" className="text-xs text-destructive">
                      {shown(f.name + REPEAT)}
                    </p>
                  )}
                </div>
              </>
            )}
            </Fragment>
          ))}
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => onOpenChange(false)}>
              {t('Cancel')}
            </Button>
            <Button type="submit" disabled={busy}>
              {busy && <Loader2 className="animate-spin" />}
              {submit}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  )
}

export function Kpi({ label, value, hint, onClick }: { label: string; value: ReactNode; hint?: ReactNode; onClick?: () => void }) {
  const body = (
    <>
      <span className="text-xs text-muted-foreground">{label}</span>
      <b className="text-2xl font-semibold tabular-nums">{value}</b>
      {hint && <span className="text-xs text-muted-foreground">{hint}</span>}
    </>
  )
  const cls = 'flex flex-col gap-1 rounded-xl border bg-card p-4 text-left'
  return onClick ? (
    <button type="button" onClick={onClick} className={cn(cls, 'hover:border-primary/50 hover:bg-accent/40')}>
      {body}
    </button>
  ) : (
    <div className={cls}>{body}</div>
  )
}

/** A table of any rows (the KPIs of the plugins): the columns are the keys of the first row. */
export function DataTable({ rows, label, columns = {} }: { rows: Record<string, unknown>[]; label?: string; columns?: Record<string, string> }) {
  if (!rows.length) return <p className="text-sm text-muted-foreground">{t('No data.')}</p>
  const cols = Object.keys(rows[0])
  const val = (r: Record<string, unknown>, c: string) => (r[c] === null || r[c] === undefined ? null : typeof r[c] === 'number' ? (r[c] as number) : String(r[c]))
  return (
    <ListTable
      label={label ?? t('Data')}
      fit="inline"
      searchLabel={t('Filter the rows')}
      rows={rows}
      rowKey={(_r) => String(rows.indexOf(_r))}
      columns={cols.map((c) => ({
        key: c,
        title: columns[c] ?? c.replace(/_/g, ' '),
        align: typeof rows[0][c] === 'number' ? ('right' as const) : undefined,
        sort: (r: Record<string, unknown>) => val(r, c),
        cell: (r: Record<string, unknown>) => (val(r, c) === null ? '—' : String(r[c])),
      }))}
    />
  )
}

/** The KPIs declared by the plugins, one table each. */
export function PluginKpis({ items }: { items: PluginKpi[] }) {
  if (!items.length) return null
  return (
    <>
      {items.map((p) => (
        <section key={p.plugin_id + p.view} className="grid gap-3">
          <h2 className="text-sm font-semibold">
            {p.plugin} · {p.label}
          </h2>
          <DataTable rows={p.rows} label={`${p.plugin} · ${p.label}`} columns={p.columns} />
        </section>
      ))}
    </>
  )
}
