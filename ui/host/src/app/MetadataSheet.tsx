// The metadata sheet of an item: base fields plus the fields its app declares. Editable by who can edit the
// item; read-only (the public version) for visitors.
import { useQueryClient } from '@tanstack/react-query'
import { useEffect, useState } from 'react'
import { toast } from 'sonner'
import { api, errText } from '../api.ts'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Textarea } from '@/components/ui/textarea'
import { useApi } from './core.ts'
import { t } from './i18n.ts'
import { Loading } from './kit.tsx'
import BboxMap from './BboxMap.tsx'
import type { Box } from './BboxMap.tsx'
import { bboxParts, bodyFromForm, displayValue, formFromData, type MetaField, type MetaForm, type MetaSheet as Sheet } from './metadataform.ts'

const enc = encodeURIComponent
const BBOX_LABELS = ['West', 'South', 'East', 'North']

function Control({ f, form, set }: { f: MetaField; form: MetaForm; set: (v: string) => void }) {
  const id = `meta-${f.key}`
  const v = form[f.key] ?? ''
  switch (f.kind) {
    case 'bool':
      return <Checkbox id={id} checked={v === '1'} onCheckedChange={(c) => set(c === true ? '1' : '')} />
    case 'choice':
      return (
        <Select value={v || '__none'} onValueChange={(x) => set(x === '__none' ? '' : x)}>
          <SelectTrigger id={id} className="w-full">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="__none">—</SelectItem>
            {(f.options ?? []).map((o) => (
              <SelectItem key={o} value={o}>
                {f.option_labels?.[o] ?? o}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      )
    case 'bbox': {
      const p = bboxParts(v)
      const nums = p.map((x) => (x.trim() === '' ? NaN : Number(x)))
      const box: Box | null = nums.every(Number.isFinite) ? (nums as Box) : null
      return (
        <div className="grid gap-2">
          <BboxMap box={box} onChange={(b) => set(b ? b.join(',') : ',,,')} />
          <div className="grid grid-cols-4 gap-2">
          {BBOX_LABELS.map((l, i) => (
            <Input
              key={l}
              type="number"
              step="any"
              aria-label={t(l)}
              placeholder={t(l)}
              value={p[i]}
              onChange={(e) => set(p.map((x, j) => (j === i ? e.target.value : x)).join(','))}
            />
          ))}
          </div>
        </div>
      )
    }
    case 'number':
      return <Input id={id} type="number" step="any" value={v} onChange={(e) => set(e.target.value)} />
    case 'date':
      return <Input id={id} type="date" value={v} onChange={(e) => set(e.target.value)} />
    case 'tags':
      return <Input id={id} value={v} placeholder={t('Words separated by commas')} onChange={(e) => set(e.target.value)} />
    default:
      return f.multiline ? <Textarea id={id} rows={4} value={v} onChange={(e) => set(e.target.value)} /> : <Input id={id} value={v} placeholder={f.key === 'language' ? 'it, en, pt-BR' : undefined} onChange={(e) => set(e.target.value)} />
  }
}

function Body({ slug, id, sheet, onClose }: { slug: string; id: string; sheet: Sheet; onClose: () => void }) {
  const qc = useQueryClient()
  const fields = sheet.profile.fields
  const [form, setForm] = useState<MetaForm>(() => formFromData(fields, sheet.data))
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const edit = sheet.can_edit
  const base = fields.filter((f) => f.from !== 'plugin')
  const plugin = fields.filter((f) => f.from === 'plugin')

  async function save() {
    setBusy(true)
    setError('')
    try {
      await api('PUT', `/api/t/${enc(slug)}/resources/${enc(id)}/metadata`, bodyFromForm(fields, form))
      toast.success(t('Metadata saved'))
      await qc.invalidateQueries({ queryKey: ['metadata', slug, id] })
      onClose()
    } catch (e) {
      setError(errText(e))
    } finally {
      setBusy(false)
    }
  }

  const row = (f: MetaField) => {
    if (!edit) {
      const text = displayValue(f, sheet.data[f.key])
      if (!text) return null
      return (
        <div key={f.key} className="grid grid-cols-[9rem_minmax(0,1fr)] gap-3 text-sm" data-testid={`metadata-field-${f.key}`}>
          <span className="text-muted-foreground">{t(f.label)}</span>
          <span className="break-words whitespace-pre-wrap">{f.kind === 'bool' ? t('Yes') : text}</span>
        </div>
      )
    }
    return (
      <div key={f.key} className="grid gap-1.5" data-testid={`metadata-field-${f.key}`}>
        <Label htmlFor={`meta-${f.key}`}>
          {t(f.label)}
          {f.required ? ' *' : ''}
        </Label>
        <Control f={f} form={form} set={(v) => setForm((s) => ({ ...s, [f.key]: v }))} />
      </div>
    )
  }
  const baseRows = base.map(row).filter(Boolean)
  const pluginRows = plugin.map(row).filter(Boolean)

  return (
    <>
      <div className="grid max-h-[60vh] gap-3 overflow-y-auto pr-1">
        {sheet.published && <p className="text-xs text-muted-foreground">{t('Public version {n}', { n: sheet.published.version })}</p>}
        {baseRows}
        {pluginRows.length > 0 && (
          <>
            <h3 className="mt-2 text-sm font-semibold">{t('Fields of the app')}</h3>
            {pluginRows}
          </>
        )}
        {!edit && baseRows.length + pluginRows.length === 0 && <p className="text-sm text-muted-foreground">{t('Nothing to show yet.')}</p>}
        {error && (
          <p className="text-sm text-destructive" role="alert" data-testid="metadata-error">
            {error}
          </p>
        )}
      </div>
      <DialogFooter>
        <Button variant="outline" onClick={onClose}>
          {t('Close')}
        </Button>
        {edit && (
          <Button onClick={() => void save()} disabled={busy} data-testid="metadata-save">
            {t('Save')}
          </Button>
        )}
      </DialogFooter>
    </>
  )
}

export default function MetadataSheet({ slug, id, title, open, onOpenChange }: { slug: string; id: string; title: string; open: boolean; onOpenChange: (v: boolean) => void }) {
  const q = useApi<Sheet>(['metadata', slug, id], open ? `/api/t/${enc(slug)}/resources/${enc(id)}/metadata` : null)
  // a fresh form each time the dialog opens
  const [round, setRound] = useState(0)
  useEffect(() => {
    if (open) setRound((n) => n + 1)
  }, [open])
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-xl" data-testid="metadata-dialog">
        <DialogHeader>
          <DialogTitle>{title || t('(untitled)')}</DialogTitle>
          <DialogDescription>{q.data?.can_edit ? t('Metadata') : t('Details')}</DialogDescription>
        </DialogHeader>
        {q.isLoading || !q.data ? (
          q.error ? <p className="text-sm text-destructive" data-testid="metadata-error">{errText(q.error)}</p> : <Loading />
        ) : (
          <Body key={`${round}-${q.dataUpdatedAt}`} slug={slug} id={id} sheet={q.data} onClose={() => onOpenChange(false)} />
        )}
      </DialogContent>
    </Dialog>
  )
}
