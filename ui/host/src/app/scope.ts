// Restricted access (docs/shell-scope-plan.md): a person limited to one app, or to one resource of it. The kernel
// enforces it (the context carries `scope`); the shell only follows it: no sidebar, no Home, every route that is
// not the app (or the personal pages) leads back to the app.

import type { TenantScope } from '../types.ts'
import { to, type Route } from './router.ts'

/** The pages a restricted person keeps: the app itself and the personal pages. */
export function allowedInScope(route: Route, scope: TenantScope): boolean {
  if (route.area !== 'tenant') return false
  if (route.page === 'account' || route.page === 'notifications') return true
  return route.page === 'plugin' && route.id === scope.app
}

/** Where a restricted person lands: the detail of the resource, or the app. */
export function scopeLanding(slug: string, scope: TenantScope): string {
  return scope.resource ? to.plugin(slug, scope.app, scope.resource) : to.plugin(slug, scope.app)
}

/** The address a restricted person must be sent to from `route` (`null`: they may stay). */
export function scopeTarget(route: Route, scope: TenantScope | null | undefined): string | null {
  if (!scope || route.area !== 'tenant' || allowedInScope(route, scope)) return null
  return scopeLanding(route.tenant, scope)
}
