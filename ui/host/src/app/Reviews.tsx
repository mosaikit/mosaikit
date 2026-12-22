// Reviews: the publications on the Home that wait for a reviewer, what was decided, and for the Tenant Managers
// the list of everything published. A person who is not a reviewer sees only their own requests.

import { useDeferredValue, useState } from 'react'
import { useQueryClient } from '@tanstack/react-query'
import { ChevronDown, ChevronRight } from 'lucide-react'
import { toast } from 'sonner'
import { api, fmtDate } from '../api.ts'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Textarea } from '@/components/ui/textarea'
import { isApp, useApi, useTenantCtx } from './core.ts'
import { t } from './i18n.ts'
import { Empty, ErrorBox, FillBody, FillPage, Loading, PageHeader, Tabs } from './kit.tsx'
import { StateBadge } from './ReviewState.tsx'
import { PublishedItems } from './pages/tenant.tsx'
import { reviewError, usePublicationSummary, type PublicationRequest } from './publication.ts'
import { to } from './router.ts'

const enc = encodeURIComponent
const LIMIT = 25

interface Filters {
  plugin: string
  decision: string
  person: string
  q: string
}
const NO_FILTER: Filters = { plugin: '', decision: '', person: '', q: '' }

function Describe({ slug, id }: { slug: string; id: string }) {
  const d = useApi<{ becomes_public: string[] }>(['pub-describe', slug, id], `/api/t/${enc(slug)}/publication/requests/${id}/describe`)
  if (d.isLoading) return <p className="text-xs text-muted-foreground">{t('Loading…')}</p>
  const list = d.data?.becomes_public ?? []
  if (d.error || !list.length) return <p className="text-xs text-muted-foreground">{t('The app does not say what becomes public. Open the item to check it.')}</p>
  return (
    <div className="grid gap-1 text-xs">
      <b>{t('What becomes public')}</b>
      <ul className="list-disc pl-5 text-muted-foreground">
        {list.map((x, i) => (
          <li key={i}>{x}</li>
        ))}
      </ul>
    </div>
  )
}

function Row({ slug, r, review, onDecide }: { slug: string; r: PublicationRequest; review: boolean; onDecide: (r: PublicationRequest, approve: boolean) => void }) {
  const [open, setOpen] = useState(false)
  const open_ = review && r.state === 'requested'
  return (
    <li className="grid gap-2 rounded-lg border p-3" data-testid="review-row" data-state={r.state}>
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="grid min-w-0 gap-0.5">
          <a className="truncate font-medium hover:underline" href={to.item(slug, r.resource_id)}>
            {r.title || t('Untitled')}
          </a>
          <span className="text-xs text-muted-foreground">
            {[r.plugin, r.kind, t('Asked by {name}', { name: r.requester }), fmtDate(r.created_at)].filter(Boolean).join(' · ')}
          </span>
        </div>
        <div className="flex items-center gap-2">
          <Badge variant="outline" className="font-normal">
            {r.request_type === 'change' ? t('Changed since it was approved') : t('New publication')}
          </Badge>
          {!open_ && <StateBadge state={r.state} />}
        </div>
      </div>
      {r.state !== 'requested' && (
        <p className="text-xs text-muted-foreground">
          {r.decided_by ? t('Decided by {name}, {when}', { name: r.decided_by, when: fmtDate(r.decided_at) }) : t('Taken back, {when}', { when: fmtDate(r.decided_at) })}
          {r.reason ? ` · ${t('Reason')}: ${r.reason}` : ''}
        </p>
      )}
      {open_ && (
        <>
          <button type="button" className="flex w-fit items-center gap-1 text-xs text-muted-foreground hover:text-foreground" aria-expanded={open} onClick={() => setOpen(!open)}>
            {open ? <ChevronDown className="size-3.5" /> : <ChevronRight className="size-3.5" />}
            {t('What becomes public')}
          </button>
          {open && <Describe slug={slug} id={r.id} />}
          <div className="flex justify-end gap-2">
            <Button size="sm" variant="outline" data-testid="review-refuse" onClick={() => onDecide(r, false)}>
              {t('Refuse')}
            </Button>
            <Button size="sm" data-testid="review-approve" onClick={() => onDecide(r, true)}>
              {t('Approve')}
            </Button>
          </div>
        </>
      )}
    </li>
  )
}

/** One list of requests (a tab): `review` shows the buttons of a reviewer on the open ones. */
function RequestList({ slug, tab, mine, review, filters }: { slug: string; tab: 'todo' | 'decided'; mine?: boolean; review: boolean; filters?: Filters }) {
  const f = filters ?? NO_FILTER
  const dq = useDeferredValue(f.q)
  const dp = useDeferredValue(f.person)
  const [page, setPage] = useState(0)
  const [filterKey, setFilterKey] = useState('')
  const key = [f.plugin, f.decision, dq, dp].join('|')
  if (key !== filterKey) {
    setFilterKey(key)
    setPage(0)
  }
  const qs = new URLSearchParams({ tab, plugin: f.plugin, decision: f.decision, person: dp, q: dq, offset: String(page * LIMIT), limit: String(LIMIT) })
  if (mine) qs.set('mine', 'true')
  const list = useApi<{ total: number; items: PublicationRequest[] }>(['pub-requests', slug, qs.toString()], `/api/t/${enc(slug)}/publication/requests?${qs}`)
  const qc = useQueryClient()
  const [target, setTarget] = useState<PublicationRequest | null>(null)
  const [reason, setReason] = useState('')
  const [busy, setBusy] = useState(false)
  const done = () => {
    void qc.invalidateQueries({ queryKey: ['pub-requests', slug] })
    void qc.invalidateQueries({ queryKey: ['publication-summary', slug] })
    void qc.invalidateQueries({ queryKey: ['public-items', slug] })
    void qc.invalidateQueries({ queryKey: ['catalog', slug] })
  }
  async function decide(r: PublicationRequest, approve: boolean, why?: string) {
    setBusy(true)
    try {
      await api('POST', `/api/t/${enc(slug)}/publication/requests/${r.id}/${approve ? 'approve' : 'refuse'}`, why ? { reason: why } : {})
      toast.success(approve ? t('Approved. The item is on the Home.') : t('Refused. The author is told why.'))
      setTarget(null)
      done()
    } catch (e) {
      toast.error(reviewError(e))
      done()
    } finally {
      setBusy(false)
    }
  }
  const total = list.data?.total ?? 0
  const filtered = !!(f.plugin || f.decision || dq || dp)
  return (
    <div className="grid gap-3">
      {list.error && <ErrorBox error={list.error} />}
      {list.isLoading ? (
        <Loading />
      ) : !total ? (
        filtered ? (
          <Empty filtered title={t('Nothing matches the filters')} />
        ) : tab === 'todo' ? (
          <Empty art="inbox" title={review ? t('Nothing to review') : t('No request is waiting')}>
            {review ? t('When someone asks to publish an item on the Home, it appears here.') : t('When you ask to publish an item on the Home, you see here what became of it.')}
          </Empty>
        ) : (
          <Empty art="documents" title={t('No decisions yet')}>
            {t('Approved, refused and taken back requests are listed here.')}
          </Empty>
        )
      ) : (
        <ul className="grid gap-2">
          {(list.data?.items ?? []).map((r) => (
            <Row
              key={r.id}
              slug={slug}
              r={r}
              review={review}
              onDecide={(x, approve) => {
                if (approve) void decide(x, true)
                else {
                  setReason('')
                  setTarget(x)
                }
              }}
            />
          ))}
        </ul>
      )}
      {total > LIMIT && (
        <div className="flex items-center justify-between text-xs text-muted-foreground">
          <span>{t('{from}–{to} of {total}', { from: page * LIMIT + 1, to: Math.min(total, (page + 1) * LIMIT), total })}</span>
          <span className="flex gap-1">
            <Button size="sm" variant="outline" disabled={page === 0} onClick={() => setPage(page - 1)}>
              {t('Previous')}
            </Button>
            <Button size="sm" variant="outline" disabled={(page + 1) * LIMIT >= total} onClick={() => setPage(page + 1)}>
              {t('Next')}
            </Button>
          </span>
        </div>
      )}
      <Dialog open={!!target} onOpenChange={(o) => !o && setTarget(null)}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{t('Refuse “{title}”?', { title: target?.title ?? '' })}</DialogTitle>
            <DialogDescription>{t('The item stays private. The author receives your reason and can ask again after changing it.')}</DialogDescription>
          </DialogHeader>
          <div className="grid gap-1.5">
            <Label htmlFor="review-reason">{t('Reason')}</Label>
            <Textarea id="review-reason" data-testid="review-reason" maxLength={500} rows={4} value={reason} onChange={(e) => setReason(e.target.value)} />
            <span className="text-right text-xs text-muted-foreground">{reason.length}/500</span>
          </div>
          <div className="flex justify-end gap-2">
            <Button variant="outline" onClick={() => setTarget(null)}>
              {t('Cancel')}
            </Button>
            <Button variant="destructive" data-testid="review-confirm-refuse" disabled={!reason.trim() || busy} onClick={() => target && void decide(target, false, reason.trim())}>
              {t('Refuse')}
            </Button>
          </div>
        </DialogContent>
      </Dialog>
    </div>
  )
}

function DecidedFilters({ slug, f, set }: { slug: string; f: Filters; set: (f: Filters) => void }) {
  const ctx = useTenantCtx(slug)
  const apps = (ctx.data?.plugins ?? []).filter(isApp)
  return (
    <div className="flex flex-wrap gap-2">
      <Input className="max-w-56" placeholder={t('Search title')} aria-label={t('Search title')} value={f.q} onChange={(e) => set({ ...f, q: e.target.value })} />
      <Input className="max-w-56" placeholder={t('Person')} aria-label={t('Person')} value={f.person} onChange={(e) => set({ ...f, person: e.target.value })} />
      <Select value={f.plugin || 'all'} onValueChange={(x) => set({ ...f, plugin: x === 'all' ? '' : x })}>
        <SelectTrigger className="w-44" aria-label={t('App')}>
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="all">{t('All apps')}</SelectItem>
          {apps.map((a) => (
            <SelectItem key={a.id} value={a.id}>
              {a.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      <Select value={f.decision || 'all'} onValueChange={(x) => set({ ...f, decision: x === 'all' ? '' : x })}>
        <SelectTrigger className="w-44" aria-label={t('Decision')}>
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="all">{t('Any decision')}</SelectItem>
          <SelectItem value="approved">{t('Approved')}</SelectItem>
          <SelectItem value="refused">{t('Refused')}</SelectItem>
          <SelectItem value="withdrawn">{t('Taken back')}</SelectItem>
        </SelectContent>
      </Select>
    </div>
  )
}

export default function ReviewsPage({ slug, tab }: { slug: string; tab?: string }) {
  const ctx = useTenantCtx(slug)
  const sum = usePublicationSummary(slug)
  const manager = ctx.data?.tenant.role === 'tenant_manager'
  const [filters, setFilters] = useState<Filters>(NO_FILTER)
  if (sum.isLoading || ctx.isLoading) return <Loading />
  const reviewer = !!sum.data?.review_on && !!sum.data?.is_reviewer
  const tabs = [
    { id: 'todo', label: t('To review'), count: sum.data?.pending || undefined, testid: 'reviews-tab-todo' },
    { id: 'decided', label: t('Decided'), testid: 'reviews-tab-decided' },
    ...(manager ? [{ id: 'published', label: t('All published'), testid: 'reviews-tab-published' }] : []),
  ]
  const cur = tabs.some((x) => x.id === tab) ? tab! : 'todo'
  return (
    <FillPage>
      <PageHeader title={reviewer ? t('Reviews') : t('My requests')} sub={reviewer ? t('Publications on the Home that wait for a decision') : t('Items you asked to publish on the Home and what became of them')} />
      {reviewer && <Tabs tabs={tabs} current={cur} href={(id) => to.tenant(slug, 'reviews', id === 'todo' ? undefined : id)} />}
      <FillBody className="flex flex-col gap-3 p-6 max-[620px]:p-4">
        <div data-testid="reviews-page" className="grid gap-3">
          {reviewer ? (
            <>
              {cur === 'todo' && <RequestList slug={slug} tab="todo" review />}
              {cur === 'decided' && (
                <>
                  <DecidedFilters slug={slug} f={filters} set={setFilters} />
                  <RequestList slug={slug} tab="decided" review filters={filters} />
                </>
              )}
              {cur === 'published' && manager && <PublishedItems slug={slug} />}
            </>
          ) : (
            <>
              <h2 className="text-sm font-semibold">{t('Waiting for a decision')}</h2>
              <RequestList slug={slug} tab="todo" mine review={false} />
              <h2 className="mt-2 text-sm font-semibold">{t('Answered')}</h2>
              <RequestList slug={slug} tab="decided" mine review={false} />
            </>
          )}
        </div>
      </FillBody>
    </FillPage>
  )
}
