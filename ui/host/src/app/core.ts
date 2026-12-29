// Common hooks of the shell: session and data (TanStack Query), changes with their message.

import { useInfiniteQuery, useMutation, useQuery, useQueryClient, type QueryKey } from '@tanstack/react-query'
import { toast } from 'sonner'
import { api, ApiError, errText, isUnavailable, setCsrf } from '../api.ts'
import { reloadBrand, retryDelay } from '../brand.ts'
import type { Config, LoginTenant, PluginView, Session, TenantContext } from '../types.ts'
export { useConfirm } from './confirm.ts'

/** Nobody is signed in: the session of a visitor, when the tenant of the address (or the only tenant) lets visitors in. */
async function anonymousSession(): Promise<Session | null> {
  const m = /^#\/t\/([^/]+)/.exec(window.location.hash)
  let slug = m ? decodeURIComponent(m[1]) : ''
  if (!slug && !/^#\/(login|admin|reset)/.test(window.location.hash)) {
    try {
      const all = await api<LoginTenant[]>('GET', '/api/auth/tenants')
      if (all.length === 1 && all[0].public) slug = all[0].slug
    } catch {
      /* no tenant to offer: the sign-in page */
    }
  }
  if (!slug) return null
  try {
    return await api<Session>('GET', `/api/auth/public-session/${encodeURIComponent(slug)}`)
  } catch {
    return null
  }
}

/** The session: `null` if nobody signed in. */
export function useSession() {
  return useQuery({
    queryKey: ['session'],
    queryFn: async () => {
      try {
        const s = await api<Session>('GET', '/api/session')
        setCsrf(s.csrf)
        return s
      } catch (e) {
        // signed out, or only the Administrators work (maintenance): the sign-in page with the notice
        if (e instanceof ApiError && e.code === 'maintenance') {
          reloadBrand()
          return null
        }
        if (e instanceof ApiError && e.status === 401) return anonymousSession()
        throw e
      }
    },
    // while the server does not answer (restarting, unreachable) the session is asked again
    retry: (_n, e) => isUnavailable(e),
    retryDelay,
    staleTime: 60_000,
  })
}

export function useSessionValue(): Session {
  const { data } = useSession()
  if (!data) throw new Error('sessione assente')
  return data
}

/** Context of the active tenant: role, active plugins, preferences. */
export function useTenantCtx(slug: string) {
  return useQuery({
    queryKey: ['ctx', slug],
    queryFn: () => api<TenantContext>('GET', `/api/t/${encodeURIComponent(slug)}/context`),
    enabled: !!slug,
  })
}

/** The settings in use where one is: the tenant of the address, otherwise the home tenant of the person
 *  (the platform's for the Administrator). */
export function useConfig(slug?: string): Config {
  const s = useSession().data
  const ctx = useTenantCtx(slug ?? '')
  return (slug ? ctx.data?.config : undefined) ?? s?.config ?? {}
}

/** The minimum length of passwords in use (for the hints next to the fields). */
export function passwordMin(c: Config): number {
  const n = Number(c['security.password_min'])
  return Number.isFinite(n) && n >= 10 ? n : 10
}

export function useApi<T>(key: QueryKey, path: string | null, o: { refetchInterval?: number } = {}) {
  return useQuery({ queryKey: key, queryFn: () => api<T>('GET', path!), enabled: !!path, refetchInterval: o.refetchInterval })
}

/** A page of a long list from the server: the rows, how many match in all, the cursor of the next one. */
export interface PageOf<T> {
  items: T[]
  total: number
  next: string | null
}

/** Pages of a long list (`?limit=…&cursor=…` plus the filters in `params`): the rows loaded so far, the
 *  total of the filter and «load more». The first page also carries what the list adds (e.g. `counts`). */
export function usePaged<T, P extends PageOf<T> = PageOf<T>>(key: QueryKey, path: string | null, params: Record<string, string | undefined> = {}, limit = 50) {
  const qs = new URLSearchParams(Object.entries(params).filter((e): e is [string, string] => !!e[1]))
  qs.set('limit', String(limit))
  const q = useInfiniteQuery({
    queryKey: [...key, qs.toString()],
    queryFn: ({ pageParam }) => api<P>('GET', `${path}?${qs.toString()}${pageParam ? `&cursor=${encodeURIComponent(pageParam)}` : ''}`),
    initialPageParam: '',
    getNextPageParam: (last) => last.next ?? undefined,
    enabled: !!path,
  })
  const pages = q.data?.pages ?? []
  return {
    items: pages.flatMap((p) => p.items),
    total: pages[0]?.total ?? 0,
    first: pages[0] as P | undefined,
    more: q.hasNextPage,
    loadMore: () => void q.fetchNextPage(),
    loadingMore: q.isFetchingNextPage,
    isLoading: q.isLoading,
    error: q.error,
    /** the ids of every row of the filter (for «select all»: up to 10,000), from `?ids=true` */
    allIds: async () => (await api<{ ids?: string[] }>('GET', `${path}?${qs.toString()}&ids=true`)).ids ?? [],
  }
}

/** A change: on success a message and the refresh of the given queries. */
export function useAction<A>(fn: (a: A) => Promise<unknown>, o: { ok?: string | ((a: A) => string); invalidate?: QueryKey[] } = {}) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: fn,
    onSuccess: (_r, a) => {
      if (o.ok) toast.success(typeof o.ok === 'function' ? o.ok(a) : o.ok)
      o.invalidate?.forEach((k) => void qc.invalidateQueries({ queryKey: k }))
    },
    onError: (e) => toast.error(errText(e)),
  })
}

/** An app: a plugin with pages of its own, in the sidebar and on the Home (not a service, not an
 *  extension, whose pages open only inside the plugin they extend). */
export function isApp(p: PluginView): boolean {
  return p.has_ui && (p.kind ?? 'app') === 'app'
}

export function initials(name: string): string {
  return (
    name
      .split(/[\s.@_-]+/)
      .filter(Boolean)
      .slice(0, 2)
      .map((x) => x[0]!.toUpperCase())
      .join('') || '?'
  )
}
