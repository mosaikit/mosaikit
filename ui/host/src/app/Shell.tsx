// The frame of the shell. The layout in use (layouts.ts) arranges the slots (slots.tsx): this file draws
// the built-in Teams layout, as in the mockup (docs/mockup) and according to docs/refactoring-ui.md: the
// logo in the corner above the sidebar (only the symbol when it is closed), the sidebar with icons or
// labels (a drawer with the whole tree on the phone), the top bar with the sidebar button, the tenant
// switcher, the search in the middle (Ctrl K) and on the right language, mode, help, bell and the menu of
// the person. Every other layout is drawn by frames.tsx. Logo, search, language, help and mode are
// turned on or off by the Administrator for everybody (System › Top bar).

import { useEffect, useState, type ReactNode } from 'react'
import { ChevronDown, ChevronRight } from 'lucide-react'
import { MaintenanceBanner } from './pages/operations.tsx'
import { DevBanner, DevPill } from './DevTools.tsx'
import { useBrand } from '../brand.ts'
import type { Session, ShellBand } from '../types.ts'
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarInset,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarMenuSub,
  SidebarMenuSubButton,
  SidebarMenuSubItem,
  SidebarProvider,
  SidebarTrigger,
  useSidebar,
} from '@/components/ui/sidebar'
import { Badge } from '@/components/ui/badge'
import { cn } from '@/lib/utils'
import { t } from './i18n.ts'
import { useLiveNotes, useNoteList, useUnreadSources } from './notes.ts'
import { useEffectiveMode } from './theme.ts'
import { bandOf, navGroupOpen, setNavGroupOpen, SIDEBAR_PREF, sidebarOpen, useRailLabels } from './prefs.ts'
import { allItems, arrowTarget } from './navgroups.ts'
import { useHoverMenu } from './hoverMenu.ts'
import { type Route } from './router.ts'
import { QuotaAlert } from './Quotas.tsx'
import { HelpLayer } from './HelpLayer.tsx'
import { useTenantCtx } from './core.ts'
import { applyStyle, bandImageOf, styleOf, useBandImage, useLayoutInUse, useLayoutStylesheet } from './layouts.ts'
import { AppMark, BandActions, BandSearch, FlyoutMenu, SkipLink, TenantSwitcher } from './slots.tsx'
import { iconAttrs, bandIcon, bandStyle, hasActive, useNav, type NavGroup, type NavItem } from './nav.tsx'
import Frame from './frames.tsx'
import { backFromActiveEntry, bandEmit, resetBand, useBand } from './contextband.ts'
import CommentsController from './CommentsPanel.tsx'
import { AssistantDrawer } from './AssistantDrawer.tsx'
import { toggleComments, useCommentsState } from './comments.ts'
import { startPresence } from './presence.ts'
import { BackButton, BandIdentity, CommentsButton, ModeSwitch, Presence } from './ContextBand.tsx'

export { AppMark, TenantBadge } from './slots.tsx'

const railButton = cn(
  // open, as in the mockup: 14px, active item on white with the accent
  '[&>svg]:fill-current [&>svg]:[fill-opacity:0.1] data-[active=true]:[&>svg]:[fill-opacity:0.2] hover:[&>svg]:[fill-opacity:0.16]',
  // no height or padding transition: while the sidebar closes the buttons would be 40-56px tall and the rows would not line up
  'msk-nav-item relative h-10 transition-none gap-2.5 rounded-[8px] px-2.5 text-sidebar-foreground hover:bg-sidebar-hover hover:text-sidebar-foreground data-[active=true]:bg-sidebar-accent data-[active=true]:font-semibold data-[active=true]:text-sidebar-accent-foreground [&>svg]:size-5',
  // the active item has an accent bar on its left edge, open and closed
  "data-[active=true]:before:absolute data-[active=true]:before:top-2 data-[active=true]:before:bottom-2 data-[active=true]:before:left-0 data-[active=true]:before:w-[3px] data-[active=true]:before:rounded-r-full data-[active=true]:before:bg-sidebar-primary data-[active=true]:before:content-['']",
  // closed, like the Teams bar: icon and name below, grey (--rail-foreground); the active item
  // and the one under the mouse in the accent colour, the active one on a soft background too (no lines)
  'group-data-[collapsible=icon]:h-[56px]! group-data-[collapsible=icon]:w-full! group-data-[collapsible=icon]:flex-col group-data-[collapsible=icon]:justify-center group-data-[collapsible=icon]:gap-1.5 group-data-[collapsible=icon]:rounded-none group-data-[collapsible=icon]:p-0! group-data-[collapsible=icon]:data-[active=false]:bg-transparent! group-data-[collapsible=icon]:data-[active=true]:font-medium! group-data-[collapsible=icon]:font-normal! group-data-[collapsible=icon]:text-rail-foreground group-data-[collapsible=icon]:hover:text-sidebar-primary group-data-[collapsible=icon]:data-[active=true]:text-sidebar-accent-foreground group-data-[collapsible=icon]:data-[active=true]:[&>svg]:text-sidebar-primary group-data-[collapsible=icon]:[&>svg]:size-5 group-data-[collapsible=icon]:[&>svg]:stroke-[1.6]',
  'group-data-[collapsible=icon]:[&>span:last-child]:block group-data-[collapsible=icon]:[&>span:last-child]:max-w-[60px] group-data-[collapsible=icon]:[&>span:last-child]:truncate group-data-[collapsible=icon]:[&>span:last-child]:text-center group-data-[collapsible=icon]:[&>span:last-child]:text-[10px] group-data-[collapsible=icon]:[&>span:last-child]:leading-3',
)

/** The closed rail without the names (Account › Appearance and language): lower buttons, icons only. */
const railIconsOnly = 'group-data-[collapsible=icon]:h-11! group-data-[collapsible=icon]:[&>span:last-child]:hidden!'

/** The pages of an app under it, in the open sidebar and in the drawer of the phone. */
function SubTree({ items, onPick, depth = 0 }: { items: NavItem[]; onPick: () => void; depth?: number }) {
  return (
    <SidebarMenuSub className={cn(depth > 0 ? 'mr-0 border-l-0 pr-0' : 'ml-[22px] border-l-0')}>
      {items.map((c) => (
        <SidebarMenuSubItem key={c.label + (c.href ?? '')}>
          {c.href ? (
            <SidebarMenuSubButton asChild isActive={c.active}>
              <a
                href={c.href}
                aria-current={c.active ? 'page' : undefined}
                onClick={(e) => {
                  if (backFromActiveEntry(c.active)) e.preventDefault()
                  onPick()
                }}
              >
                <span>{c.label}</span>
              </a>
            </SidebarMenuSubButton>
          ) : (
            <span className="flex h-7 items-center px-2 text-xs font-medium text-sidebar-foreground/85">{c.label}</span>
          )}
          {c.children && <SubTree items={c.children} onPick={onPick} depth={depth + 1} />}
        </SidebarMenuSubItem>
      ))}
    </SidebarMenuSub>
  )
}

function RailEntry({ it }: { it: NavItem }) {
  const { isMobile, setOpenMobile, state } = useSidebar()
  const rail = state === 'collapsed' && !isMobile
  const hover = useHoverMenu(rail)
  const labels = useRailLabels()
  // on the phone the whole tree is open; in the open sidebar the app of the active page
  const [open, setOpen] = useState(() => hasActive(it))
  const pick = () => isMobile && setOpenMobile(false)
  const kids = it.children ?? []
  // unread notifications of this app: a dot
  const unread = useUnreadSources()
  const fresh = !!it.plugin && unread.has(it.plugin)
  return (
    <SidebarMenuItem {...(kids.length > 0 && rail ? hover.areaProps : {})}>
      <SidebarMenuButton asChild isActive={hasActive(it)} className={cn(railButton, !labels && railIconsOnly)}>
        {/* without the names under the icons the long name is the accessible name and the tooltip */}
        <a
          href={it.href}
          {...iconAttrs(it)}
          aria-label={it.short || (rail && !labels) ? it.label : undefined}
          title={(it.short || (rail && !labels)) && !(rail && kids.length > 0) ? it.label : undefined}
          onClick={(e) => {
            if (backFromActiveEntry(it.active)) e.preventDefault()
            pick()
          }}
        >
          {it.icon}
          {/* before the name: the rail styles (and hides) the LAST span, which must be the name */}
          {fresh && <span data-testid="app-dot" role="img" aria-label={t('new notifications')} className="absolute top-1.5 right-3 size-2 rounded-full bg-destructive group-data-[collapsible=icon]:right-4" />}
          {!!it.count && (
            <span data-testid="nav-count" className="absolute top-2 right-2 flex h-4 min-w-4 items-center justify-center rounded-full bg-destructive px-1 text-[10px] leading-none font-semibold text-white tabular-nums group-data-[collapsible=icon]:top-1.5 group-data-[collapsible=icon]:right-3" aria-label={t('{n} waiting', { n: it.count })}>
              {it.count > 99 ? '99+' : it.count}
            </span>
          )}
          <span>{it.short ?? it.label}</span>
          {!!it.resources && !rail && (
            <Badge data-testid="app-count" className={cn('ml-auto h-5 min-w-5 px-1.5 py-0 text-[11px] leading-none tabular-nums', kids.length > 0 && 'mr-7')} aria-label={t('{n} items', { n: it.resources })}>
              <span className="[text-box:trim-both_cap_alphabetic]">{it.resources}</span>
            </Badge>
          )}
        </a>
      </SidebarMenuButton>
      {kids.length > 0 && rail && (
        // the closed rail: the link opens the app, the small arrow its pages in a menu at the side
        <FlyoutMenu
          item={it}
          hover={hover}
          trigger={
            <button
              type="button"
              className="msk-nav-toggle absolute top-1 right-0.5 flex size-5 items-center justify-center rounded text-rail-foreground hover:bg-sidebar-hover hover:text-sidebar-primary focus-visible:ring-2 focus-visible:ring-sidebar-ring"
              aria-label={t('Open the pages of {name}', { name: it.label })}
            >
              <ChevronRight className="size-3.5" />
            </button>
          }
        />
      )}
      {kids.length > 0 && !rail && (
        <>
          <button
            type="button"
            className="msk-nav-toggle absolute top-1 right-1 flex size-8 items-center justify-center rounded-md text-sidebar-foreground/80 hover:bg-sidebar-hover focus-visible:ring-2 focus-visible:ring-sidebar-ring"
            aria-expanded={open || isMobile}
            aria-label={open || isMobile ? t('Close the pages of {name}', { name: it.label }) : t('Open the pages of {name}', { name: it.label })}
            onClick={() => setOpen(!open)}
          >
            <ChevronDown className={cn('size-4 transition-transform', !(open || isMobile) && '-rotate-90')} />
          </button>
          {(open || isMobile) && <SubTree items={kids} onPick={pick} />}
        </>
      )}
    </SidebarMenuItem>
  )
}

function NavList({ items }: { items: NavItem[] }) {
  return (
    // closed, like Teams: one item every 56px, without space between them
    <SidebarMenu className="group-data-[collapsible=icon]:gap-0">
      {items.map((it) => (
        <RailEntry key={it.label + (it.href ?? '')} it={it} />
      ))}
    </SidebarMenu>
  )
}

const groupClass = 'py-1 first:pt-0 last:pb-0 group-data-[collapsible=icon]:p-0'

/** A group of the distribution (`[[nav_groups]]`): in the open sidebar a heading that collapses its apps (the
 *  state is kept in the browser), in the closed rail one icon with a short name that opens a menu with the
 *  apps and their pages. Arrow keys move among the entries of the open group. */
function DistGroup({ g, className }: { g: NavGroup; className: string }) {
  const { isMobile, state } = useSidebar()
  const rail = state === 'collapsed' && !isMobile
  const hover = useHoverMenu(rail)
  const labels = useRailLabels()
  const [open, setOpen] = useState(() => navGroupOpen(g.id))
  const active = allItems(g).some(hasActive)
  // unread notifications of the apps of the group: a dot on the icon of the closed sidebar
  const unread = useNoteList({ unread: true, limit: 50 }).data?.items ?? []
  const ids = new Set(allItems(g).map((i) => i.plugin).filter(Boolean))
  const fresh = unread.some((n) => ids.has(n.source))
  const label = g.label ?? g.id
  const body = `msk-navg-${g.id.replace(/[^a-z0-9_-]/gi, '_')}`
  const toggle = () => {
    setOpen(!open)
    setNavGroupOpen(g.id, !open)
  }
  if (rail)
    return (
      <SidebarGroup className={className}>
        <SidebarGroupContent>
          <SidebarMenu className="group-data-[collapsible=icon]:gap-0">
            <SidebarMenuItem {...hover.areaProps}>
              <FlyoutMenu
                hover={hover}
                item={{ label, icon: g.icon, active, children: allItems(g) }}
                trigger={
                  <SidebarMenuButton isActive={active} data-icon={g.iconId} data-group={g.id} className={cn(railButton, !labels && railIconsOnly)} aria-label={fresh ? `${t('Open the apps of {name}', { name: label })}, ${t('new notifications')}` : t('Open the apps of {name}', { name: label })}>
                    {g.icon}
                    {/* the dot comes before the name: the rail styles (and hides) the LAST span, which must be the name */}
                    {fresh && <span data-testid="group-dot" aria-hidden="true" className="absolute top-1.5 right-3 size-2 rounded-full bg-destructive" />}
                    <span>{label}</span>
                  </SidebarMenuButton>
                }
              />
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarGroupContent>
      </SidebarGroup>
    )
  const onKeyDown = (e: React.KeyboardEvent<HTMLElement>) => {
    const els = Array.from(e.currentTarget.querySelectorAll<HTMLElement>('button[data-navg-head], a[href], button.msk-nav-toggle'))
    const to = arrowTarget(e.key, els.indexOf(document.activeElement as HTMLElement), els.length)
    if (to == null) return
    e.preventDefault()
    els[to].focus()
  }
  return (
    <SidebarGroup className={className} role="group" aria-label={label} onKeyDown={onKeyDown}>
      <SidebarGroupLabel asChild>
        <button type="button" data-navg-head data-group={g.id} data-icon={g.iconId} className="msk-navg-head w-full cursor-pointer justify-between text-sidebar-foreground/85 hover:bg-sidebar-hover focus-visible:ring-2" aria-expanded={open} aria-controls={body} onClick={toggle}>
          <span className="flex min-w-0 items-center gap-2 [&>svg]:size-4 [&>svg]:shrink-0">
            {g.icon}
            <span className={cn('truncate', active && !open && 'font-semibold text-sidebar-primary')}>{label}</span>
          </span>
          <span className="flex shrink-0 items-center gap-1.5">
            <ChevronDown className={cn('size-4 transition-transform', !open && '-rotate-90')} aria-hidden="true" />
          </span>
        </button>
      </SidebarGroupLabel>
      {open && (
        <SidebarGroupContent id={body} className="pl-3">
          <NavList items={g.items} />
          {(g.subgroups ?? []).map((sg) => (
            <SubGroup key={sg.id} g={sg} />
          ))}
        </SidebarGroupContent>
      )}
    </SidebarGroup>
  )
}

/** A subgroup of a group (one level): a smaller heading with its icon, its apps indented under it. */
function SubGroup({ g }: { g: NavGroup }) {
  const [open, setOpen] = useState(() => navGroupOpen(g.id))
  const body = `msk-navg-${g.id.replace(/[^a-z0-9_-]/gi, '_')}`
  const active = g.items.some(hasActive)
  return (
    <div className="mt-1 ml-1 border-l border-sidebar-border pl-2" role="group" aria-label={g.label}>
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
        className="msk-navg-head flex h-7 w-full items-center gap-2 rounded-md px-2 text-xs font-medium text-sidebar-foreground/80 hover:bg-sidebar-hover focus-visible:ring-2 [&>svg]:size-4"
      >
        {g.icon}
        <span className={cn('flex-1 truncate text-left', active && !open && 'font-semibold text-sidebar-primary')}>{g.label}</span>
        <ChevronDown className={cn('size-3.5 transition-transform', !open && '-rotate-90')} aria-hidden="true" />
      </button>
      {open && (
        <div id={body}>
          <NavList items={g.items} />
        </div>
      )}
    </div>
  )
}

function AppSidebar({ session, route, band }: { session: Session; route: Route; band: ShellBand }) {
  const brand = useBrand()
  const { isMobile, state } = useSidebar()
  const nav = useNav(session, route, true)
  const admin = session.user.is_system_admin
  const manager = route.area === 'tenant' && session.memberships.find((m) => m.slug === route.tenant)?.role === 'tenant_manager'
  return (
    // the right border is drawn by the parts: light on the top bar, grey below
    <Sidebar collapsible="icon" className="msk-nav msk-hoverscroll border-r-0!" data-tour="sidebar">
      {isMobile && !admin ? (
        // on the phone the drawer starts with the tenant switcher (manager and user)
        <SidebarHeader className="border-b p-2">
          <TenantSwitcher session={session} route={route} variant="sidebar" />
        </SidebarHeader>
      ) : (
        <SidebarHeader className="band-surface h-[50px] flex-row items-center gap-2.5 border-r border-b border-band-line bg-band px-4 text-band-foreground group-data-[collapsible=icon]:justify-center group-data-[collapsible=icon]:px-0">
          {band.logo || isMobile ? (
            <>
              <AppMark />
              <span className="truncate text-[17px] font-bold group-data-[collapsible=icon]:hidden">{brand.name}</span>
            </>
          ) : (
            // without a logo, the sidebar button takes its place
            <SidebarTrigger className={cn(bandIcon, 'size-8 -ml-1.5 group-data-[collapsible=icon]:ml-0')} aria-label={t('Open or close the sidebar')} />
          )}
        </SidebarHeader>
      )}
      <SidebarContent className="msk-hoverscroll border-r border-sidebar-border pt-1 group-data-[collapsible=icon]:gap-0 group-data-[collapsible=icon]:pt-0">
        {nav.groups.map((g) =>
          g.collapsible ? (
            <DistGroup key={g.id} g={g} className={groupClass} />
          ) : (
            <SidebarGroup key={g.id} className={groupClass}>
              {g.id === 'apps' || g.id === 'manage' ? <SidebarGroupLabel className="group-data-[collapsible=icon]:hidden">{g.label}</SidebarGroupLabel> : null}
              <SidebarGroupContent>
                <NavList items={g.items} />
              </SidebarGroupContent>
            </SidebarGroup>
          ),
        )}
      </SidebarContent>
      <SidebarFooter className="border-r border-sidebar-border pt-1 pb-1 group-data-[collapsible=icon]:gap-0 group-data-[collapsible=icon]:px-0 group-data-[collapsible=icon]:py-0">
        {/* only when a quota of the tenant passes 80 %: no fixed widget */}
        {route.area === 'tenant' && (
          <div className="px-2 group-data-[collapsible=icon]:px-2.5">
            <QuotaAlert slug={route.tenant} manager={manager} compact={state === 'collapsed' && !isMobile} />
          </div>
        )}
        <NavList items={nav.bottom} />
      </SidebarFooter>
    </Sidebar>
  )
}

function TopBar({ session, route, band, bandImage }: { session: Session; route: Route; band: ShellBand; bandImage: { src: string | null; scrim: number } }) {
  const nav = useNav(session, route)
  const { isMobile } = useSidebar()
  // a plugin with a resource on the full page changes the band (contextband.ts): no search (when it asks), the
  // View | Edit switch in the middle, the people and the comments button next to the actions. Tenant, language,
  // theme, help, notifications and the person stay as they are.
  const ctxBand = useBand()
  const native = useCommentsState()
  const searchOn = band.search && !ctxBand?.hideSearch
  const modeSwitch = ctxBand?.mode && <ModeSwitch mode={ctxBand.mode} onChange={(value) => bandEmit('band.mode', { value })} />
  return (
    // the search stays in the middle; the sides keep their content and the search gives way when the bar is narrow
    <header
      className="msk-band band-surface @container sticky top-0 z-20 grid h-[50px] shrink-0 grid-cols-[minmax(max-content,1fr)_minmax(0,420px)_minmax(max-content,1fr)] items-center gap-3 bg-band px-4 text-band-foreground max-[900px]:flex"
      data-context-band={ctxBand ? 'on' : undefined}
      {...bandStyle(bandImage)}
    >
      <div className="flex min-w-0 items-center gap-2">
        {(band.logo || isMobile) && <SidebarTrigger className={cn(bandIcon, 'size-8')} aria-label={t('Open or close the sidebar')} />}
        <div className="max-[900px]:hidden">
          <TenantSwitcher session={session} route={route} />
        </div>
        <DevPill />
        {ctxBand?.back && !ctxBand.identity && <BackButton back={ctxBand.back} onBack={() => bandEmit('band.back', {})} />}
      </div>
      {ctxBand?.identity ? (
        <BandIdentity identity={ctxBand.identity} back={ctxBand.back} onBack={() => bandEmit('band.back', {})} />
      ) : searchOn ? (
        <BandSearch session={session} route={route} nav={nav} />
      ) : (
        <div className="flex justify-center max-[900px]:flex-1">{modeSwitch}</div>
      )}
      <div className="flex items-center gap-2 justify-self-end">
        {(searchOn || ctxBand?.identity) && modeSwitch}
        {ctxBand && <Presence people={ctxBand.presence} />}
        {ctxBand?.comments && (
          <CommentsButton
            comments={ctxBand.comments.resource ? { ...ctxBand.comments, open: native.open, count: native.count } : ctxBand.comments}
            onToggle={() => (ctxBand.comments?.resource ? toggleComments() : bandEmit('band.comments', {}))}
          />
        )}
        <BandActions session={session} route={route} band={band} />
      </div>
    </header>
  )
}

/** The rail of Teams (the built-in layout): the sidebar of shadcn, closed to icons or open. */
function RailFrame({ session, route, band, bandImage, children }: { session: Session; route: Route; band: ShellBand; bandImage: { src: string | null; scrim: number }; children: ReactNode }) {
  // opened or closed by the person: the state is kept in the browser and is the one at the next start
  const [open, setOpen] = useState(sidebarOpen)
  const change = (o: boolean) => {
    setOpen(o)
    try {
      localStorage.setItem(SIDEBAR_PREF, o ? '1' : '0')
    } catch {
      /* storage not available */
    }
  }
  return (
    <SidebarProvider open={open} onOpenChange={change} className="min-h-svh">
      <SkipLink />
      <AppSidebar session={session} route={route} band={band} />
      <SidebarInset className="min-w-0">
        <TopBar session={session} route={route} band={band} bandImage={bandImage} />
        <DevBanner session={session} route={route} />
        <MaintenanceBanner admin={session.user.is_system_admin} />
        <div id="main" tabIndex={-1} data-tour="content" className="msk-main flex min-h-0 flex-1 flex-col outline-none">
          {children}
        </div>
        <HelpLayer route={route} search={band.search} />
      </SidebarInset>
    </SidebarProvider>
  )
}

export default function Shell({ session, route, children }: { session: Session; route: Route; children: ReactNode }) {
  const band = bandOf(session)
  // the mode in use as a marker a layout stylesheet can read (it cannot see `html.dark`)
  const mode = useEffectiveMode()
  useLiveNotes(session)
  const layout = useLayoutInUse(session, route)
  const ctx = useTenantCtx(route.area === 'tenant' ? route.tenant : '')
  const config = route.area === 'tenant' ? ctx.data?.config : session.config
  const style = styleOf(config, layout)
  const bandImage = useBandImage(bandImageOf(config, layout, route.area === 'tenant' ? route.tenant : undefined))
  useLayoutStylesheet(layout)
  // the contextual band of a plugin page never outlives the route it was set on
  const routeKey = route.area === 'tenant' ? `${route.tenant}/${route.page}/${route.id ?? ''}` : route.area
  useEffect(() => resetBand(), [routeKey])
  // as soon as the person is in a tenant the others see them online, in every page; closing the shell (logout, tab) ends it
  const presenceTenant = route.area === 'tenant' ? route.tenant : ''
  useEffect(() => (presenceTenant ? startPresence(presenceTenant) : undefined), [presenceTenant])
  const commentsResource = useBand()?.comments?.resource ?? null
  useEffect(() => applyStyle(style, layout), [style, layout])
  return (
    <div className={cn('msk-shell contents', layout.class)} data-layout={layout.id} data-mode={mode}>
      {route.area === 'tenant' && commentsResource && <CommentsController tenant={route.tenant} resource={commentsResource} />}
      {route.area === 'tenant' && <AssistantDrawer session={session} route={route} />}
      {layout.decl.pattern === 'rail' ? (
        <RailFrame session={session} route={route} band={band} bandImage={bandImage}>
          {children}
        </RailFrame>
      ) : (
        <Frame session={session} route={route} band={band} layout={layout} bandImage={bandImage}>
          {children}
        </Frame>
      )}
    </div>
  )
}
