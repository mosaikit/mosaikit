// Self registration of a tenant (Tenant settings › Sharing): the policy (off, by request, open), the domains that may ask, and
// the requests that wait for a Tenant Manager.
import { Check, UserPlus, X } from 'lucide-react'
import { useState } from 'react'
import { api, fmtDate } from '../api.ts'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Label } from '@/components/ui/label'
import { Textarea } from '@/components/ui/textarea'
import { useAction, useApi } from './core.ts'
import { t } from './i18n.ts'
import type { TenantSettings } from '../types.ts'

interface Request {
  id: string
  username: string
  display_name: string
  email: string
  created_at: string
}

const enc = encodeURIComponent
const MODES = ['off', 'request', 'open'] as const

export default function Registration({ slug, s, setV, dirty }: { slug: string; s: TenantSettings; setV: (s: TenantSettings) => void; dirty: boolean }) {
  const mode = s.registration ?? 'off'
  const [raw, setRaw] = useState((s.registration_domains ?? []).join('\n'))
  const label = (m: (typeof MODES)[number]) => (m === 'off' ? t('Nobody: people are added by a Tenant Manager') : m === 'request' ? t('By request: a Tenant Manager approves each one') : t('Open: anybody who confirms their email address is in'))
  return (
    <Card className="mt-6" data-testid="registration">
      <CardHeader>
        <CardTitle className="flex items-center gap-2">
          <UserPlus className="size-4" />
          {t('Registration')}
        </CardTitle>
        <CardDescription>{t('Who may create an account from the sign-in page. It needs the platform to send email: the address is confirmed first.')}</CardDescription>
      </CardHeader>
      <CardContent className="grid gap-4">
        <fieldset className="grid gap-2 text-sm">
          {MODES.map((m) => (
            <label key={m} className="flex items-center gap-2">
              <input type="radio" name="registration-mode" checked={mode === m} data-testid={`registration-${m}`} onChange={() => setV({ ...s, registration: m })} />
              {label(m)}
            </label>
          ))}
        </fieldset>
        {mode !== 'off' && (
          <div className="grid gap-1.5">
            <Label htmlFor="reg-domains">{t('Only these email domains (one per line; empty: any)')}</Label>
            <Textarea id="reg-domains" rows={3} data-testid="registration-domains" placeholder="example.org" value={raw} onChange={(e) => {
                setRaw(e.target.value)
                setV({ ...s, registration_domains: e.target.value.split(/\s+/).filter(Boolean) })
              }} />
          </div>
        )}
        {!dirty && mode === 'request' && <Requests slug={slug} />}
      </CardContent>
    </Card>
  )
}

function Requests({ slug }: { slug: string }) {
  const base = `/api/t/${enc(slug)}/manage/registrations`
  const q = useApi<Request[]>(['registrations', slug], base)
  const decide = useAction((x: { id: string; approve: boolean }) => api('POST', `${base}/${x.id}`, { approve: x.approve }), { invalidate: [['registrations', slug]] })
  const list = q.data ?? []
  return (
    <div className="grid gap-2" data-testid="registration-requests">
      <h3 className="text-sm font-semibold">{t('Requests waiting for a decision')}</h3>
      {list.length === 0 ? (
        <p className="text-sm text-muted-foreground">{t('No request is waiting.')}</p>
      ) : (
        <ul className="grid gap-1.5">
          {list.map((r) => (
            <li key={r.id} className="flex items-center gap-3 rounded-md border p-2 text-sm" data-testid="registration-request">
              <span className="min-w-0 flex-1">
                <b className="block truncate">{r.display_name || r.username}</b>
                <span className="block truncate text-xs text-muted-foreground">
                  {r.username} · {r.email} · {fmtDate(r.created_at)}
                </span>
              </span>
              <Button size="sm" data-testid="registration-approve" disabled={decide.isPending} onClick={() => decide.mutate({ id: r.id, approve: true })}>
                <Check /> {t('Approve')}
              </Button>
              <Button size="sm" variant="outline" data-testid="registration-refuse" disabled={decide.isPending} onClick={() => decide.mutate({ id: r.id, approve: false })}>
                <X /> {t('Refuse')}
              </Button>
            </li>
          ))}
        </ul>
      )}
    </div>
  )
}
