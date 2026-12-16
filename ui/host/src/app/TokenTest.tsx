import { useEffect, useRef, useState } from 'react'
import { Copy, FlaskConical, Loader2 } from 'lucide-react'
import { toast } from 'sonner'
import { api, errText } from '../api.ts'
import { Button } from '@/components/ui/button'
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog'
import { t } from './i18n.ts'
import { copyText } from '../clipboard.ts'

/** What the server keeps of a test: the claims of the ID token and what Mosaikit would do with them. */
interface TestReport {
  claims: Record<string, unknown>
  username: string
  roles_source: 'mosaikit' | 'idp'
  roles_claim: string
  roles_found: string[]
  role: 'tenant_manager' | 'user' | null
  groups_claim: string
  groups_found: string[]
  sync_groups: boolean
  groups_synced: string[]
}
interface TestAnswer {
  pending: boolean
  result?: { report: TestReport | null; error: string | null }
}

const WAIT_MS = 10 * 60 * 1000

const list = (v: string[]) => (v.length ? v.join(', ') : t('None'))

/** "Test the sign-in": the sign-in of the tenant in a window of its own, then the claims of the ID token and the
 *  role and groups they would give. Nobody is signed in and nothing is saved. */
export function TokenTest({ id, returnAddress, disabled }: { id: string; returnAddress: string; disabled: boolean }) {
  const [waiting, setWaiting] = useState(false)
  const [open, setOpen] = useState(false)
  const [result, setResult] = useState<NonNullable<TestAnswer['result']> | null>(null)
  const timer = useRef<number | null>(null)
  const win = useRef<Window | null>(null)
  useEffect(() => () => stop(), [])

  function stop() {
    if (timer.current !== null) window.clearInterval(timer.current)
    timer.current = null
  }

  async function poll(started: number) {
    try {
      const a = await api<TestAnswer>('GET', `/api/admin/tenants/${id}/sign-in/test-result`)
      if (!a.pending && a.result) {
        stop()
        setWaiting(false)
        setResult(a.result)
        setOpen(true)
        win.current?.close()
        return
      }
    } catch (e) {
      stop()
      setWaiting(false)
      toast.error(errText(e))
      return
    }
    // the window was closed without an answer, or the time is over
    if (win.current?.closed || Date.now() - started > WAIT_MS) {
      stop()
      setWaiting(false)
      toast.info(t('The test did not finish.'))
    }
  }

  function start() {
    const url = returnAddress.replace(/\/callback$/, '/test')
    const w = window.open(url, 'mosaikit-oidc-test', 'popup,width=640,height=760')
    if (!w) {
      toast.error(t('The window was blocked: allow pop-ups for this site.'))
      return
    }
    win.current = w
    setWaiting(true)
    const started = Date.now()
    stop()
    timer.current = window.setInterval(() => void poll(started), 2000)
  }

  const r = result?.report
  const json = r ? JSON.stringify(r.claims, null, 2) : ''
  return (
    <>
      <div className="grid gap-1">
        <Button variant="outline" className="justify-self-start" disabled={disabled || waiting} onClick={start}>
          {waiting ? <Loader2 className="animate-spin" /> : <FlaskConical />}
          {t('Test the sign-in')}
        </Button>
        <p className="text-xs text-muted-foreground">
          {waiting
            ? t('Waiting for the sign-in in the other window…')
            : disabled
              ? t('Save the configuration first: the test uses the saved one.')
              : t('Sign in with the provider in a new window to see the ID token it sends. Nobody is signed in and nothing is saved.')}
        </p>
      </div>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent className="sm:max-w-2xl">
          <DialogHeader>
            <DialogTitle>{t('ID token of the test')}</DialogTitle>
            <DialogDescription>{t('The claims as the provider sent them, and what Mosaikit would do with them.')}</DialogDescription>
          </DialogHeader>
          {result?.error && (
            <p role="alert" className="break-words text-sm text-destructive">
              {result.error}
            </p>
          )}
          {r && (
            <div className="grid gap-4 text-sm">
              <dl className="grid grid-cols-[max-content_1fr] gap-x-6 gap-y-2">
                <dt className="text-muted-foreground">{t('Username it would get')}</dt>
                <dd className="font-mono">{r.username}</dd>
                <dt className="text-muted-foreground">{t('Role it would get')}</dt>
                <dd>
                  {r.roles_source === 'mosaikit'
                    ? t('Roles are managed in Mosaikit')
                    : r.role === 'tenant_manager'
                      ? t('Tenant Manager')
                      : r.role === 'user'
                        ? t('User')
                        : t('Refused: no allowed value')}
                </dd>
                {r.roles_source === 'idp' && (
                  <>
                    <dt className="text-muted-foreground">{t('Values found in the claim {claim}', { claim: r.roles_claim })}</dt>
                    <dd className="font-mono break-all">{list(r.roles_found)}</dd>
                  </>
                )}
                <dt className="text-muted-foreground">{t('Groups of the token (claim {claim})', { claim: r.groups_claim })}</dt>
                <dd className="font-mono break-all">{list(r.groups_found)}</dd>
                {r.sync_groups && (
                  <>
                    <dt className="text-muted-foreground">{t('Groups it would mirror in the tenant')}</dt>
                    <dd className="font-mono break-all">{list(r.groups_synced)}</dd>
                  </>
                )}
              </dl>
              <div className="grid gap-1">
                <div className="flex items-center justify-between">
                  <b>{t('Claims of the token')}</b>
                  <Button variant="ghost" size="sm" onClick={() => void copyText(json).then(() => toast.success(t('Copied')))}>
                    <Copy /> {t('Copy the claims')}
                  </Button>
                </div>
                <pre className="max-h-80 overflow-auto rounded-md bg-muted p-3 font-mono text-xs" aria-label={t('Claims of the token')}>
                  {json}
                </pre>
              </div>
            </div>
          )}
        </DialogContent>
      </Dialog>
    </>
  )
}
