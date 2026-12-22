// The service keys of a tenant (Tenant settings › Sharing): a machine that reads the public feed and receives the events
// of what is public. The secret shows once, when the key is made.
import { Copy, KeyRound, Plus, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { toast } from 'sonner'
import { api, fmtDate } from '../api.ts'
import { copyText } from '../clipboard.ts'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { useAction, useApi, useConfirm } from './core.ts'
import { t } from './i18n.ts'
import { ErrorBox, Loading } from './kit.tsx'

interface FeedKey {
  id: string
  name: string
  prefix: string
  webhook_url: string | null
  created_at: string
  last_used_at: string | null
  revoked: boolean
}

const enc = encodeURIComponent

export default function ServiceKeys({ slug }: { slug: string }) {
  const base = `/api/t/${enc(slug)}/manage/service-keys`
  const q = useApi<FeedKey[]>(['service-keys', slug], base)
  const confirm = useConfirm()
  const [adding, setAdding] = useState(false)
  const [name, setName] = useState('')
  const [hook, setHook] = useState('')
  const [secret, setSecret] = useState<string | null>(null)
  const make = useAction(() => api<{ secret: string }>('POST', base, { name, webhook_url: hook.trim() || null }), { invalidate: [['service-keys', slug]] })
  const del = useAction((id: string) => api('DELETE', `${base}/${id}`), { ok: t('Key revoked'), invalidate: [['service-keys', slug]] })
  const keys = (q.data ?? []).filter((k) => !k.revoked)
  return (
    <Card className="mt-6" data-testid="service-keys">
      <CardHeader>
        <CardTitle>{t('Service keys')}</CardTitle>
        <CardDescription>{t('A key lets a machine read the public feed of this organization and receive an event when something is published or withdrawn.')}</CardDescription>
      </CardHeader>
      <CardContent className="grid gap-3">
        {q.isLoading ? (
          <Loading />
        ) : q.error ? (
          <ErrorBox error={q.error} />
        ) : keys.length === 0 ? (
          <p className="text-sm text-muted-foreground">{t('No service keys yet.')}</p>
        ) : (
          <ul className="divide-y rounded-lg border">
            {keys.map((k) => (
              <li key={k.id} className="flex items-center gap-3 px-3 py-2 text-sm" data-testid="service-key-row">
                <KeyRound className="size-4 shrink-0 text-muted-foreground" />
                <span className="min-w-0 flex-1">
                  <b className="block truncate">{k.name}</b>
                  <span className="block truncate text-xs text-muted-foreground">
                    {k.prefix}… · {k.webhook_url ?? t('No webhook')} · {k.last_used_at ? t('Last used {when}', { when: fmtDate(k.last_used_at) }) : t('Never used')}
                  </span>
                </span>
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label={t('Revoke the key {name}', { name: k.name })}
                  data-testid="service-key-revoke"
                  onClick={async () => (await confirm(t('Revoke the key {name}? The machine that uses it loses access at once.', { name: k.name }), true)) && del.mutate(k.id)}
                >
                  <Trash2 />
                </Button>
              </li>
            ))}
          </ul>
        )}
        <div>
          <Button size="sm" variant="outline" data-testid="service-key-add" onClick={() => setAdding(true)}>
            <Plus /> {t('Make a service key')}
          </Button>
        </div>
      </CardContent>
      <Dialog
        open={adding}
        onOpenChange={(o) => {
          if (!o) {
            setAdding(false)
            setSecret(null)
            setName('')
            setHook('')
          }
        }}
      >
        <DialogContent data-testid="service-key-dialog">
          <DialogHeader>
            <DialogTitle>{secret ? t('Your service key') : t('Make a service key')}</DialogTitle>
            <DialogDescription>{secret ? t('Copy it now: it is not shown again.') : t('The webhook receives the events, signed, at the address you give.')}</DialogDescription>
          </DialogHeader>
          {secret ? (
            <div className="flex items-center gap-2">
              <code className="min-w-0 flex-1 rounded-md border bg-muted px-2 py-1.5 text-xs break-all" data-testid="service-key-secret">
                {secret}
              </code>
              <Button
                variant="outline"
                size="icon"
                aria-label={t('Copy')}
                onClick={() => {
                  void copyText(secret).then(() => toast.success(t('Copied')))
                }}
              >
                <Copy />
              </Button>
            </div>
          ) : (
            <div className="grid gap-3">
              <div className="grid gap-1.5">
                <Label htmlFor="sk-name">{t('Name')}</Label>
                <Input id="sk-name" value={name} maxLength={80} placeholder={t('For example: catalog service')} onChange={(e) => setName(e.target.value)} />
              </div>
              <div className="grid gap-1.5">
                <Label htmlFor="sk-hook">{t('Webhook address (optional)')}</Label>
                <Input id="sk-hook" value={hook} placeholder="https://…" onChange={(e) => setHook(e.target.value)} />
              </div>
            </div>
          )}
          <DialogFooter>
            {secret ? (
              <Button onClick={() => setAdding(false)}>{t('Close')}</Button>
            ) : (
              <Button
                disabled={!name.trim() || make.isPending}
                data-testid="service-key-create"
                onClick={() => make.mutate(undefined, { onSuccess: (r) => setSecret((r as { secret: string }).secret) })}
              >
                {t('Make')}
              </Button>
            )}
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </Card>
  )
}
