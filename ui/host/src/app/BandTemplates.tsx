// The image under the top bar, made easy: pick a ready-made pattern (drawn here, uploaded as the image of the bar) or take the image
// off. Uploading a file of one's own stays below, in the same card.
import { useQueryClient } from '@tanstack/react-query'
import { Ban } from 'lucide-react'
import { useMemo, useState } from 'react'
import { toast } from 'sonner'
import { api, errText } from '../api.ts'
import { cn } from '@/lib/utils'
import type { Setting } from '../types.ts'
import { BAND_H, BAND_PATTERNS, BAND_W, patternBlob, renderPattern } from './bandpatterns.ts'
import { t } from './i18n.ts'
import { queryKey, type Level } from './settingsdraft.ts'

const enc = encodeURIComponent

export function BandTemplates({ level, setting }: { level: Level; setting?: Setting }) {
  const qc = useQueryClient()
  const [busy, setBusy] = useState<string | null>(null)
  const thumbs = useMemo(() => BAND_PATTERNS.map((p) => ({ p, url: renderPattern(p, BAND_W, BAND_H).toDataURL('image/png') })), [])
  if (!setting || (level.kind === 'tenant' && setting.locked)) return null
  const base = level.kind === 'platform' ? '/api/admin/identity' : `/api/t/${enc(level.slug)}/manage/identity`
  const has = !!setting.value
  const run = async (id: string, f: () => Promise<unknown>, ok: string) => {
    setBusy(id)
    try {
      await f()
      toast.success(ok)
      void qc.invalidateQueries({ queryKey: queryKey(level) })
      if (level.kind === 'tenant') void qc.invalidateQueries({ queryKey: ['ctx', level.slug] })
    } catch (e) {
      toast.error(errText(e))
    } finally {
      setBusy(null)
    }
  }
  return (
    <div className="grid gap-2" data-testid="band-patterns">
      <b className="text-sm">{t('Ready-made patterns')}</b>
      <span className="text-xs text-muted-foreground">{t('One click draws the pattern over the colour of the bar; the colour comes from the theme.')}</span>
      <div className="grid grid-cols-[repeat(auto-fill,minmax(11rem,1fr))] gap-3">
        <button type="button" disabled={busy !== null || !has} data-testid="band-pattern-none" onClick={() => void run('none', () => api('DELETE', `${base}/band`), t('Image removed'))} className="grid gap-1.5 rounded-lg border p-2 text-left hover:bg-muted/50 disabled:opacity-50">
          <span className="flex h-10 items-center justify-center gap-1.5 rounded-md bg-band text-xs text-band-muted">
            <Ban className="size-3.5" />
            {t('None')}
          </span>
          <b className="text-xs">{t('Plain colour')}</b>
        </button>
        {thumbs.map(({ p, url }) => (
          <button key={p.id} type="button" disabled={busy !== null} data-testid={`band-pattern-${p.id}`} onClick={() => void run(p.id, async () => api('PUT', `${base}/band`, undefined, { raw: await patternBlob(p) }), t('Image saved'))} className={cn('grid gap-1.5 rounded-lg border p-2 text-left hover:bg-muted/50 disabled:opacity-50', busy === p.id && 'animate-pulse')}>
            <span className="block h-10 rounded-md bg-band bg-cover bg-center" style={{ backgroundImage: `url(${url})` }} />
            <b className="text-xs">{p.name()}</b>
          </button>
        ))}
      </div>
    </div>
  )
}
