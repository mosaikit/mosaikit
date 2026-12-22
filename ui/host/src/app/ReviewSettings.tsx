// Tenant settings › Sharing: review of the publications on the Home. The switches live in the settings of the
// tenant (saved with the page); the reviewers are a list of their own, saved apart.

import { useState } from 'react'
import { useQueryClient } from '@tanstack/react-query'
import { TriangleAlert, UserRound, Users, X } from 'lucide-react'
import { toast } from 'sonner'
import { api, errText } from '../api.ts'
import type { TenantSettings } from '../types.ts'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Switch } from '@/components/ui/switch'
import PrincipalPicker from './PrincipalPicker.tsx'
import { useApi, useTenantCtx } from './core.ts'
import { t } from './i18n.ts'
import { usePublicationSummary, type Reviewer } from './publication.ts'

const enc = encodeURIComponent

function Reviewers({ slug }: { slug: string }) {
  const path = `/api/t/${enc(slug)}/publication/reviewers`
  const q = useApi<Reviewer[]>(['pub-reviewers', slug], path)
  const qc = useQueryClient()
  const [list, setList] = useState<Reviewer[] | null>(null)
  const [pick, setPick] = useState(false)
  const [busy, setBusy] = useState(false)
  const cur = list ?? q.data ?? []
  const dirty = list !== null && JSON.stringify(list.map((r) => r.principal_type + r.principal_id)) !== JSON.stringify((q.data ?? []).map((r) => r.principal_type + r.principal_id))
  async function save() {
    setBusy(true)
    try {
      await api('PUT', path, cur)
      toast.success(t('Reviewers saved'))
      setList(null)
      void qc.invalidateQueries({ queryKey: ['pub-reviewers', slug] })
      void qc.invalidateQueries({ queryKey: ['publication-summary', slug] })
    } catch (e) {
      toast.error(errText(e))
    } finally {
      setBusy(false)
    }
  }
  return (
    <div className="grid gap-2" data-testid="reviewers-editor">
      <b className="text-sm">{t('Reviewers')}</b>
      <span className="text-xs text-muted-foreground">{t('People and groups who approve or refuse the publications. Tenant Managers always review.')}</span>
      <ul className="flex flex-wrap gap-1.5">
        {cur.map((r) => (
          <li key={r.principal_type + r.principal_id}>
            <Badge variant="secondary" className="gap-1">
              {r.principal_type === 'group' ? <Users className="size-3" /> : <UserRound className="size-3" />}
              {r.name}
              <button type="button" aria-label={t('Remove')} onClick={() => setList(cur.filter((x) => x !== r))}>
                <X className="size-3" />
              </button>
            </Badge>
          </li>
        ))}
        {!cur.length && <li className="text-xs text-muted-foreground">{t('Only the Tenant Managers review.')}</li>}
      </ul>
      <div className="flex gap-2">
        <Button size="sm" variant="outline" onClick={() => setPick(true)}>
          {t('Add reviewers')}
        </Button>
        {dirty && (
          <Button size="sm" disabled={busy} onClick={() => void save()} data-testid="reviewers-save">
            {t('Save reviewers')}
          </Button>
        )}
      </div>
      <PrincipalPicker
        slug={slug}
        request={pick ? { kind: 'both', title: t('Choose reviewers'), exclude: cur.map((r) => ({ type: r.principal_type, id: r.principal_id })) } : null}
        onDone={(picked) => {
          setPick(false)
          const add = picked.filter((p) => p.type !== 'all').map((p) => ({ principal_type: p.type as 'user' | 'group', principal_id: p.id, name: p.name }))
          if (add.length) setList([...cur, ...add])
        }}
      />
    </div>
  )
}

/** The card of the review: on or off, the exceptions per kind, who decides. */
export default function ReviewSettings({ slug, s, setV }: { slug: string; s: TenantSettings; setV: (s: TenantSettings) => void }) {
  const ctx = useTenantCtx(slug)
  const sum = usePublicationSummary(slug).data
  const kinds = s.publication_review_kinds ?? {}
  // every kind of resource of the installed apps; a key already set stays in the list
  const known = (ctx.data?.plugins ?? []).flatMap((p) => (p.resources ?? []).map((r) => ({ key: `${p.id}/${r.name}`, label: `${p.label} › ${r.label || r.name}` })))
  const rows = [...known, ...Object.keys(kinds).filter((k) => !known.some((x) => x.key === k)).map((k) => ({ key: k, label: k }))]
  const setKind = (key: string, v: string) => {
    const next = { ...kinds }
    if (v === 'default') delete next[key]
    else next[key] = v === 'ask'
    setV({ ...s, publication_review_kinds: next })
  }
  return (
    <Card className="mt-6" data-testid="review-settings">
      <CardHeader>
        <CardTitle>{t('Review of publications')}</CardTitle>
        <CardDescription>{t('A reviewer approves an item before it appears on the Home.')}</CardDescription>
      </CardHeader>
      <CardContent className="grid gap-5">
        <label className="flex items-center justify-between gap-4">
          <span>
            <b className="block text-sm">{t('Review publications before they go on the Home')}</b>
            <span className="text-xs text-muted-foreground">{t('Authors ask to publish; a reviewer approves or refuses, with a reason.')}</span>
          </span>
          <Switch data-testid="review-required-switch" checked={s.publication_review_required} onCheckedChange={(x) => setV({ ...s, publication_review_required: x })} aria-label={t('Review publications before they go on the Home')} />
        </label>
        {sum?.review_on && (sum.nobody || sum.only_managers) && (
          <p role="note" className="flex items-start gap-2 rounded-md border border-amber-500/40 bg-amber-500/10 p-2 text-xs" data-testid="review-warning">
            <TriangleAlert className="mt-0.5 size-3.5 shrink-0" />
            {t('Only Tenant Managers can review: add reviewers or accept this.')}
          </p>
        )}
        {s.publication_review_required && (
          <>
            <label className="flex items-center justify-between gap-4">
              <span>
                <b className="block text-sm">{t('The author of a request may decide it too')}</b>
                <span className="text-xs text-muted-foreground">{t('Otherwise another reviewer must decide (four eyes).')}</span>
              </span>
              <Switch checked={s.publication_review_self} onCheckedChange={(x) => setV({ ...s, publication_review_self: x })} aria-label={t('The author of a request may decide it too')} />
            </label>
            {rows.length > 0 && (
              <div className="grid gap-2">
                <b className="text-sm">{t('Exceptions per kind of item')}</b>
                <span className="text-xs text-muted-foreground">{t('Ask for review or publish directly, for one kind of item.')}</span>
                <ul className="grid gap-1.5">
                  {rows.map((r) => (
                    <li key={r.key} className="flex items-center justify-between gap-3 text-sm">
                      <span className="min-w-0 truncate">{r.label}</span>
                      <Select value={r.key in kinds ? (kinds[r.key] ? 'ask' : 'direct') : 'default'} onValueChange={(v) => setKind(r.key, v)}>
                        <SelectTrigger className="w-52" aria-label={r.label}>
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          <SelectItem value="default">{t('Like the rest')}</SelectItem>
                          <SelectItem value="ask">{t('Ask for review')}</SelectItem>
                          <SelectItem value="direct">{t('Publish directly')}</SelectItem>
                        </SelectContent>
                      </Select>
                    </li>
                  ))}
                </ul>
              </div>
            )}
            <Reviewers slug={slug} />
          </>
        )}
      </CardContent>
    </Card>
  )
}
