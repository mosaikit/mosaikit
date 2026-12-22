// The slots of the shell (phase 10): brand, tenant switcher, navigation, search, actions (language, mode,
// help, bell, person), breadcrumb, skip link. Every layout arranges the same slots (Shell.tsx for the
// rail of Teams, frames.tsx for the others); a layout plugin may only restyle them, through the classes
// `msk-*` they carry (docs/architecture.md, layouts).

import { useState, type ReactNode } from 'react'
import { useHoverMenu, type HoverMenu } from './hoverMenu.ts'
import { backFromActiveEntry } from './contextband.ts'
import { useQueryClient } from '@tanstack/react-query'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Bell, Check, ChevronDown, ChevronRight, CircleHelp, Contrast, KeyRound, LogOut, Settings, ShieldCheck, Trash2, UserRound } from 'lucide-react'
import { api } from '../api.ts'
import { useBrand } from '../brand.ts'
import type { Session, ShellBand, TenantContext } from '../types.ts'
import { Avatar, AvatarFallback } from '@/components/ui/avatar'
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { cn } from '@/lib/utils'
import SearchBox from './SearchBox.tsx'
import { AssistantButton } from './AssistantDrawer.tsx'
import { initials, useTenantCtx } from './core.ts'
import { PersonPicture } from './picture.tsx'
import { navGroupOpen, setNavGroupOpen, useRailLabels } from './prefs.ts'
import { allItems } from './navgroups.ts'
import { iconAttrs, bandIcon, hasActive, searchGroups, type Nav, type NavGroup, type NavItem } from './nav.tsx'
import { setLang, t, translatedName, useLang, useLanguages, type Lang } from './i18n.ts'
import { NotificationsBell } from './notifications.tsx'
import { useUnread, useUnreadSources } from './notes.ts'
import { go, personal, to, type Route } from './router.ts'
import { markSvg, type MarkVariant } from './mark.ts'
import { useFreshTour, useHelpItems } from './help.ts'
import { useSetContrast } from './personal.ts'
import { effectiveMode, setTheme, useTheme, type Mode } from './theme.ts'

/** The symbol of the application (or the brand logo), as in the favicon (mark.ts): `negative` on the
 *  bar and on the sign-in panel, always dark; elsewhere it follows the light or dark mode. */
export function AppMark({ className, variant }: { className?: string; variant?: MarkVariant }) {
  const brand = useBrand()
  const th = useTheme()
  const v = variant ?? (effectiveMode(th) === 'dark' ? 'negative' : 'positive')
  // the logo of the platform (System › Identity and texts, or brand.toml): the one for dark backgrounds on
  // the bar and on the sign-in panel, if there is one
  if (v === 'negative' && brand.logo_dark) return <img src="brand/logo-dark" alt="" className={cn('size-7 object-contain', className)} />
  if (brand.logo) return <img src="brand/logo" alt="" className={cn('size-7 object-contain', className)} />
  return <span aria-hidden="true" className={cn('block size-7 shrink-0 [&>svg]:size-full', className)} dangerouslySetInnerHTML={{ __html: markSvg(v) }} />
}

export function TenantBadge({ name }: { name: string }) {
  return (
    <span className="flex size-6 shrink-0 items-center justify-center rounded bg-primary text-[10px] font-bold text-primary-foreground ring-1 ring-white/30">
      {initials(name)}
    </span>
  )
}

/** A group of the tree with a heading that collapses it (groups of the distribution; the state is the one of the
 *  default sidebar, kept in the browser). The heading carries `data-group` and `data-icon` for layout stylesheets. */
function TreeGroup({ g, onPick, depth = 0 }: { g: NavGroup; onPick?: () => void; depth?: number }) {
  const [open, setOpen] = useState(() => navGroupOpen(g.id))
  const body = `msk-tree-${g.id.replace(/[^a-z0-9_-]/gi, '_')}`
  const active = allItems(g).some(hasActive)
  return (
    <div role="group" aria-label={g.label} className={depth ? 'mt-1 ml-1 border-l border-sidebar-border pl-2' : 'mb-2'}>
      <button
        type="button"
        data-navg-head
        data-group={g.id}
        data-icon={g.iconId}
        aria-expanded={open}
        aria-controls={body}
        onClick={() => {
          setOpen(!open)
          setNavGroupOpen(g.id, !open)
        }}
        className="msk-navg-head flex h-8 w-full items-center gap-2 rounded-md px-2.5 text-xs font-medium text-sidebar-foreground/85 outline-none hover:bg-sidebar-hover focus-visible:ring-2 focus-visible:ring-sidebar-ring [&>svg]:size-4 [&>svg]:shrink-0"
      >
        {g.icon}
        <span className={cn('flex-1 truncate text-left', active && !open && 'font-semibold text-sidebar-primary')}>{g.label}</span>
        <Badge data-testid="group-count" className="msk-navg-count h-5 min-w-5 px-1.5 py-0 text-[11px] leading-none tabular-nums" aria-hidden="true">{allItems(g).length}</Badge>
        <ChevronDown className={cn('size-3.5 transition-transform', !open && '-rotate-90')} aria-hidden="true" />
      </button>
      {open && (
        <div id={body} className={depth ? undefined : 'pl-3'}>
          <ul className="flex flex-col gap-0.5">
            {g.items.map((it) => (
              <TreeItem key={it.label + (it.href ?? '')} item={it} onPick={onPick} mini={false} />
            ))}
          </ul>
          {(g.subgroups ?? []).map((sg) => (
            <TreeGroup key={sg.id} g={sg} onPick={onPick} depth={depth + 1} />
          ))}
        </div>
      )}
    </div>
  )
}

/** The tree of the navigation as a list: groups with a label, entries with children that open (Console,
 *  Workspace, Project and the drawers on the phone). */
export function NavTree({ groups, bottom, labels = true, onPick, mini = false }: { groups: NavGroup[]; bottom?: NavItem[]; labels?: boolean; onPick?: () => void; mini?: boolean }) {
  return (
    <div className="msk-nav-tree flex min-h-0 flex-1 flex-col">
      <div className={cn('overflow-y-auto px-2', mini ? 'min-h-0 flex-initial pt-2' : 'flex-1 py-2')}>
        {groups.map((g) =>
          g.collapsible && labels && !mini ? (
            <TreeGroup key={g.id} g={g} onPick={onPick} />
          ) : (
          mini && (g.collapsible || g.id === 'manage') ? (
            // closed sidebar: one icon for the group of the distribution, its apps in a menu at the side
            <ul key={g.id} className="mb-0.5 flex flex-col gap-0.5" aria-label={g.label}>
              <MiniFlyout item={{ label: g.label ?? g.id, icon: g.icon, iconId: g.iconId, active: allItems(g).some(hasActive), children: allItems(g) }} />
            </ul>
          ) : (
          <div key={g.id} className={mini ? 'mb-0.5' : 'mb-2'} role="group" aria-label={g.label}>
            {labels && !mini && g.id !== 'start' && g.label && <div data-group={g.id} className="px-2.5 pt-2 pb-1 text-xs font-medium text-sidebar-foreground/85">{g.label}</div>}
            <ul className="flex flex-col gap-0.5">
              {(g.collapsible ? allItems(g) : g.items).map((it) => (
                <TreeItem key={it.label + (it.href ?? '')} item={it} onPick={onPick} mini={mini} />
              ))}
            </ul>
          </div>
          )
          ),
        )}
      </div>
      {bottom && bottom.length > 0 && (
        <ul className={cn('flex flex-col gap-0.5 px-2', mini ? 'pb-2' : 'border-t border-sidebar-border py-2')}>
          {bottom.map((it) => (
            <TreeItem key={it.label} item={it} onPick={onPick} mini={mini} />
          ))}
        </ul>
      )}
    </div>
  )
}

const itemClass = (active: boolean, mini: boolean, labels = false) =>
  cn(
    'msk-nav-item flex h-9 w-full min-w-0 items-center gap-2.5 rounded-md px-2.5 text-left text-sm text-sidebar-foreground outline-none hover:bg-sidebar-hover focus-visible:ring-2 focus-visible:ring-sidebar-ring [&>svg]:size-[18px] [&>svg]:shrink-0',
    active && 'bg-sidebar-accent font-semibold text-sidebar-accent-foreground',
    mini && 'justify-center px-0',
    // the closed bar with the names under the icons (Account › Appearance and language), as the rail of Teams
    mini && labels && 'h-[56px] flex-col gap-1',
  )

/** An icon of the closed sidebar with a menu: it opens on click, keyboard and, with a mouse, on hover. */
function MiniFlyout({ item }: { item: NavItem }) {
  const hover = useHoverMenu(true)
  const labels = useRailLabels()
  return (
    <li {...hover.areaProps}>
      <FlyoutMenu item={item} hover={hover} trigger={<button type="button" className={itemClass(hasActive(item), true, labels)} {...iconAttrs(item)} aria-label={item.label}>{item.icon}{labels && <span className="max-w-[56px] truncate text-[11px] leading-none">{item.short ?? item.label}</span>}</button>} />
    </li>
  )
}

function TreeItem({ item, onPick, mini, depth = 0 }: { item: NavItem; onPick?: () => void; mini: boolean; depth?: number }) {
  const kids = item.children ?? []
  const [open, setOpen] = useState(() => hasActive(item))
  const labels = useRailLabels()
  if (mini) {
    // closed sidebar: only the icon; an entry with children opens its pages in a menu at the side
    if (!kids.length)
      return (
        <li>
          <a href={item.href} className={itemClass(item.active, true, labels)} data-icon={item.iconId} aria-label={item.label} title={item.label} aria-current={item.active ? 'page' : undefined} onClick={(e) => { if (backFromActiveEntry(item.active)) e.preventDefault(); onPick?.() }}>
            {item.icon}
            {labels && <span className="max-w-[56px] truncate text-[11px] leading-none">{item.short ?? item.label}</span>}
          </a>
        </li>
      )
    return (
      <MiniFlyout item={item} />
    )
  }
  const pad = depth ? { paddingLeft: `${10 + depth * 18}px` } : undefined
  if (!kids.length)
    return (
      <li>
        {item.href ? (
          <a href={item.href} style={pad} data-icon={item.iconId} className={itemClass(item.active, false)} aria-current={item.active ? 'page' : undefined} onClick={(e) => { if (backFromActiveEntry(item.active)) e.preventDefault(); onPick?.() }}>
            {item.icon}
            <span className="truncate">{item.label}</span>
          </a>
        ) : (
          <span style={pad} className="flex h-8 items-center px-2.5 text-xs font-medium text-sidebar-foreground/85">
            {item.label}
          </span>
        )}
      </li>
    )
  return (
    <li>
      <div className="flex items-center">
        {item.href ? (
          <a href={item.href} style={pad} data-icon={item.iconId} className={cn(itemClass(item.active, false), 'flex-1')} aria-current={item.active ? 'page' : undefined} onClick={onPick}>
            {item.icon}
            <span className="truncate">{item.label}</span>
          </a>
        ) : (
          <span style={pad} data-icon={item.iconId} className={cn(itemClass(false, false), 'flex-1 hover:bg-transparent')}>
            {item.icon}
            <span className="truncate">{item.label}</span>
          </span>
        )}
        <button
          type="button"
          className="msk-nav-toggle flex size-8 shrink-0 items-center justify-center rounded-md text-sidebar-foreground/80 outline-none hover:bg-sidebar-hover focus-visible:ring-2 focus-visible:ring-sidebar-ring"
          aria-expanded={open}
          aria-label={open ? t('Close the pages of {name}', { name: item.label }) : t('Open the pages of {name}', { name: item.label })}
          onClick={() => setOpen(!open)}
        >
          <ChevronDown className={cn('size-4 transition-transform', !open && '-rotate-90')} />
        </button>
      </div>
      {open && (
        <ul role="group" aria-label={item.label} className="mt-0.5 flex flex-col gap-0.5">
          {kids.map((c) => (
            <TreeItem key={c.label + (c.href ?? '')} item={c} onPick={onPick} mini={false} depth={depth + 1} />
          ))}
        </ul>
      )}
    </li>
  )
}

/** The pages of an app in a menu (rail, closed sidebar, tabs): its own page first, then its entries. */
export function FlyoutMenu({ item, trigger, side = 'right', hover }: { item: NavItem; trigger: ReactNode; side?: 'right' | 'bottom'; hover?: HoverMenu }) {
  const unread = useUnreadSources()
  const rows = (items: NavItem[], depth: number): ReactNode[] =>
    items.flatMap((c) => [
      c.href ? (
        <DropdownMenuItem key={`${depth}-${c.label}-${c.href}`} onSelect={() => go(c.href!)} style={{ paddingLeft: `${8 + depth * 14}px` }} className={cn('gap-2', c.active && 'font-semibold')}>
          {c.icon}
          <span className="truncate">{c.label}</span>
          {c.plugin && unread.has(c.plugin) && <span data-testid="app-dot" role="img" aria-label={t('new notifications')} className="ml-auto size-2 shrink-0 rounded-full bg-destructive" />}
        </DropdownMenuItem>
      ) : (
        <DropdownMenuLabel key={`${depth}-${c.label}`} className="text-xs text-muted-foreground" style={{ paddingLeft: `${8 + depth * 14}px` }}>
          {c.label}
        </DropdownMenuLabel>
      ),
      ...rows(c.children ?? [], depth + 1),
    ])
  return (
    <DropdownMenu open={hover?.open} onOpenChange={hover?.onOpenChange} modal={hover ? false : undefined}>
      <DropdownMenuTrigger asChild>{trigger}</DropdownMenuTrigger>
      <DropdownMenuContent
        side={side}
        align="start"
        className="msk-flyout w-56"
        {...hover?.contentProps}
        // opened by the pointer: the menu takes no focus (the person may be typing) and Escape does not pull
        // it back to the icon. Radix forwards onOpenAutoFocus to the menu content, its types just omit it.
        {...({ onOpenAutoFocus: hover?.viaHover ? (e: Event) => e.preventDefault() : undefined } as object)}
        onCloseAutoFocus={hover?.viaHover ? (e) => e.preventDefault() : undefined}
      >
        <DropdownMenuLabel className="text-xs uppercase text-muted-foreground">{item.label}</DropdownMenuLabel>
        {item.href && (
          <DropdownMenuItem onSelect={() => go(item.href!)} className="gap-2">
            {item.icon}
            <span className="truncate">{t('Open {name}', { name: item.label })}</span>
          </DropdownMenuItem>
        )}
        <DropdownMenuSeparator />
        {rows(item.children ?? [], 0)}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

export function Breadcrumb({ crumbs }: { crumbs: string[] }) {
  if (!crumbs.length) return null
  return (
    <nav aria-label={t('Breadcrumb')} className="msk-crumbs flex min-w-0 items-center gap-1.5 text-[13px] text-band-muted max-[900px]:hidden">
      {crumbs.map((c, i) => (
        <span key={i} className="flex min-w-0 items-center gap-1.5">
          {i > 0 && <ChevronRight aria-hidden="true" className="size-3.5 shrink-0 opacity-70" />}
          {i === crumbs.length - 1 ? (
            <b aria-current="page" className="truncate font-semibold text-band-foreground">
              {c}
            </b>
          ) : (
            <span className="truncate">{c}</span>
          )}
        </span>
      ))}
    </nav>
  )
}

/** "Skip to the content": the first stop of the keyboard in every layout. */
export function SkipLink() {
  return (
    <button
      type="button"
      className="skip-link"
      onClick={() => {
        const main = document.getElementById('main')
        main?.focus()
      }}
    >
      {t('Skip to the content')}
    </button>
  )
}

// ------------------------------------------------------------------ band

/** Logo and name of the application. */
export function Brand({ compact }: { compact?: boolean }) {
  const brand = useBrand()
  return (
    <span className="msk-brand flex min-w-0 items-center gap-2.5">
      <AppMark />
      {!compact && <span className="truncate text-[17px] font-bold">{brand.name}</span>}
    </span>
  )
}

/** The active tenant, with the menu to switch it (only if there is more than one tenant). The Administrator
 *  works on the platform: a fixed badge says so, without a menu. */
export function TenantSwitcher({ session, route, variant = 'band' }: { session: Session; route: Route; variant?: 'band' | 'sidebar' }) {
  const band = variant === 'band'
  const ctx = useTenantCtx(route.area === 'tenant' && !session.user.is_system_admin ? route.tenant : '')
  if (session.user.is_system_admin)
    return (
      <span
        title={t('The Administrator works on the platform, not inside a tenant')}
        className={cn('msk-tenant flex h-7 items-center gap-1.5 rounded-full px-2.5 text-[13px] font-semibold', band ? 'bg-white/15 text-band-foreground ring-1 ring-white/25' : 'bg-primary/10 text-primary-strong')}
      >
        <ShieldCheck className="size-4" />
        {t('Platform')}
      </span>
    )
  const slug = route.area === 'tenant' ? route.tenant : ''
  const member = session.memberships.find((m) => m.slug === slug)
  // the identity of the tenant (Tenant settings › Identity and texts): its name and logo
  const ctxName = ctx.data?.config?.['identity.name']
  const cur = member && { ...member, name: typeof ctxName === 'string' && ctxName ? ctxName : member.name }
  const logo = ctx.data?.config?.['identity.logo_dark'] ? 'logo_dark' : ctx.data?.config?.['identity.logo_light'] ? 'logo_light' : null
  const badge = (name: string) => (logo && slug ? <img src={`api/auth/tenants/${encodeURIComponent(slug)}/logo/${logo}`} alt="" className="size-6 shrink-0 object-contain" /> : <TenantBadge name={name} />)
  const home = session.memberships.filter((m) => m.is_home)
  const guest = session.memberships.filter((m) => !m.is_home)
  const item = (m: (typeof session.memberships)[number]) => (
    <DropdownMenuItem key={m.slug} onSelect={() => go(to.tenant(m.slug))} className="gap-2">
      <TenantBadge name={m.name} />
      <span className="flex-1">
        <span className="block font-medium">{m.name}</span>
        <span className="block text-xs text-muted-foreground">{m.role === 'tenant_manager' ? t('Tenant Manager') : t('User')}</span>
      </span>
      {m.slug === slug && <Check className="size-4" />}
    </DropdownMenuItem>
  )
  if (session.memberships.length <= 1)
    return (
      <span className={cn('msk-tenant flex h-9 min-w-0 items-center gap-2 px-2 text-sm font-semibold', band ? 'text-band-foreground' : 'w-full')}>
        {badge(cur?.name ?? '?')}
        <span className={cn('truncate', band ? 'max-w-44' : 'flex-1')}>{cur?.name ?? 'Tenant'}</span>
      </span>
    )
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        className={cn(
          'msk-tenant flex h-9 min-w-0 items-center gap-2 rounded-md px-2 text-sm font-semibold outline-none focus-visible:ring-2',
          band ? 'text-band-foreground hover:bg-band-hover focus-visible:ring-white/60' : 'w-full hover:bg-sidebar-accent',
        )}
      >
        {/* the name comes from the content (an aria-label would differ from the visible text): the initials
            repeat the name and are hidden, the words around the name are only for screen readers */}
        <span aria-hidden="true" className="contents">
          {badge(cur?.name ?? '?')}
        </span>
        <span className="sr-only">{t('Tenant:')} </span>
        <span className={cn('truncate', band ? 'max-w-44' : 'flex-1 text-left')}>{cur?.name ?? 'Tenant'}</span>
        <span className="sr-only">. {t('Switch tenant')}</span>
        <ChevronDown className="size-4 opacity-70" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start" className="w-72">
        <DropdownMenuLabel className="text-xs uppercase text-muted-foreground">{t('Home tenant')}</DropdownMenuLabel>
        {home.map(item)}
        {guest.length > 0 && (
          <>
            <DropdownMenuSeparator />
            <DropdownMenuLabel className="text-xs uppercase text-muted-foreground">{t('Guest in')}</DropdownMenuLabel>
            {guest.map(item)}
          </>
        )}
        <DropdownMenuSeparator />
        <p className="flex gap-2 px-2 py-1.5 text-xs text-muted-foreground">
          <KeyRound className="mt-0.5 size-3.5 shrink-0" />
          {t('You always sign in with the credentials of {home}: switching tenant does not ask you to sign in again.', { home: home[0]?.name ?? '' })}
        </p>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

/** The mode for oneself: light, dark or automatic; theme and other preferences are in Account. */
function ModeMenu({ route }: { route: Route }) {
  const th = useTheme()
  const setContrast = useSetContrast()
  return (
    <DropdownMenu>
      <DropdownMenuTrigger className={bandIcon} aria-label={t('Mode')} title={t('Mode: light, dark or automatic')}>
        <Contrast className="size-[18px]" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-60">
        <DropdownMenuLabel className="text-xs uppercase text-muted-foreground">{t('Mode')}</DropdownMenuLabel>
        <DropdownMenuRadioGroup value={th.mode} onValueChange={(v) => setTheme({ mode: v as Mode })}>
          <DropdownMenuRadioItem value="light">{t('Light')}</DropdownMenuRadioItem>
          <DropdownMenuRadioItem value="dark">{t('Dark')}</DropdownMenuRadioItem>
          <DropdownMenuRadioItem value="auto">{t('Automatic')}</DropdownMenuRadioItem>
        </DropdownMenuRadioGroup>
        <DropdownMenuSeparator />
        <DropdownMenuCheckboxItem checked={th.contrast} onCheckedChange={(v) => void setContrast(v === true)}>
          {t('High contrast')}
        </DropdownMenuCheckboxItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem onSelect={() => go(personal(route, 'account', 'appearance'))}>
          <Settings />
          {t('Theme and other preferences')}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

/** The languages offered here (Languages and formats); with only one there is nothing to choose. */
function LanguageMenu() {
  const lang = useLang()
  const langs = useLanguages()
  const name = langs.find((l) => l.id === lang)?.name ?? lang
  if (langs.length < 2) return null
  return (
    <DropdownMenu>
      <DropdownMenuTrigger className={cn(bandIcon, 'font-mono text-xs font-semibold')} aria-label={`${lang.toUpperCase()} · ${t('Language: {name}', { name })}`} title={t('Language: {name}', { name })}>
        {lang.toUpperCase()}
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-auto min-w-40">
        <DropdownMenuLabel className="text-xs uppercase text-muted-foreground">{t('Language')}</DropdownMenuLabel>
        <DropdownMenuRadioGroup value={lang} onValueChange={(v) => setLang(v as Lang)}>
          {langs.map((l) => (
            <DropdownMenuRadioItem key={l.id} value={l.id}>
              {translatedName(l, lang) ? (
                <span className="flex flex-col leading-tight">
                  <span>{translatedName(l, lang)}</span>
                  <span lang={l.id} className="font-serif text-xs italic text-muted-foreground">
                    {l.name}
                  </span>
                </span>
              ) : (
                l.name
              )}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

/** The items of the help, as in the mockup: in the bar (? menu) or, if the help is off, in the menu of the person. */
function HelpMenu({ session, route }: { session: Session; route: Route }) {
  const items = useHelpItems(session, route)
  const fresh = useFreshTour(session, route)
  return (
    <DropdownMenu>
      <DropdownMenuTrigger className={cn(bandIcon, 'relative')} aria-label={t('Help')} aria-description={fresh ? t('A guided tour of this page is available') : undefined} data-fresh={fresh ? 'true' : undefined} title={t('Help and version')} data-tour="help">
        <CircleHelp className="size-[18px]" />
        {fresh && <span aria-hidden="true" className="absolute top-1 right-1 size-2 rounded-full bg-band-foreground ring-2 ring-band" />}
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-64">
        {items.map((x) => (
          <DropdownMenuItem key={x.label} onSelect={x.run} disabled={x.disabled}>
            <x.icon />
            <span className="flex-1">{x.label}</span>
            {x.fresh && <span className="rounded-full bg-primary px-1.5 text-[10px] font-semibold text-primary-foreground">{t('new')}</span>}
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

function roleOf(session: Session, route: Route): string {
  const slug = route.area === 'tenant' ? route.tenant : ''
  return session.memberships.find((m) => m.slug === slug)?.role === 'tenant_manager' ? t('Tenant Manager') : t('User')
}

/** The menu of the person: Account, Notifications, Sign out (and the help, if the bar does not show it). */
export function UserMenu({ session, route, band, restricted }: { session: Session; route: Route; band: ShellBand; restricted?: boolean }) {
  const qc = useQueryClient()
  const unread = useUnread().data ?? 0
  const help = useHelpItems(session, route)
  const u = session.user
  const name = u.display_name || u.username
  async function logout() {
    // where the person goes: the public Home of the tenant they were in when it lets visitors in, otherwise its sign-in page
    const slug = route.area === 'tenant' ? route.tenant : u.home_tenant_slug
    const open = !!qc.getQueryData<TenantContext>(['ctx', slug])?.tenant.settings.public_access_enabled
    let endSession: string | null = null
    try {
      // a person of a tenant with an identity provider also signs out of the provider
      endSession = (await api<{ end_session?: string | null }>('POST', '/api/auth/logout')).end_session ?? null
    } catch {
      /* session already closed */
    }
    // a tenant open to visitors: the visitor session is known before the shell lets go of the person's one,
    // so the sign-in page does not flash in between
    let visitor: Session | null = null
    if (open && !endSession && !u.is_system_admin) {
      try {
        visitor = await api<Session>('GET', `/api/auth/public-session/${encodeURIComponent(slug)}`)
      } catch {
        /* not available: the sign-in page */
      }
    }
    qc.setQueryData(['session'], visitor)
    qc.removeQueries({ predicate: (q) => q.queryKey[0] !== 'session' })
    if (endSession) window.location.assign(endSession)
    else if (u.is_system_admin) go('#/admin')
    else if (visitor) go(to.tenant(slug))
    else go(`#/login/${encodeURIComponent(slug)}`)
  }
  const role = u.is_system_admin ? t('Administrator') : roleOf(session, route)
  const tenant = route.area === 'tenant' ? session.memberships.find((m) => m.slug === route.tenant)?.name : t('Platform')
  return (
    <>
    <DropdownMenu>
      <DropdownMenuTrigger
        data-tour="person"
        className="msk-person flex items-center gap-2 rounded-md py-0.5 pr-0.5 pl-2 text-band-foreground outline-none hover:bg-band-hover focus-visible:ring-2 focus-visible:ring-white/60"
      >
        {/* the name comes from the content, so it always holds the visible text (WCAG 2.5.3); on a
            narrow bar person and role are sr-only */}
        <span className="sr-only text-right leading-tight min-[1100px]:not-sr-only min-[1100px]:block">
          <span className="block text-[13px] font-semibold">{name}</span>
          <span className="block text-[11px] text-band-muted">{role}</span>
        </span>
        <span className="sr-only">{t('person menu')}</span>
        {session.picture ? (
          <span aria-hidden="true">
            <PersonPicture id={u.user_id} name={name} version={session.picture} className="size-7 text-[11px]" />
          </span>
        ) : (
          <Avatar className="size-7" aria-hidden="true">
            <AvatarFallback className="bg-teal-700 text-[11px] font-semibold text-white">{initials(name)}</AvatarFallback>
          </Avatar>
        )}
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-64">
        <DropdownMenuLabel>
          <span className="block">{name}</span>
          <span className="block text-xs font-normal text-muted-foreground">{u.is_system_admin ? u.username : `${u.username}@${u.home_tenant_slug}`}</span>
          <span className="block text-xs font-normal text-muted-foreground">
            {role} · {tenant}
          </span>
        </DropdownMenuLabel>
        <DropdownMenuSeparator />
        <DropdownMenuItem onSelect={() => go(personal(route, 'account'))}>
          <UserRound />
          {t('Account')}
        </DropdownMenuItem>
        <DropdownMenuItem onSelect={() => go(personal(route, 'notifications'))}>
          <Bell />
          <span className="flex-1">{t('Notifications')}</span>
          {unread > 0 && <span className="text-xs text-muted-foreground">{t('{n} new', { n: String(unread) })}</span>}
        </DropdownMenuItem>
        {route.area === 'tenant' && !restricted && (
          <>
            {/* requests to see or edit the person's own items: personal, so in this menu (one home) */}
            <DropdownMenuItem onSelect={() => go(to.tenant(route.tenant, 'requests'))}>
              <KeyRound />
              {t('Access requests')}
            </DropdownMenuItem>
            <DropdownMenuItem onSelect={() => go(to.tenant(route.tenant, 'trash'))}>
              <Trash2 />
              {t('Trash')}
            </DropdownMenuItem>
          </>
        )}
        {!band.help && (
          <>
            <DropdownMenuSeparator />
            <DropdownMenuLabel className="text-xs uppercase text-muted-foreground">{t('Help')}</DropdownMenuLabel>
            {help.map((x) => (
              <DropdownMenuItem key={x.label} onSelect={x.run}>
                <x.icon />
                {x.label}
              </DropdownMenuItem>
            ))}
          </>
        )}
        <DropdownMenuSeparator />
        <DropdownMenuItem onSelect={() => void logout()}>
          <LogOut />
          {t('Sign out')}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
    </>
  )
}

/** Language, mode, help, bell and the menu of the person, at the right of the band. */
export function BandActions({ session, route, band }: { session: Session; route: Route; band: ShellBand }) {
  // a visitor: language, mode, help and the way in; no assistant, bell or person menu
  if (session.anonymous)
    return (
      <div className="msk-actions flex shrink-0 items-center gap-1">
        {band.lang && <LanguageMenu />}
        {band.mode && <ModeMenu route={route} />}
        {band.help && <HelpMenu session={session} route={route} />}
        <Button size="sm" variant="secondary" data-testid="visitor-sign-in" onClick={() => go(`#/login/${encodeURIComponent(session.memberships[0]?.slug ?? '')}`)}>
          {t('Sign in')}
        </Button>
      </div>
    )
  return (
    <div className="msk-actions flex shrink-0 items-center gap-1">
      {band.lang && <LanguageMenu />}
      {band.mode && <ModeMenu route={route} />}
      {band.help && <HelpMenu session={session} route={route} />}
      <AssistantButton route={route} />
      <NotificationsBell session={session} route={route} />
      <UserMenu session={session} route={route} band={band} />
    </div>
  )
}

/** The search of the band (off with the top bar of the Administrator). */
export function BandSearch({ session, route, nav, wide }: { session: Session; route: Route; nav: Nav; wide?: boolean }) {
  return <SearchBox session={session} route={route} groups={searchGroups(nav)} wide={wide} />
}
