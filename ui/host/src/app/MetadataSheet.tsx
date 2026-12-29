// The metadata sheet of an item: base fields plus the fields its app declares. Editable by who can edit the
// item; read-only (the public version) for visitors.
import { useQueryClient } from '@tanstack/react-query'
import { useEffect, useRef, useState, type ReactNode } from 'react'
import { CalendarClock, CalendarPlus, Check, Hash, Languages, Link2, ListChecks, Mail, Map as MapIcon, Puzzle, Scale, Tag, ToggleLeft, Type, User, X, type LucideIcon } from 'lucide-react'
import { toast } from 'sonner'
import { api, errText } from '../api.ts'
import { Button } from '@/components/ui/button'
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Switch } from '@/components/ui/switch'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Textarea } from '@/components/ui/textarea'
import { useApi } from './core.ts'
import { t } from './i18n.ts'
import { Loading } from './kit.tsx'
import BboxMap from './BboxMap.tsx'
import type { Box } from './BboxMap.tsx'
import { bboxParts, bodyFromForm, withDefaults, displayValue, formFromData, type MetaField, type MetaForm, type MetaSheet as Sheet } from './metadataform.ts'

const enc = encodeURIComponent

/** What the form knows about the fields of the base profile: an icon, a hint, the values that are usually chosen. */
interface Info {
  icon: LucideIcon
  hint: string
  placeholder?: string
  presets?: string[]
  today?: boolean
}
const INFO: Record<string, Info> = {
  keywords: { icon: Tag, hint: 'Words that help to find the item in the search and in the filters. Press Enter after each word.', placeholder: 'Type a word and press Enter' },
  language: { icon: Languages, hint: 'The language of the contents. Pick one or more, or type a code such as pt-BR.', placeholder: 'it, en, pt-BR', presets: ['it', 'en', 'fr', 'de', 'es'] },
  licence: { icon: Scale, hint: 'What others may do with it. Pick a common licence or write your own.', placeholder: 'Licence', presets: ['CC BY 4.0', 'CC BY-SA 4.0', 'CC0 1.0', 'ODbL 1.0', 'All rights reserved'] },
  contact_name: { icon: User, hint: 'Who answers the questions about it.', placeholder: 'Name and surname, or the office' },
  contact_email: { icon: Mail, hint: 'An address where people can write.', placeholder: 'name@example.org' },
  contact_url: { icon: Link2, hint: 'A web page with more information.', placeholder: 'https://' },
  created: { icon: CalendarPlus, hint: 'When the contents were made.', today: true },
  updated: { icon: CalendarClock, hint: 'When the contents last changed.', today: true },
  bbox: { icon: MapIcon, hint: 'The area it covers: drag on the map, or draw the box.' },
}
const KIND_ICON: Record<string, LucideIcon> = { number: Hash, bool: ToggleLeft, date: CalendarClock, choice: ListChecks, tags: Tag, bbox: MapIcon, text: Type }
const infoOf = (f: MetaField): Info => INFO[f.key] ?? { icon: KIND_ICON[f.kind] ?? Type, hint: '' }

/** The sections of the base profile, with what they hold. */
const SECTIONS: { id: string; title: string; icon: LucideIcon; keys: string[] }[] = [
  { id: 'find', title: 'To be found', icon: Tag, keys: ['keywords', 'language'] },
  { id: 'licence', title: 'Licence', icon: Scale, keys: ['licence'] },
  { id: 'contact', title: 'Contact', icon: User, keys: ['contact_name', 'contact_email', 'contact_url'] },
  { id: 'time', title: 'Dates', icon: CalendarClock, keys: ['created', 'updated'] },
  { id: 'area', title: 'Area', icon: MapIcon, keys: ['bbox'] },
]

const words = (v: string) => v.split(/[,\s]+/).map((w) => w.trim()).filter(Boolean)
const today = () => new Date().toISOString().slice(0, 10)

/** Chips the person can click: the ones in use are marked. */
function Presets({ values, on, selected }: { values: string[]; on: (v: string) => void; selected: (v: string) => boolean }) {
  return (
    <div className="flex flex-wrap gap-1.5" data-testid="metadata-presets">
      {values.map((p) => {
        const sel = selected(p)
        return (
          <button
            key={p}
            type="button"
            aria-pressed={sel}
            onClick={() => on(p)}
            className={`inline-flex items-center gap-1 rounded-full border px-2.5 py-0.5 text-xs font-medium transition ${sel ? 'border-primary bg-primary text-primary-foreground' : 'bg-card text-muted-foreground hover:border-primary/60 hover:text-foreground'}`}
          >
            {sel && <Check className="size-3" aria-hidden="true" />}
            {p}
          </button>
        )
      })}
    </div>
  )
}

/** Words as chips: Enter or a comma closes one, Backspace takes back the last. */
function TagsInput({ id, v, set, placeholder }: { id: string; v: string; set: (v: string) => void; placeholder?: string }) {
  const [draft, setDraft] = useState('')
  const ref = useRef<HTMLInputElement>(null)
  const list = v.split(',').map((w) => w.trim()).filter(Boolean)
  const put = (all: string[]) => set(all.join(', '))
  const commit = () => {
    const add = draft.split(',').map((w) => w.trim()).filter((w) => w && !list.includes(w))
    if (add.length) put([...list, ...add])
    setDraft('')
  }
  return (
    <div className="flex min-h-9 flex-wrap items-center gap-1.5 rounded-md border bg-transparent px-2 py-1.5 focus-within:border-ring focus-within:ring-[3px] focus-within:ring-ring/50" onClick={() => ref.current?.focus()}>
      {list.map((w) => (
        <span key={w} className="inline-flex items-center gap-1 rounded-full bg-primary/10 py-0.5 pr-1 pl-2.5 text-xs font-medium text-primary-strong">
          {w}
          <button type="button" aria-label={t('Remove') + ': ' + w} onClick={() => put(list.filter((x) => x !== w))} className="rounded-full p-0.5 hover:bg-primary/20">
            <X className="size-3" aria-hidden="true" />
          </button>
        </span>
      ))}
      <input
        ref={ref}
        id={id}
        value={draft}
        placeholder={list.length ? '' : placeholder}
        onChange={(e) => (e.target.value.endsWith(',') ? (setDraft(e.target.value.slice(0, -1)), setTimeout(commit, 0)) : setDraft(e.target.value))}
        onKeyDown={(e) => {
          if (e.key === 'Enter') {
            e.preventDefault()
            commit()
          } else if (e.key === 'Backspace' && !draft && list.length) put(list.slice(0, -1))
        }}
        onBlur={commit}
        className="min-w-24 flex-1 bg-transparent text-sm outline-none placeholder:text-muted-foreground"
      />
    </div>
  )
}

function Control({ f, form, set }: { f: MetaField; form: MetaForm; set: (v: string) => void }) {
  const id = `meta-${f.key}`
  const v = form[f.key] ?? ''
  const info = infoOf(f)
  switch (f.kind) {
    case 'bool':
      return (
        <label className="flex items-center gap-2 text-sm">
          <Switch id={id} checked={v === '1'} onCheckedChange={(c) => set(c ? '1' : '')} />
          {v === '1' ? t('Yes') : t('No')}
        </label>
      )
    case 'choice': {
      const opts = f.options ?? []
      // a few values: all in view, one click; many: the list
      if (opts.length > 0 && opts.length <= 5)
        return <Presets values={opts.map((o) => f.option_labels?.[o] ?? o)} selected={(l) => (f.option_labels?.[v] ?? v) === l} on={(l) => set(opts.find((o) => (f.option_labels?.[o] ?? o) === l) === v ? '' : (opts.find((o) => (f.option_labels?.[o] ?? o) === l) ?? ''))} />
      return (
        <Select value={v || '__none'} onValueChange={(x) => set(x === '__none' ? '' : x)}>
          <SelectTrigger id={id} className="w-full">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="__none">—</SelectItem>
            {opts.map((o) => (
              <SelectItem key={o} value={o}>
                {f.option_labels?.[o] ?? o}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      )
    }
    case 'bbox': {
      const p = bboxParts(v)
      const nums = p.map((x) => (x.trim() === '' ? NaN : Number(x)))
      const box: Box | null = nums.every(Number.isFinite) ? (nums as Box) : null
      return <BboxMap box={box} onChange={(b) => set(b ? b.join(',') : ',,,')} />
    }
    case 'number':
      return <Input id={id} type="number" step="any" value={v} onChange={(e) => set(e.target.value)} />
    case 'date':
      return (
        <div className="flex gap-2">
          <Input id={id} type="date" value={v} onChange={(e) => set(e.target.value)} />
          {info.today && (
            <Button type="button" variant="outline" onClick={() => set(today())}>
              {t('Today')}
            </Button>
          )}
        </div>
      )
    case 'tags':
      return <TagsInput id={id} v={v} set={set} placeholder={t(info.placeholder ?? 'Words separated by commas')} />
    default:
      if (f.multiline) return <Textarea id={id} rows={4} value={v} placeholder={info.placeholder ? t(info.placeholder) : undefined} onChange={(e) => set(e.target.value)} />
      return (
        <div className="grid gap-2">
          <Input id={id} value={v} placeholder={info.placeholder ? t(info.placeholder) : undefined} onChange={(e) => set(e.target.value)} />
          {info.presets &&
            (f.key === 'language' ? (
              <Presets values={info.presets} selected={(p) => words(v).includes(p)} on={(p) => set(words(v).includes(p) ? words(v).filter((x) => x !== p).join(', ') : [...words(v), p].join(', '))} />
            ) : (
              <Presets values={info.presets} selected={(p) => v === p} on={(p) => set(v === p ? '' : p)} />
            ))}
        </div>
      )
  }
}

function Section({ icon: Icon, title, children }: { icon: LucideIcon; title: string; children: ReactNode }) {
  return (
    <section className="grid gap-3 rounded-lg border bg-muted/30 p-3.5">
      <h3 className="flex items-center gap-2 text-sm font-semibold">
        <span className="flex size-6 items-center justify-center rounded-md bg-primary/10 text-primary-strong">
          <Icon className="size-3.5" aria-hidden="true" />
        </span>
        {t(title)}
      </h3>
      {children}
    </section>
  )
}

function Body({ slug, id, sheet, defaults, onClose }: { slug: string; id: string; sheet: Sheet; defaults: Record<string, unknown>; onClose: () => void }) {
  const qc = useQueryClient()
  const fields = sheet.profile.fields
  // a sheet never filled starts with what is usually right: the day it is made, the language of the page
  const [form, setForm] = useState<MetaForm>(() => {
    const f = formFromData(fields, sheet.can_edit ? withDefaults(sheet.data, defaults) : sheet.data)
    return f
  })
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const edit = sheet.can_edit
  const byKey = new Map(fields.map((f) => [f.key, f]))
  const known = new Set(SECTIONS.flatMap((x) => x.keys))
  const plugin = fields.filter((f) => f.from === 'plugin' || !known.has(f.key))
  const shown = (f: MetaField) => (form[f.key] ?? '').replace(/[,\s]/g, '') !== ''
  const filled = fields.filter(shown).length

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
    const info = infoOf(f)
    const Icon = info.icon
    if (!edit) {
      const text = displayValue(f, sheet.data[f.key])
      if (!text) return null
      return (
        <div key={f.key} className="grid grid-cols-[9rem_minmax(0,1fr)] gap-3 text-sm" data-testid={`metadata-field-${f.key}`}>
          <span className="flex items-center gap-1.5 text-muted-foreground">
            <Icon className="size-3.5 shrink-0" aria-hidden="true" />
            {t(f.label)}
          </span>
          <span className="break-words whitespace-pre-wrap">{f.kind === 'bool' ? t('Yes') : text}</span>
        </div>
      )
    }
    return (
      <div key={f.key} className="grid gap-1.5" data-testid={`metadata-field-${f.key}`}>
        <Label htmlFor={`meta-${f.key}`} className="gap-1.5">
          <Icon className="size-3.5 text-muted-foreground" aria-hidden="true" />
          {t(f.label)}
          {f.required && <span className="text-destructive" aria-label={t('required')}>*</span>}
          {shown(f) && <Check className="ml-auto size-3.5 text-emerald-600" aria-hidden="true" />}
        </Label>
        {info.hint && <p className="text-xs text-muted-foreground">{t(info.hint)}</p>}
        <Control f={f} form={form} set={(v) => setForm((s) => ({ ...s, [f.key]: v }))} />
      </div>
    )
  }
  const sections = SECTIONS.map((sc) => ({ sc, rows: sc.keys.map((k) => byKey.get(k)).filter((f): f is MetaField => !!f).map(row).filter(Boolean) })).filter((x) => x.rows.length > 0)
  const pluginRows = plugin.map(row).filter(Boolean)

  return (
    <>
      <div className="grid max-h-[62vh] gap-3 overflow-y-auto pr-1">
        {edit && (
          <div className="grid gap-1" aria-label={t('Completed')}>
            <div className="flex items-center justify-between text-xs text-muted-foreground">
              <span>{t('{n} of {m} filled', { n: filled, m: fields.length })}</span>
              {sheet.published && <span>{t('Public version {n}', { n: sheet.published.version })}</span>}
            </div>
            <div className="h-1.5 overflow-hidden rounded-full bg-muted">
              <div className="h-full rounded-full bg-primary transition-all" style={{ width: `${Math.round((filled / Math.max(1, fields.length)) * 100)}%` }} />
            </div>
          </div>
        )}
        {!edit && sheet.published && <p className="text-xs text-muted-foreground">{t('Public version {n}', { n: sheet.published.version })}</p>}
        {sections.map(({ sc, rows }) => (
          <Section key={sc.id} icon={sc.icon} title={sc.title}>
            {rows}
          </Section>
        ))}
        {pluginRows.length > 0 && (
          <Section icon={Puzzle} title="Fields of the app">
            {pluginRows}
          </Section>
        )}
        {!edit && sections.length + pluginRows.length === 0 && <p className="text-sm text-muted-foreground">{t('Nothing to show yet.')}</p>}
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

export default function MetadataSheet({ slug, id, title, defaults = {}, open, onOpenChange }: { slug: string; id: string; title: string; defaults?: Record<string, unknown>; open: boolean; onOpenChange: (v: boolean) => void }) {
  const q = useApi<Sheet>(['metadata', slug, id], open ? `/api/t/${enc(slug)}/resources/${enc(id)}/metadata` : null)
  // a fresh form each time the dialog opens
  const [round, setRound] = useState(0)
  useEffect(() => {
    if (open) setRound((n) => n + 1)
  }, [open])
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-2xl" data-testid="metadata-dialog">
        <DialogHeader>
          <DialogTitle>{title || t('(untitled)')}</DialogTitle>
          <DialogDescription>{q.data?.can_edit ? t('Metadata') : t('Details')}</DialogDescription>
        </DialogHeader>
        {q.isLoading || !q.data ? (
          q.error ? <p className="text-sm text-destructive" data-testid="metadata-error">{errText(q.error)}</p> : <Loading />
        ) : (
          <Body key={`${round}-${q.dataUpdatedAt}`} slug={slug} id={id} sheet={q.data} defaults={defaults} onClose={() => onOpenChange(false)} />
        )}
      </DialogContent>
    </Dialog>
  )
}
