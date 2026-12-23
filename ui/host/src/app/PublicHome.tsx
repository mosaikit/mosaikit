// «Anyone, listed in the Home»: publishing an item so that everybody sees it on the Home, also without signing in (read only).
// One section of the share dialog; the item menu of the Home and the Tenant Manager's page use the same calls.

import { usePublicRefresh } from './publicrefresh.ts'
import { useQueryClient } from '@tanstack/react-query'
import { Globe } from 'lucide-react'
import { useState } from 'react'
import { toast } from 'sonner'
import { api, errText } from '../api.ts'
import type { TenantContext } from '../types.ts'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Switch } from '@/components/ui/switch'
import { StateBadge } from './ReviewState.tsx'
import type { PublicationRequest } from './publication.ts'
import { fmtDate } from '../api.ts'
import { useApi } from './core.ts'
import { t } from './i18n.ts'

const enc = encodeURIComponent

interface State {
  published: boolean
  enabled: boolean
  can_publish: boolean
  inside: number
  /** how a published folder covers what is in it */
  scope?: 'tree' | 'level' | null
  inside_level?: number
  inside_tree?: number
  /** a reviewer decides before the item goes on the Home */
  review_required?: boolean
  /** the latest request of the item */
  review?: PublicationRequest | null
}

export default function PublicHomeSection({ ctx, resourceId }: { ctx: TenantContext; resourceId: string }) {
  const slug = ctx.tenant.slug
  const url = `/api/t/${enc(slug)}/resources/${resourceId}/public`
  const st = useApi<State>(['public-state', resourceId], url)
  const refresh = usePublicRefresh(slug)
  const qc = useQueryClient()
  const [busy, setBusy] = useState(false)
  const [pick, setPick] = useState<'tree' | 'level'>('tree')
  const s = st.data
  async function toggle(on: boolean, scope?: 'tree' | 'level') {
    setBusy(true)
    try {
      const r = await api<{ status?: 'published' | 'requested' }>(on ? 'PUT' : 'DELETE', on && scope ? `${url}?scope=${scope}` : url)
      toast.success(on ? (r?.status === 'requested' ? t('Asked for review') : t('Published on the home')) : t('Removed from the home'))
      void qc.invalidateQueries({ queryKey: ['public-state', resourceId] })
      refresh()
    } catch (e) {
      toast.error(errText(e))
    } finally {
      setBusy(false)
    }
  }
  if (!s) return null
  const rv = s.review ?? null
  const asking = !s.published && !!s.review_required
  const waiting = !s.published && rv?.state === 'requested'
  const changing = s.published && rv?.state === 'requested' && rv.request_type === 'change'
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
        {t('Anyone, listed in the Home')}
      </h3>
      <label className="flex items-start gap-3 text-sm">
        <Switch checked={s.published} disabled={busy || (!s.can_publish && !s.published) || !s.enabled || waiting} onCheckedChange={(v) => void toggle(v, pick)} aria-label={t('Anyone, listed in the Home')} data-testid="public-home-switch" />
        <span className="grid gap-0.5">
          <span>{t('Anybody, also without signing in, finds it listed on the Home and can read it. It is not the public link: the link stays a secret address and is never listed.')}</span>
          {asking && <span className="text-xs text-muted-foreground">{t('A reviewer decides before it goes on the Home: switching it on asks for their approval.')}</span>}
          {reason && <span className="text-xs text-muted-foreground">{reason}</span>}
        </span>
      </label>
      {rv && (waiting || (!s.published && rv.state === 'refused') || (s.published && rv.state === 'approved')) && (
        <div className="grid gap-1.5 rounded-md border p-2 text-xs" data-testid="public-home-review">
          <span className="flex flex-wrap items-center gap-2">
            <StateBadge state={rv.state} />
            <span className="text-muted-foreground">{fmtDate(rv.decided_at ?? rv.created_at)}</span>
            {waiting && (
              <Button size="sm" variant="outline" className="ml-auto" disabled={busy} data-testid="public-home-takeback" onClick={() => void toggle(false)}>
                {t('Take back the request')}
              </Button>
            )}
          </span>
          {rv.state === 'refused' && (
            <span>
              {rv.reason ? t('Refused: {reason}', { reason: rv.reason }) : t('Refused.')} {t('You can change the item and ask again.')}
            </span>
          )}
          {rv.state === 'approved' && <span>{t('Approved by {name}.', { name: rv.decided_by ?? '' })}</span>}
          {waiting && <span className="text-muted-foreground">{t('Waiting for a reviewer.')}</span>}
        </div>
      )}
      {changing && (
        <p role="note" className="flex flex-wrap items-center gap-2 rounded-md border border-amber-500/40 bg-amber-500/10 p-2 text-xs" data-testid="public-home-changed">
          <Badge variant="outline" className="font-normal">
            {t('Requested')}
          </Badge>
          {t('Changed since it was approved: waiting for a reviewer; stays public meanwhile.')}
        </p>
      )}
      {(s.inside_tree ?? 0) > 0 && (s.can_publish || s.published) && (
        <fieldset className="grid gap-1.5 text-sm" data-testid="public-home-scope" disabled={busy}>
          <legend className="mb-1 text-xs font-medium text-muted-foreground">{t('What is public in this folder')}</legend>
          {(['tree', 'level'] as const).map((v) => (
            <label key={v} className="flex items-start gap-2">
              <input
                type="radio"
                name={`scope-${resourceId}`}
                className="mt-1"
                checked={(s.published ? (s.scope ?? 'tree') : pick) === v}
                data-testid={`public-home-scope-${v}`}
                onChange={() => (s.published ? void toggle(true, v) : setPick(v))}
              />
              <span>
                {v === 'tree' ? t('This folder and the folders below it ({n} items)', { n: s.inside_tree ?? 0 }) : t('This level only: what is directly in the folder ({n} items)', { n: s.inside_level ?? 0 })}
              </span>
            </label>
          ))}
        </fieldset>
      )}
      {!s.published && s.can_publish && s.inside > 0 && (
        <p role="note" className="rounded-md border border-amber-500/40 bg-amber-500/10 p-2 text-xs" data-testid="public-home-inside">
          {t('It is a folder with {n} items. They become public too, and so will everything added to it later.', { n: (pick === 'level' ? s.inside_level : s.inside_tree) ?? s.inside })}
        </p>
      )}
      {s.published && s.inside > 0 && <p className="text-xs text-muted-foreground">{t('The {n} items inside it are public too.', { n: s.inside })}</p>}
    </section>
  )
}
