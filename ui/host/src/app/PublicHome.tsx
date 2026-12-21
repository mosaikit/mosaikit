// «Public on the home»: publishing an item so that everybody sees it on the Home, also without signing in (read only).
// One section of the share dialog; the item menu of the Home and the Tenant Manager's page use the same calls.

import { useQueryClient } from '@tanstack/react-query'
import { Globe } from 'lucide-react'
import { useState } from 'react'
import { toast } from 'sonner'
import { api, errText } from '../api.ts'
import type { TenantContext } from '../types.ts'
import { Switch } from '@/components/ui/switch'
import { useApi } from './core.ts'
import { t } from './i18n.ts'

const enc = encodeURIComponent

interface State {
  published: boolean
  enabled: boolean
  can_publish: boolean
  inside: number
}

/** Refreshes what shows the publication: the Home catalog and the Tenant Manager's list. */
export function usePublicRefresh(slug: string) {
  const qc = useQueryClient()
  return () => {
    void qc.invalidateQueries({ queryKey: ['catalog', slug] })
    void qc.invalidateQueries({ queryKey: ['public-items', slug] })
  }
}

export default function PublicHomeSection({ ctx, resourceId }: { ctx: TenantContext; resourceId: string }) {
  const slug = ctx.tenant.slug
  const url = `/api/t/${enc(slug)}/resources/${resourceId}/public`
  const st = useApi<State>(['public-state', resourceId], url)
  const refresh = usePublicRefresh(slug)
  const qc = useQueryClient()
  const [busy, setBusy] = useState(false)
  const s = st.data
  async function toggle(on: boolean) {
    setBusy(true)
    try {
      await api(on ? 'PUT' : 'DELETE', url)
      toast.success(on ? t('Published on the home') : t('Removed from the home'))
      void qc.invalidateQueries({ queryKey: ['public-state', resourceId] })
      refresh()
    } catch (e) {
      toast.error(errText(e))
    } finally {
      setBusy(false)
    }
  }
  if (!s) return null
  const reason = !s.enabled
    ? t('Public access is turned off for this tenant (Tenant settings › Public access).')
    : !s.can_publish && !s.published
      ? ctx.tenant.settings.public_publish_managers_only
        ? t('Only the Tenant Managers publish on the home.')
        : t('You need the manage level on the item to publish it.')
      : null
  return (
    <section className="grid gap-3" data-testid="share-public-home">
      <h3 className="flex items-center gap-2 text-sm font-semibold">
        <Globe className="size-4" />
        {t('Public on the home')}
      </h3>
      <label className="flex items-start gap-3 text-sm">
        <Switch checked={s.published} disabled={busy || (!s.can_publish && !s.published) || !s.enabled} onCheckedChange={(v) => void toggle(v)} aria-label={t('Public on the home')} data-testid="public-home-switch" />
        <span className="grid gap-0.5">
          <span>{t('Anybody, also without signing in, sees it on the home. Read only.')}</span>
          {reason && <span className="text-xs text-muted-foreground">{reason}</span>}
        </span>
      </label>
      {!s.published && s.can_publish && s.inside > 0 && (
        <p role="note" className="rounded-md border border-amber-500/40 bg-amber-500/10 p-2 text-xs" data-testid="public-home-inside">
          {t('It is a folder with {n} items. They become public too, and so will everything added to it later.', { n: s.inside })}
        </p>
      )}
      {s.published && s.inside > 0 && <p className="text-xs text-muted-foreground">{t('The {n} items inside it are public too.', { n: s.inside })}</p>}
    </section>
  )
}
