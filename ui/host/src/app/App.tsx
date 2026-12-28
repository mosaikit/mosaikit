// The shell of Mosaikit: sign-in, then the frame with the page of the route.

import { useEffect, useRef } from 'react'
import { useQueryClient } from '@tanstack/react-query'
import { Loader2, LogOut } from 'lucide-react'
import { api, errText, isUnavailable, setUnauthorizedHandler } from '../api.ts'
import { reloadBrand } from '../brand.ts'
import type { Session } from '../types.ts'
import { Toaster } from '@/components/ui/sonner'
import { TooltipProvider } from '@/components/ui/tooltip'
import { Button } from '@/components/ui/button'
import { useSession, useTenantCtx } from './core.ts'
import DevShell from './DevTools.tsx'
import { setLanguageContext, useLang, t } from './i18n.ts'
import { useFavicon } from './mark.ts'
import { UiServices } from './services.tsx'
import { Empty } from './kit.tsx'
import Login from './Login.tsx'
import { NotificationsPage } from './notifications.tsx'
import { AdminOverview, AdminSystem, AdminTenant, AdminTenants } from './pages/admin.tsx'
import { AdminPluginPage, AdminPlugins, TenantPlugins } from './pages/plugins.tsx'
import { AccountPage } from './pages/common.tsx'
import { LogPage, TrashPage } from './pages/history.tsx'
import { SchedulesPage } from './pages/schedules.tsx'
import { MonitoringPage } from './pages/operations.tsx'
import { AdminPeople, AdminPersonPage, GroupPage, ItemPage, PersonPage, PluginAccessPage, RequestsPage, ResetPage, ConfirmPage } from './pages/people.tsx'
import CustomPage from './CustomPage.tsx'
import ReviewsPage from './Reviews.tsx'
import { Manage, PluginPage, Shares, TenantHome, TenantOverview, TenantSettingsPage, Usage } from './pages/tenant.tsx'
import { go, href, parse, to, useHash, type Route } from './router.ts'
import Shell from './Shell.tsx'
import RestrictedShell from './RestrictedShell.tsx'
import { scopeTarget } from './scope.ts'
import { registerThemes, setContrast, setDefaultMode, setPreset } from './theme.ts'

const LAST_TENANT = 'msk_tenant'

/** Where whoever signed in must be: the administrator in the platform, the others in one of their tenants;
 *  the old addresses lead to the new home. */
function landing(s: Session, r: Route, hash: string): string | null {
  if (r.area === 'reset' || r.area === 'register') return null
  // a visitor stays in the tenant that let them in; the sign-in page is open to them (the explicit address), a bare
  // address and the pages that need a person lead to the Home
  if (s.anonymous) {
    const slug = s.memberships[0]?.slug
    if (!slug) return null
    if (r.area === 'login') return hash.replace(/^#\/?/, '') === '' ? to.tenant(slug) : null
    if (r.area === 'admin') return null
    if (r.area !== 'tenant' || r.tenant !== slug) return to.tenant(slug)
    return ['home', 'plugin', 'item', 'page'].includes(r.page) ? null : to.tenant(slug)
  }
  const canonical = r.area === 'login' ? null : href(r)
  if (s.user.is_system_admin) return r.area === 'admin' ? (canonical !== hash ? canonical : null) : to.admin()
  if (r.area === 'tenant' && s.memberships.some((m) => m.slug === r.tenant)) return canonical !== hash ? canonical : null
  let last = ''
  try {
    last = localStorage.getItem(LAST_TENANT) ?? ''
  } catch {
    /* storage not available */
  }
  const slug = [last, s.user.home_tenant_slug].find((x) => s.memberships.some((m) => m.slug === x)) ?? s.memberships[0]?.slug
  // the landing page of the home tenant (Identity and texts): an app instead of Home
  const page = slug === s.user.home_tenant_slug ? s.config?.['identity.landing'] : undefined
  if (slug && typeof page === 'string' && page !== 'home') return to.plugin(slug, page)
  return slug ? to.tenant(slug, 'overview') : null
}

/** A session without any tenant to work in (every membership suspended meanwhile): a clear page with
 *  Sign out instead of a shell that cannot load anything. Signing in again is refused with the same
 *  reason (`membership_suspended`). */
function NoTenant() {
  const qc = useQueryClient()
  async function signOut() {
    try {
      await api('POST', '/api/auth/logout')
    } catch {
      /* session already closed */
    }
    qc.setQueryData(['session'], null)
    qc.removeQueries({ predicate: (q) => q.queryKey[0] !== 'session' })
    go('#/')
  }
  return (
    <main className="flex h-full items-center justify-center p-6">
      <Empty title={t('Your access to the tenant is suspended')}>
        <p className="max-w-sm text-sm text-muted-foreground">{t('There is no tenant you can work in now. Ask the Tenant Manager of your tenant.')}</p>
        <Button className="mt-4" onClick={() => void signOut()}>
          <LogOut />
          {t('Sign out')}
        </Button>
      </Empty>
    </main>
  )
}

function Page({ session, route }: { session: Session; route: Route }) {
  if (route.area === 'admin') {
    if (route.page === 'tenants') return <AdminTenants />
    if (route.page === 'tenant') return <AdminTenant id={route.id!} section={route.section} />
    if (route.page === 'people') return <AdminPeople />
    if (route.page === 'person') return <AdminPersonPage id={route.id!} tab={route.section} />
    if (route.page === 'plugins') return <AdminPlugins section={route.section} />
    if (route.page === 'plugin') return <AdminPluginPage id={route.id!} tab={route.section} />
    if (route.page === 'system') return <AdminSystem session={session} section={route.section} />
    if (route.page === 'account') return <AccountPage session={session} route={route} />
    if (route.page === 'notifications') return <NotificationsPage session={session} route={route} />
    if (route.page === 'log') return <LogPage />
    if (route.page === 'monitoring') return <MonitoringPage section={route.section} />
    return <AdminOverview session={session} />
  }
  if (route.area === 'tenant') {
    const manager = session.memberships.find((m) => m.slug === route.tenant)?.role === 'tenant_manager'
    if (route.page === 'plugin') return <PluginPage session={session} slug={route.tenant} id={route.id!} at={route.section} />
    if (route.page === 'account') return <AccountPage session={session} route={route} />
    if (route.page === 'notifications') return <NotificationsPage session={session} route={route} />
    if (route.page === 'requests') return <RequestsPage slug={route.tenant} />
    // before the gate: reviewers who are not Tenant Managers reach it
    if (route.page === 'reviews') return <ReviewsPage slug={route.tenant} tab={route.section} />
    if (route.page === 'page') return <CustomPage session={session} slug={route.tenant} id={route.id!} />
    if (route.page === 'item') return <ItemPage slug={route.tenant} id={route.id!} />
    if (route.page === 'trash') return <TrashPage slug={route.tenant} />
    if (route.page !== 'home' && route.page !== 'overview' && !manager) return <Empty title={t('Reserved to Tenant Managers')} />
    if (route.page === 'overview') return <TenantOverview session={session} slug={route.tenant} />
    if (route.page === 'person') return <PersonPage slug={route.tenant} id={route.id!} tab={route.section} />
    if (route.page === 'group') return <GroupPage slug={route.tenant} id={route.id!} tab={route.section} />
    if (route.page === 'plugins' && route.section) return <PluginAccessPage slug={route.tenant} plugin={route.section} />
    if (route.page === 'manage') return <Manage slug={route.tenant} section={route.section} />
    if (route.page === 'plugins') return <TenantPlugins slug={route.tenant} />
    if (route.page === 'shares') return <Shares slug={route.tenant} />
    if (route.page === 'usage') return <Usage slug={route.tenant} section={route.section} />
    if (route.page === 'log') return <LogPage slug={route.tenant} />
    if (route.page === 'schedules') return <SchedulesPage slug={route.tenant} />
    if (route.page === 'settings') return <TenantSettingsPage session={session} slug={route.tenant} section={route.section} />
    return <TenantHome session={session} slug={route.tenant} />
  }
  return null
}

export default function App() {
  const qc = useQueryClient()
  const session = useSession()
  const hash = useHash()
  const uiLang = useLang() // with the new language everything is drawn again
  // ...and the data of the server, which carry the texts of the plugins in that language
  const shownLanguage = useRef(uiLang)
  useEffect(() => {
    if (shownLanguage.current === uiLang) return
    shownLanguage.current = uiLang
    void qc.invalidateQueries({ predicate: (q) => q.queryKey[0] !== 'session' })
  }, [uiLang, qc])
  const route = parse(hash)
  useFavicon()
  // signed out by the server (expired session, or maintenance that started meanwhile): the sign-in page,
  // with the brand asked again so that it shows the notice of a maintenance
  useEffect(
    () =>
      setUnauthorizedHandler(() => {
        // a visitor asked for something that needs a person: the page that asked shows it, the shell stays
        if (qc.getQueryData<Session | null>(['session'])?.anonymous) return
        qc.setQueryData(['session'], null)
        reloadBrand()
      }),
    [qc],
  )
  const s = session.data
  const target = s ? landing(s, route, hash) : null
  // the theme of the tenant one works in, otherwise the one of the platform
  const ctx = useTenantCtx(s && route.area === 'tenant' ? route.tenant : '')
  const preset = route.area === 'tenant' ? ctx.data?.theme?.preset : s?.theme
  // the themes of the theme editor known to the session and to the tenant, before choosing one
  useEffect(() => registerThemes(s?.themes), [s?.themes])
  useEffect(() => registerThemes(ctx.data?.themes), [ctx.data?.themes])
  useEffect(() => setPreset(preset), [preset])
  // high contrast follows the person (saved with them)
  const contrast = s?.me?.contrast
  useEffect(() => {
    if (contrast !== undefined) setContrast(contrast)
  }, [contrast])
  // languages, formats and default mode of the tenant one works in, otherwise of the home tenant (the
  // platform's for the Administrator)
  const config = route.area === 'tenant' ? ctx.data?.config : s?.config
  const known = !!config
  const enabled = JSON.stringify(config?.['lang.enabled'] ?? null)
  const language = config?.['lang.default'] as string | undefined
  const locale = config?.['format.locale'] as string | undefined
  const mode = config?.['appearance.mode'] as string | undefined
  useEffect(() => {
    if (!known) return
    setLanguageContext({ enabled: (JSON.parse(enabled) as string[] | null) ?? undefined, language, locale })
    setDefaultMode(mode)
  }, [known, enabled, language, locale, mode])
  // a person limited to one app or one resource: everything else leads back to it (the kernel enforces it)
  const scope = route.area === 'tenant' ? ctx.data?.scope : undefined
  const scoped = scopeTarget(route, scope)
  const wait = !!s && route.area === 'tenant' && ctx.isLoading && s.memberships.find((m) => m.slug === route.tenant)?.role !== 'tenant_manager'
  useEffect(() => {
    if (target) go(target)
    else if (scoped) go(scoped)
  }, [target, scoped])
  useEffect(() => {
    if (route.area === 'tenant')
      try {
        localStorage.setItem(LAST_TENANT, route.tenant)
      } catch {
        /* storage not available */
      }
  }, [route])

  if (session.isLoading)
    return (
      <div className="flex h-full flex-col items-center justify-center gap-3 text-muted-foreground">
        <Loader2 className="size-6 animate-spin" />
        {isUnavailable(session.failureReason) && <p role="status">{errText(session.failureReason)}</p>}
      </div>
    )
  return (
    <UiServices>
      <TooltipProvider delayDuration={300}>
        <DevShell session={s ?? undefined} route={route}>
        {route.area === 'reset' ? (
          // the page of a link to choose a new password works with or without a session
          <ResetPage token={route.token} />
        ) : route.area === 'register' ? (
          <ConfirmPage token={route.token} />
        ) : s?.anonymous && target ? null /* a bare address of a visitor: on its way to the Home, no flash of the sign-in page */ : !s || (s.anonymous && (route.area === 'login' || route.area === 'admin')) ? (
          <Login door={route.area === 'login' ? route.door : route.area === 'admin' ? 'admin' : 'tenant'} tenant={route.area === 'login' ? route.tenant : undefined} />
        ) : !s.user.is_system_admin && s.memberships.length === 0 ? (
          <NoTenant />
        ) : target || scoped ? null : wait ? (
          <div className="flex h-full items-center justify-center text-muted-foreground">
            <Loader2 className="size-6 animate-spin" />
          </div>
        ) : scope ? (
          <RestrictedShell session={s} route={route}>
            <Page session={s} route={route} />
          </RestrictedShell>
        ) : (
          <Shell session={s} route={route}>
            <Page session={s} route={route} />
          </Shell>
        )}
        </DevShell>
      </TooltipProvider>
      <Toaster richColors closeButton position="bottom-right" containerAriaLabel={t('Notifications')} />
    </UiServices>
  )
}
