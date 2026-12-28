// Editor of the pages of a tenant (Tenant settings › Identity and appearance › Pages): the sign-in page and the Home, composed with
// blocks, per language, with a draft that is previewed and a publication. No free HTML or CSS: a closed set of blocks and tokens.
import { ArrowDown, ArrowUp, ChevronDown, PanelLeftClose, PanelLeftOpen, Plus, Trash2 } from 'lucide-react'
import { useEffect, useMemo, useState } from 'react'
import { toast } from 'sonner'
import { api, errText } from '../api.ts'
import { Button } from '@/components/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Textarea } from '@/components/ui/textarea'
import { useApi } from './core.ts'
import { t, useLanguages } from './i18n.ts'
import { Loading } from './kit.tsx'
import { PageBlocks, type Block, type PageData } from './PageBlocks.tsx'
import { checkPage, type PageIssue } from './pagecheck.ts'
import PageFullPreview from './PageFullPreview.tsx'
import { useQueryClient } from '@tanstack/react-query'

const enc = encodeURIComponent
const EMPTY: PageData = { options: { background: 'none' }, blocks: [] }
const SELECT = 'h-9 rounded-md border bg-background px-2 text-sm'

interface Editor {
  page: string
  lang: string
  draft: PageData | null
  published: PageData | null
  /** the page of the product, when the tenant has composed none: where the editor starts */
  default?: PageData | null
  langs: string[]
}

const NEW: Record<Block['type'], () => Block> = {
  heading: () => ({ type: 'heading', text: '', level: 2 }),
  text: () => ({ type: 'text', text: '' }),
  button: () => ({ type: 'button', label: '', href: 'https://' }),
  cards: () => ({ type: 'cards', items: [{ title: '', text: '' }] }),
  divider: () => ({ type: 'divider' }),
  spacer: () => ({ type: 'spacer', size: 'm' }),
}

const label = (type: Block['type']) =>
  ({ heading: t('Heading'), text: t('Text'), button: t('Button'), cards: t('Cards'), divider: t('Divider'), spacer: t('Space') })[type]

export default function PageEditor({ slug }: { slug: string }) {
  const [page, setPage] = useState<'login' | 'home'>('login')
  const [lang, setLang] = useState('')
  const langs = useLanguages()
  const key = ['page-editor', slug, page, lang]
  const q = useApi<Editor>(key, `/api/t/${enc(slug)}/manage/pages/${page}?lang=${enc(lang)}`)
  const qc = useQueryClient()
  const [work, setWork] = useState<PageData>(EMPTY)
  const [dirty, setDirty] = useState(false)
  const [busy, setBusy] = useState(false)
  const [fromDefault, setFromDefault] = useState(false)
  const [collapsed, setCollapsed] = useState(false)
  useEffect(() => {
    if (q.data) {
      setWork(q.data.draft ?? q.data.published ?? q.data.default ?? EMPTY)
      setFromDefault(!q.data.draft && !q.data.published && !!q.data.default)
      setDirty(false)
    }
  }, [q.data])
  const issues = useMemo(() => checkPage(work), [work])
  const issueOf = (block: number) => issues.filter((i) => i.block === block)
  const edit = (f: (p: PageData) => PageData) => {
    setWork((w) => f(w))
    setDirty(true)
  }
  const setBlock = (i: number, b: Block) => edit((w) => ({ ...w, blocks: w.blocks.map((x, j) => (j === i ? b : x)) }))
  const move = (i: number, d: number) =>
    edit((w) => {
      const blocks = [...w.blocks]
      const j = i + d
      if (j < 0 || j >= blocks.length) return w
      ;[blocks[i], blocks[j]] = [blocks[j]!, blocks[i]!]
      return { ...w, blocks }
    })
  const base = `/api/t/${enc(slug)}/manage/pages/${page}`
  async function run(f: () => Promise<unknown>, ok: string) {
    setBusy(true)
    try {
      await f()
      toast.success(ok)
      await qc.invalidateQueries({ queryKey: key })
      void qc.invalidateQueries({ queryKey: ['tenant-page', slug] })
    } catch (e) {
      toast.error(errText(e))
    } finally {
      setBusy(false)
    }
  }
  const save = () => api('PUT', `${base}?lang=${enc(lang)}`, work)
  const publish = async () => {
    if (dirty || fromDefault) await save()
    await api('POST', `${base}/publish?lang=${enc(lang)}`)
  }
  const d = q.data
  return (
    <Card data-testid="page-editor">
      <CardHeader>
        <CardTitle>{t('Pages')}</CardTitle>
        <CardDescription>{t('Compose the sign-in page and the Home with blocks. Save a draft, look at the preview and publish it; nobody sees a draft.')}</CardDescription>
      </CardHeader>
      <CardContent className="grid gap-4">
        <div className="flex flex-wrap items-end gap-3">
          <div className="grid gap-1">
            <Label htmlFor="pe-page">{t('Page')}</Label>
            <select id="pe-page" className={SELECT} data-testid="page-select" value={page} onChange={(e) => setPage(e.target.value as 'login' | 'home')}>
              <option value="login">{t('Sign-in page')}</option>
              <option value="home">{t('Home')}</option>
            </select>
          </div>
          <div className="grid gap-1">
            <Label htmlFor="pe-lang">{t('Language')}</Label>
            <select id="pe-lang" className={SELECT} data-testid="page-lang" value={lang} onChange={(e) => setLang(e.target.value)}>
              <option value="">{t('All languages')}</option>
              {langs.map((l) => (
                <option key={l.id} value={l.id}>
                  {l.name}
                  {d?.langs.includes(l.id) ? ' ●' : ''}
                </option>
              ))}
            </select>
          </div>
          <div className="grid gap-1">
            <Label htmlFor="pe-bg">{t('Background')}</Label>
            <select id="pe-bg" className={SELECT} data-testid="page-background" value={work.options?.background ?? 'none'} onChange={(e) => edit((w) => ({ ...w, options: { ...w.options, background: e.target.value as 'none' | 'soft' | 'accent' } }))}>
              <option value="none">{t('None')}</option>
              <option value="soft">{t('Soft')}</option>
              <option value="accent">{t('Accent')}</option>
            </select>
          </div>
          {d && (
            <span className="ml-auto text-xs text-muted-foreground" data-testid="page-state">
              {dirty ? t('Unsaved changes') : fromDefault ? t('Default of the product') : d.draft ? t('Draft saved, not published') : d.published ? t('Published') : t('Nothing yet')}
            </span>
          )}
        </div>
        {fromDefault && (
          <p className="rounded-md border border-dashed bg-muted/50 p-3 text-sm" data-testid="page-default-note">
            {t('This is the default of the product; saving a draft creates your own page.')}
          </p>
        )}
        {q.isLoading ? (
          <Loading />
        ) : (
          <div className={`grid gap-4 ${collapsed ? 'lg:grid-cols-[3rem_minmax(0,1fr)]' : 'lg:grid-cols-[minmax(0,22rem)_minmax(0,1fr)]'}`}>
            <div className="flex min-h-0 flex-col rounded-lg border lg:sticky lg:top-16 lg:max-h-[calc(100svh-6rem)] lg:self-start" data-testid="page-blocks">
              <div className={`flex shrink-0 items-center gap-2 p-2 ${collapsed ? 'lg:flex-col' : 'border-b'}`}>
                <Button size="icon" variant="ghost" className="size-8" data-testid="page-collapse" aria-expanded={!collapsed} aria-label={collapsed ? t('Show the components') : t('Hide the components')} title={collapsed ? t('Show the components') : t('Hide the components')} onClick={() => setCollapsed((c) => !c)}>
                  {collapsed ? <PanelLeftOpen /> : <PanelLeftClose />}
                </Button>
                {!collapsed && <b className="text-sm">{t('Components')}</b>}
                {!collapsed && (
                  <span className="ml-auto text-xs text-muted-foreground">{work.blocks.length}</span>
                )}
                <DropdownMenu>
                  <DropdownMenuTrigger asChild>
                    <Button size="sm" variant="outline" className={collapsed ? 'lg:size-8 lg:px-0' : ''} data-testid="add-menu" aria-label={t('Add a block')}>
                      <Plus />
                      {!collapsed && (
                        <>
                          {t('Add')} <ChevronDown />
                        </>
                      )}
                    </Button>
                  </DropdownMenuTrigger>
                  <DropdownMenuContent align="start">
                    {(Object.keys(NEW) as Block['type'][]).map((type) => (
                      <DropdownMenuItem key={type} data-testid={`add-${type}`} onSelect={() => edit((w) => ({ ...w, blocks: [...w.blocks, NEW[type]()] }))}>
                        {label(type)}
                      </DropdownMenuItem>
                    ))}
                  </DropdownMenuContent>
                </DropdownMenu>
              </div>
              {!collapsed && (
                <div className="grid min-h-0 content-start gap-3 overflow-y-auto p-3" data-testid="page-blocks-list">
                  {work.blocks.map((b, i) => (
                    <div key={i} className={`grid gap-2 rounded-lg border p-3 ${issueOf(i).length ? 'border-destructive' : ''}`} data-testid="page-block" data-invalid={issueOf(i).length ? 'true' : undefined}>
                      <div className="flex items-center gap-1">
                        <b className="text-sm">{label(b.type)}</b>
                        <span className="ml-auto" />
                        <Button size="icon" variant="ghost" className="size-7" aria-label={t('Move up')} disabled={i === 0} onClick={() => move(i, -1)}>
                          <ArrowUp />
                        </Button>
                        <Button size="icon" variant="ghost" className="size-7" aria-label={t('Move down')} disabled={i === work.blocks.length - 1} onClick={() => move(i, 1)}>
                          <ArrowDown />
                        </Button>
                        <Button size="icon" variant="ghost" className="size-7" aria-label={t('Remove')} onClick={() => edit((w) => ({ ...w, blocks: w.blocks.filter((_, j) => j !== i) }))}>
                          <Trash2 />
                        </Button>
                      </div>
                      <Fields b={b} set={(nb) => setBlock(i, nb)} issues={issueOf(i)} />
                    </div>
                  ))}
                </div>
              )}
            </div>
            <div className="grid content-start gap-2 lg:sticky lg:top-16 lg:self-start" aria-label={t('Preview')}>
              <PageFullPreview slug={slug} page={page} data={work} />
              {/* the blocks alone, for a test that reads them and for a screen reader */}
              <div className="sr-only">{work.blocks.length ? <PageBlocks page={work} testid="page-preview" /> : null}</div>
            </div>
          </div>
        )}
        {issues.length > 0 && (
          <ul className="grid gap-0.5 rounded-md border border-destructive/50 bg-destructive/5 p-3 text-sm text-destructive" role="alert" data-testid="page-issues">
            {issues.map((i, k) => (
              <li key={k}>
                {i.where}: {i.message}
              </li>
            ))}
          </ul>
        )}
        <div className="flex flex-wrap gap-2">
          <Button disabled={busy || issues.length > 0 || !(dirty || fromDefault)} data-testid="page-save" onClick={() => void run(save, t('Draft saved'))}>
            {t('Save the draft')}
          </Button>
          <Button variant="default" disabled={busy || issues.length > 0 || (!dirty && !fromDefault && !d?.draft)} data-testid="page-publish" onClick={() => void run(publish, t('Published'))}>
            {t('Publish')}
          </Button>
          <Button variant="outline" disabled={busy || !d?.draft} data-testid="page-discard" onClick={() => void run(() => api('DELETE', `${base}?lang=${enc(lang)}`), t('Draft discarded'))}>
            {t('Discard the draft')}
          </Button>
          <Button variant="outline" disabled={busy || !d?.published} data-testid="page-unpublish" onClick={() => void run(() => api('DELETE', `${base}?lang=${enc(lang)}&published=1`), t('Taken down'))}>
            {t('Take it down')}
          </Button>
        </div>
      </CardContent>
    </Card>
  )
}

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
function Fields({ b, set, issues }: { b: Block; set: (b: Block) => void; issues: PageIssue[] }) {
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
