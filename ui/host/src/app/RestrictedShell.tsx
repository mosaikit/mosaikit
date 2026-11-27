// The frame of a person limited to one app or one resource (docs/shell-scope-plan.md): no sidebar, no Home, no
// search of other apps; the app takes the whole window under a slim bar that holds only the menu of the person.

import type { ReactNode } from 'react'
import type { Session } from '../types.ts'
import { UserMenu, SkipLink } from './slots.tsx'
import { bandOf } from './prefs.ts'
import { type Route } from './router.ts'
import { MaintenanceBanner } from './pages/operations.tsx'
import { useBrand } from '../brand.ts'

export default function RestrictedShell({ session, route, children }: { session: Session; route: Route; children: ReactNode }) {
  const band = bandOf(session)
  const brand = useBrand()
  return (
    <div className="msk-shell msk-restricted contents" data-testid="restricted-shell">
      <SkipLink />
      <div className="flex min-h-svh flex-col">
        <header className="flex h-10 shrink-0 items-center justify-between bg-band px-3 text-band-foreground">
          <span className="truncate text-[13px] font-semibold">{route.area === 'tenant' ? session.memberships.find((m) => m.slug === route.tenant)?.name : brand.name}</span>
          <UserMenu session={session} route={route} band={band} restricted />
        </header>
        <MaintenanceBanner admin={false} />
        <div id="main" tabIndex={-1} className="msk-main flex min-h-0 flex-1 flex-col outline-none">
          {children}
        </div>
      </div>
    </div>
  )
}
