// The fields of a block, in the panel of the page editor: the same for every block type, each with the reason when a value is wrong.
import { Plus, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Textarea } from '@/components/ui/textarea'
import { t } from './i18n.ts'
import type { Block, SidePanel } from './PageBlocks.tsx'
import type { PageIssue } from './pagecheck.ts'

const SELECT = 'h-9 rounded-md border bg-background px-2 text-sm'

function Field({ id, label: l, children }: { id: string; label: string; children: React.ReactNode }) {
  return (
    <div className="grid gap-1">
      <Label htmlFor={id}>{l}</Label>
      {children}
    </div>
  )
}

/** The reason a field is wrong, under the field. */
function Why({ id, issues, field }: { id: string; issues: PageIssue[]; field: string }) {
  const i = issues.find((x) => x.field === field)
  return i ? (
    <p id={`${id}-err`} className="text-xs text-destructive" data-testid={`error-${field}`}>
      {i.message}
    </p>
  ) : null
}

let seq = 0
export function Fields({ b, set, issues }: { b: Block; set: (b: Block) => void; issues: PageIssue[] }) {
  const [id] = useState(() => `bf-${++seq}`)
  const bad = (field: string) => (issues.some((x) => x.field === field) ? { 'aria-invalid': true as const, 'aria-describedby': `${id}-${field}-err` } : {})
  const why = (field: string) => <Why id={`${id}-${field}`} issues={issues} field={field} />
  const align = (a: 'left' | 'center' | undefined, up: (a: 'left' | 'center') => void) => (
    <Field id={`${id}-al`} label={t('Alignment')}>
      <select id={`${id}-al`} className={SELECT} value={a ?? 'left'} onChange={(e) => up(e.target.value as 'left' | 'center')}>
        <option value="left">{t('Left')}</option>
        <option value="center">{t('Centre')}</option>
      </select>
    </Field>
  )
  switch (b.type) {
    case 'heading':
      return (
        <>
          <Field id={`${id}-t`} label={t('Text')}>
            <Input id={`${id}-t`} value={b.text} maxLength={200} data-testid="block-text" {...bad('text')} onChange={(e) => set({ ...b, text: e.target.value })} />
            {why('text')}
          </Field>
          <div className="flex gap-3">
            <Field id={`${id}-l`} label={t('Size')}>
              <select id={`${id}-l`} className={SELECT} value={b.level} onChange={(e) => set({ ...b, level: Number(e.target.value) as 1 | 2 | 3 })}>
                <option value={1}>{t('Large')}</option>
                <option value={2}>{t('Medium')}</option>
                <option value={3}>{t('Small')}</option>
              </select>
            </Field>
            {align(b.align, (a) => set({ ...b, align: a }))}
          </div>
        </>
      )
    case 'text':
      return (
        <>
          <Field id={`${id}-t`} label={t('Text')}>
            <Textarea id={`${id}-t`} rows={3} value={b.text} maxLength={2000} data-testid="block-text" {...bad('text')} onChange={(e) => set({ ...b, text: e.target.value })} />
            {why('text')}
          </Field>
          <div className="flex gap-3">
            <Field id={`${id}-tone`} label={t('Tone')}>
              <select id={`${id}-tone`} className={SELECT} value={b.tone ?? 'default'} onChange={(e) => set({ ...b, tone: e.target.value as 'default' | 'muted' | 'accent' })}>
                <option value="default">{t('Normal')}</option>
                <option value="muted">{t('Muted')}</option>
                <option value="accent">{t('Accent')}</option>
              </select>
            </Field>
            {align(b.align, (a) => set({ ...b, align: a }))}
          </div>
        </>
      )
    case 'button':
      return (
        <>
          <Field id={`${id}-lb`} label={t('Label')}>
            <Input id={`${id}-lb`} value={b.label} maxLength={80} data-testid="block-label" {...bad('label')} onChange={(e) => set({ ...b, label: e.target.value })} />
            {why('label')}
          </Field>
          <Field id={`${id}-hr`} label={t('Address (https://, mailto: or #/…)')}>
            <Input id={`${id}-hr`} value={b.href} maxLength={500} data-testid="block-href" {...bad('href')} onChange={(e) => set({ ...b, href: e.target.value })} />
            {why('href')}
          </Field>
          <div className="flex gap-3">
            <Field id={`${id}-st`} label={t('Style')}>
              <select id={`${id}-st`} className={SELECT} value={b.style ?? 'primary'} onChange={(e) => set({ ...b, style: e.target.value as 'primary' | 'outline' })}>
                <option value="primary">{t('Filled')}</option>
                <option value="outline">{t('Outline')}</option>
              </select>
            </Field>
            {align(b.align, (a) => set({ ...b, align: a }))}
          </div>
        </>
      )
    case 'cards':
      return (
        <div className="grid gap-2">
          {b.items.map((c, j) => (
            <div key={j} className="grid gap-1.5 rounded-md border p-2">
              <Input aria-label={t('Title')} placeholder={t('Title')} value={c.title} maxLength={120} {...bad(`card.${j}.title`)} onChange={(e) => set({ ...b, items: b.items.map((x, k) => (k === j ? { ...x, title: e.target.value } : x)) })} />
              {why(`card.${j}.title`)}
              <Textarea aria-label={t('Text')} placeholder={t('Text')} rows={2} value={c.text} maxLength={500} {...bad(`card.${j}.text`)} onChange={(e) => set({ ...b, items: b.items.map((x, k) => (k === j ? { ...x, text: e.target.value } : x)) })} />
              {why(`card.${j}.text`)}
              <Input aria-label={t('Address (https://, mailto: or #/…)')} placeholder="https://" value={c.href ?? ''} maxLength={500} data-testid="card-href" {...bad(`card.${j}.href`)} onChange={(e) => set({ ...b, items: b.items.map((x, k) => (k === j ? { ...x, href: e.target.value } : x)) })} />
              {why(`card.${j}.href`)}
              <Button size="sm" variant="ghost" className="justify-self-end" onClick={() => set({ ...b, items: b.items.filter((_, k) => k !== j) })}>
                <Trash2 /> {t('Remove')}
              </Button>
            </div>
          ))}
          {b.items.length < 6 && (
            <Button size="sm" variant="outline" className="justify-self-start" onClick={() => set({ ...b, items: [...b.items, { title: '', text: '' }] })}>
              <Plus /> {t('Add a card')}
            </Button>
          )}
        </div>
      )
    case 'hero':
      return (
        <>
          <Field id={`${id}-t`} label={t('Title')}>
            <Input id={`${id}-t`} value={b.title} maxLength={200} data-testid="block-text" {...bad('title')} onChange={(e) => set({ ...b, title: e.target.value })} />
            {why('title')}
          </Field>
          <Field id={`${id}-x`} label={t('Text')}>
            <Textarea id={`${id}-x`} rows={3} value={b.text} maxLength={500} {...bad('text')} onChange={(e) => set({ ...b, text: e.target.value })} />
            {why('text')}
          </Field>
          <Field id={`${id}-lb`} label={t('Button label (optional)')}>
            <Input id={`${id}-lb`} value={b.label} maxLength={80} data-testid="block-label" {...bad('label')} onChange={(e) => set({ ...b, label: e.target.value })} />
            {why('label')}
          </Field>
          <Field id={`${id}-hr`} label={t('Address (https://, mailto: or #/…)')}>
            <Input id={`${id}-hr`} value={b.href} maxLength={500} data-testid="block-href" {...bad('href')} onChange={(e) => set({ ...b, href: e.target.value })} />
            {why('href')}
          </Field>
          <div className="flex flex-wrap gap-3">
            <Field id={`${id}-tn`} label={t('Look')}>
              <select id={`${id}-tn`} className={SELECT} value={b.tone ?? 'soft'} onChange={(e) => set({ ...b, tone: e.target.value as 'plain' | 'soft' | 'accent' })}>
                <option value="plain">{t('Plain')}</option>
                <option value="soft">{t('Soft')}</option>
                <option value="accent">{t('Accent')}</option>
              </select>
            </Field>
            {align(b.align, (a) => set({ ...b, align: a }))}
          </div>
        </>
      )
    case 'columns':
      return (
        <div className="grid gap-2">
          {b.items.map((c, j) => (
            <div key={j} className="grid gap-1.5 rounded-md border p-2">
              <Input aria-label={t('Title')} placeholder={t('Title')} value={c.title} maxLength={120} {...bad(`col.${j}.title`)} onChange={(e) => set({ ...b, items: b.items.map((x, k) => (k === j ? { ...x, title: e.target.value } : x)) })} />
              {why(`col.${j}.title`)}
              <Textarea aria-label={t('Text')} placeholder={t('Text')} rows={2} value={c.text} maxLength={500} {...bad(`col.${j}.text`)} onChange={(e) => set({ ...b, items: b.items.map((x, k) => (k === j ? { ...x, text: e.target.value } : x)) })} />
              {why(`col.${j}.text`)}
              <Input aria-label={t('Link label (optional)')} placeholder={t('Link label (optional)')} value={c.label ?? ''} maxLength={80} {...bad(`col.${j}.label`)} onChange={(e) => set({ ...b, items: b.items.map((x, k) => (k === j ? { ...x, label: e.target.value } : x)) })} />
              {why(`col.${j}.label`)}
              <Input aria-label={t('Address (https://, mailto: or #/…)')} placeholder="https://" value={c.href ?? ''} maxLength={500} {...bad(`col.${j}.href`)} onChange={(e) => set({ ...b, items: b.items.map((x, k) => (k === j ? { ...x, href: e.target.value } : x)) })} />
              {why(`col.${j}.href`)}
              <Button size="sm" variant="ghost" className="justify-self-end" onClick={() => set({ ...b, items: b.items.filter((_, k) => k !== j) })}>
                <Trash2 /> {t('Remove')}
              </Button>
            </div>
          ))}
          {b.items.length < 3 && (
            <Button size="sm" variant="outline" className="justify-self-start" onClick={() => set({ ...b, items: [...b.items, { title: '', text: '' }] })}>
              <Plus /> {t('Add a column')}
            </Button>
          )}
        </div>
      )
    case 'links':
      return (
        <div className="grid gap-2">
          <Field id={`${id}-t`} label={t('Title')}>
            <Input id={`${id}-t`} value={b.title} maxLength={120} {...bad('title')} onChange={(e) => set({ ...b, title: e.target.value })} />
            {why('title')}
          </Field>
          {b.items.map((l, j) => (
            <div key={j} className="grid gap-1.5 rounded-md border p-2">
              <Input aria-label={t('Label')} placeholder={t('Label')} value={l.label} maxLength={80} {...bad(`link.${j}.label`)} onChange={(e) => set({ ...b, items: b.items.map((x, k) => (k === j ? { ...x, label: e.target.value } : x)) })} />
              {why(`link.${j}.label`)}
              <Input aria-label={t('Address (https://, mailto: or #/…)')} placeholder="https://" value={l.href} maxLength={500} {...bad(`link.${j}.href`)} onChange={(e) => set({ ...b, items: b.items.map((x, k) => (k === j ? { ...x, href: e.target.value } : x)) })} />
              {why(`link.${j}.href`)}
              <Button size="sm" variant="ghost" className="justify-self-end" onClick={() => set({ ...b, items: b.items.filter((_, k) => k !== j) })}>
                <Trash2 /> {t('Remove')}
              </Button>
            </div>
          ))}
          {b.items.length < 10 && (
            <Button size="sm" variant="outline" className="justify-self-start" onClick={() => set({ ...b, items: [...b.items, { label: '', href: 'https://' }] })}>
              <Plus /> {t('Add a link')}
            </Button>
          )}
        </div>
      )
    case 'note':
      return (
        <>
          <Field id={`${id}-t`} label={t('Text')}>
            <Textarea id={`${id}-t`} rows={3} value={b.text} maxLength={500} data-testid="block-text" {...bad('text')} onChange={(e) => set({ ...b, text: e.target.value })} />
            {why('text')}
          </Field>
          <Field id={`${id}-tn`} label={t('Kind')}>
            <select id={`${id}-tn`} className={SELECT} value={b.tone ?? 'info'} onChange={(e) => set({ ...b, tone: e.target.value as 'info' | 'success' | 'warning' })}>
              <option value="info">{t('Information')}</option>
              <option value="success">{t('Good news')}</option>
              <option value="warning">{t('Warning')}</option>
            </select>
          </Field>
        </>
      )
    case 'slot':
      return <p className="text-sm text-muted-foreground">{t('The product draws this part itself. Move it to put your blocks above or below it.')}</p>
    case 'spacer':
      return (
        <Field id={`${id}-sz`} label={t('Size')}>
          <select id={`${id}-sz`} className={SELECT} value={b.size ?? 'm'} onChange={(e) => set({ ...b, size: e.target.value as 's' | 'm' | 'l' })}>
            <option value="s">{t('Small')}</option>
            <option value="m">{t('Medium')}</option>
            <option value="l">{t('Large')}</option>
          </select>
        </Field>
      )
    default:
      return null
  }
}

/** The side panel of the sign-in page: the colours, the texts and the lines that replace those of the product. */
export function PanelFields({ panel, set, issues }: { panel: SidePanel | undefined; set: (p: SidePanel) => void; issues: PageIssue[] }) {
  const p = panel ?? {}
  const err = (field: string) => issues.find((x) => x.field === field)
  const tone = p.tone ?? 'band'
  return (
    <div className="grid gap-3 md:grid-cols-2" data-testid="panel-fields">
      <Field id="pf-tone" label={t('Colours')}>
        <select id="pf-tone" className={SELECT} data-testid="panel-tone" value={tone} onChange={(e) => set({ ...p, tone: e.target.value as SidePanel['tone'] })}>
          <option value="band">{t('Band of the theme')}</option>
          <option value="accent">{t('Accent')}</option>
          <option value="soft">{t('Soft')}</option>
          <option value="plain">{t('Plain')}</option>
        </select>
      </Field>
      {tone === 'band' && (
        <Field id="pf-img" label={t('Image of the band')}>
          <select id="pf-img" className={SELECT} value={p.image ?? 'show'} onChange={(e) => set({ ...p, image: e.target.value as 'show' | 'hide' })}>
            <option value="show">{t('Show')}</option>
            <option value="hide">{t('Hide')}</option>
          </select>
        </Field>
      )}
      <Field id="pf-title" label={t('Title')}>
        <Input id="pf-title" value={p.title ?? ''} maxLength={120} placeholder={t('Your work, in one place')} aria-invalid={!!err('panel.title')} onChange={(e) => set({ ...p, title: e.target.value })} />
        {err('panel.title') && <p className="text-xs text-destructive">{err('panel.title')!.message}</p>}
      </Field>
      <Field id="pf-text" label={t('Text')}>
        <Textarea id="pf-text" rows={2} value={p.text ?? ''} maxLength={300} aria-invalid={!!err('panel.text')} onChange={(e) => set({ ...p, text: e.target.value })} />
        {err('panel.text') && <p className="text-xs text-destructive">{err('panel.text')!.message}</p>}
      </Field>
      <div className="md:col-span-2">
        <Field id="pf-lines" label={t('Lines with a tick (one per line, up to 4)')}>
          <Textarea id="pf-lines" rows={4} value={(p.features ?? []).join('\n')} aria-invalid={!!err('panel.features')} onChange={(e) => set({ ...p, features: e.target.value.split('\n') })} />
          {err('panel.features') && <p className="text-xs text-destructive">{err('panel.features')!.message}</p>}
        </Field>
      </div>
    </div>
  )
}
