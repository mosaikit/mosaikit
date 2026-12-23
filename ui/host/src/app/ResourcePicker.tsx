// Picker of the things the apps list for other apps (`msk.pickResource`, `[[resource_provider]]`): the person chooses a kind (when the
// page did not fix one), searches, and chooses a thing. What comes back is the thing with its reference.

import { useQuery } from '@tanstack/react-query'
import { Boxes } from 'lucide-react'
import { useEffect, useState } from 'react'
import { api, errText } from '../api.ts'
import { Button } from '@/components/ui/button'
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog'
import { Input } from '@/components/ui/input'
import { t } from './i18n.ts'
import { Loading } from './kit.tsx'
import type { PickedResource, PickResourceRequest } from '../ui-context.ts'

interface Provider {
  provider: string
  plugin: string
  kind: string
  label: string
}

const enc = encodeURIComponent

export default function ResourcePicker({ slug, request, onDone }: { slug: string; request: PickResourceRequest | null; onDone: (r: PickedResource | null) => void }) {
  const open = !!request
  const [q, setQ] = useState('')
  const [chosen, setChosen] = useState<Provider | null>(null)
  const providers = useQuery({ queryKey: ['providers', slug], queryFn: () => api<Provider[]>('GET', `/api/t/${enc(slug)}/providers`), enabled: open })
  useEffect(() => {
    setQ('')
    setChosen(null)
  }, [request])
  const all = providers.data ?? []
  const fixed = request?.provider && request?.kind ? all.find((p) => p.provider === request.provider && p.kind === request.kind) : undefined
  const scope = fixed ?? chosen ?? (all.length === 1 ? all[0] : null)
  const items = useQuery({
    queryKey: ['provided', slug, scope?.provider, scope?.kind, q],
    queryFn: () => api<{ items: PickedResource[] }>('GET', `/api/t/${enc(slug)}/providers/${enc(scope!.provider)}/${enc(scope!.kind)}/items?limit=50${q ? `&q=${enc(q)}` : ''}`),
    enabled: open && !!scope,
  })
  return (
    <Dialog open={open} onOpenChange={(o) => !o && onDone(null)}>
      <DialogContent className="sm:max-w-md" data-testid="resource-picker">
        <DialogHeader>
          <DialogTitle>{request?.title || (scope ? scope.label : t('Choose what to use'))}</DialogTitle>
          <DialogDescription>{t('The apps of the organization list these things for you.')}</DialogDescription>
        </DialogHeader>
        <div className="grid gap-3">
          {providers.isLoading ? (
            <Loading />
          ) : all.length === 0 ? (
            <p className="text-sm text-muted-foreground">{t('No app lists things to choose from.')}</p>
          ) : !scope ? (
            <ul className="grid gap-1" aria-label={t('Kinds')}>
              {all.map((p) => (
                <li key={`${p.provider}/${p.kind}`}>
                  <button type="button" className="flex w-full items-center gap-2 rounded-md border px-3 py-2 text-left text-sm hover:bg-accent" data-testid="resource-kind" onClick={() => setChosen(p)}>
                    <Boxes className="size-4 text-muted-foreground" />
                    <span className="grid">
                      <b>{p.label}</b>
                      <span className="text-xs text-muted-foreground">{p.plugin}</span>
                    </span>
                  </button>
                </li>
              ))}
            </ul>
          ) : (
            <>
              <Input type="search" autoFocus placeholder={t('Search…')} aria-label={t('Search')} value={q} onChange={(e) => setQ(e.target.value)} />
              {items.isLoading ? (
                <Loading />
              ) : items.error ? (
                <p role="alert" className="text-sm text-destructive">
                  {errText(items.error)}
                </p>
              ) : (items.data?.items ?? []).length === 0 ? (
                <p className="text-sm text-muted-foreground">{t('Nothing found.')}</p>
              ) : (
                <ul role="listbox" aria-label={t('Results')} className="max-h-64 overflow-auto rounded-md border p-1">
                  {items.data!.items.map((r) => (
                    <li key={r.id}>
                      <button type="button" role="option" aria-selected={false} className="flex w-full items-center gap-2 rounded-sm px-2 py-1.5 text-left text-sm hover:bg-accent" data-testid="resource-item" onClick={() => onDone(r)}>
                        <span className="grid">
                          <span>{r.title}</span>
                          {r.subtitle && <span className="text-xs text-muted-foreground">{r.subtitle}</span>}
                        </span>
                      </button>
                    </li>
                  ))}
                </ul>
              )}
            </>
          )}
          <div className="flex justify-end gap-2">
            {scope && !fixed && all.length > 1 && (
              <Button variant="ghost" onClick={() => setChosen(null)}>
                ← {t('Kinds')}
              </Button>
            )}
            <Button variant="outline" onClick={() => onDone(null)}>
              {t('Cancel')}
            </Button>
          </div>
        </div>
      </DialogContent>
    </Dialog>
  )
}
