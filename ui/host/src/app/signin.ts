// How the people of a tenant sign in (local accounts or the identity provider of the tenant), from the
// public data of the sign-in page.

import type { LoginTenant } from '../types.ts'
import { useApi } from './core.ts'

export function useTenantSignIn(slug: string): 'local' | 'oidc' {
  const q = useApi<LoginTenant[]>(['login-tenants'], '/api/auth/tenants')
  return q.data?.find((x) => x.slug === slug)?.auth ?? 'local'
}

/** Whether the roles of the tenant come from its identity provider: they are read-only. */
export function useIdpRoles(slug: string): boolean {
  const q = useApi<LoginTenant[]>(['login-tenants'], '/api/auth/tenants')
  return q.data?.find((x) => x.slug === slug)?.idp_roles ?? false
}
