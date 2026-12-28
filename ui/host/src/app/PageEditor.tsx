// Editor of the pages of a tenant (Tenant settings › Identity and appearance › Pages): the sign-in page and the Home, composed with
// blocks, per language, with a draft that is previewed and a publication. No free HTML or CSS: a closed set of blocks and tokens.
// Three places: the components (a palette to drag from, and the blocks of the page in order), the preview (click a block to change it,
// drop a component where the line shows) and the settings of the selected block. On a narrow screen the settings open under the
// block in the list and the panels stack.
import { ArrowDown, ArrowUp, ChevronDown, GripVertical, LayoutTemplate, PanelLeftClose, PanelLeftOpen, Plus, Trash2 } from 'lucide-react'
import { useEffect, useMemo, useState } from 'react'
import { toast } from 'sonner'
import { api, errText } from '../api.ts'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import { Label } from '@/components/ui/label'
import { useConfirm } from './confirm.ts'
import { useApi } from './core.ts'
import { t, useLanguages } from './i18n.ts'
import { Loading } from './kit.tsx'
import { Fields, PanelFields } from './PageFields.tsx'
import { PageBlocks, type Block, type PageData } from './PageBlocks.tsx'
import { checkPage } from './pagecheck.ts'
import { dragging, endDrag, moveBlock, startDrag, type Drag } from './pagedrag.ts'
import PageFullPreview from './PageFullPreview.tsx'
import { TEMPLATES } from './pagetemplates.ts'
import { useQueryClient } from '@tanstack/react-query'

const enc = encodeURIComponent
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

type Kind = Exclude<Block['type'], 'slot'>

const NEW: Record<Kind, () => Block> = {
  heading: () => ({ type: 'heading', text: '', level: 2 }),
  text: () => ({ type: 'text', text: '' }),
  button: () => ({ type: 'button', label: '', href: 'https://' }),
  hero: () => ({ type: 'hero', title: '', text: '', label: '', href: '', tone: 'soft' }),
  cards: () => ({ type: 'cards', items: [{ title: '', text: '' }] }),
  columns: () => ({ type: 'columns', items: [{ title: '', text: '' }, { title: '', text: '' }] }),
  links: () => ({ type: 'links', title: '', items: [{ label: '', href: 'https://' }] }),
  note: () => ({ type: 'note', text: '', tone: 'info' }),
  divider: () => ({ type: 'divider' }),
  spacer: () => ({ type: 'spacer', size: 'm' }),
}

const KINDS = Object.keys(NEW) as Kind[]

const label = (type: Block['type'], page: 'login' | 'home' = 'home') =>
  ({
    heading: t('Heading'), text: t('Text'), button: t('Button'), hero: t('Banner'), cards: t('Cards'), columns: t('Columns'),
    links: t('Links'), note: t('Note'), divider: t('Divider'), spacer: t('Space'),
    slot: page === 'home' ? t('Catalog (fixed part)') : t('Sign-in form (fixed part)'),
  })[type]

/** The page always carries the place of the part of the product, so the editor can show it and move it. */
function withSlot(p: PageData, page: 'login' | 'home'): PageData {
  if (p.blocks.some((b) => b.type === 'slot')) return p
  return { ...p, blocks: [...p.blocks, { type: 'slot', slot: page === 'home' ? 'catalog' : 'form' }] }
}

/** A few words of a block, to tell the rows of the list apart. */
function summary(b: Block): string {
  const s =
    b.type === 'heading' || b.type === 'text' || b.type === 'note' ? b.text
    : b.type === 'button' ? b.label
    : b.type === 'hero' ? b.title || b.text
    : b.type === 'cards' ? b.items[0]?.title
    : b.type === 'columns' ? b.items[0]?.title
    : b.type === 'links' ? b.title || b.items[0]?.label
    : ''
  return (s ?? '').replace(/\s+/g, ' ').slice(0, 60)
}

/** True when the window is at least `px` wide. */
function useMinWidth(px: number) {
  const [yes, setYes] = useState(() => window.matchMedia(`(min-width: ${px}px)`).matches)
  useEffect(() => {
    const m = window.matchMedia(`(min-width: ${px}px)`)
    const f = () => setYes(m.matches)
    m.addEventListener('change', f)
    return () => m.removeEventListener('change', f)
  }, [px])
  return yes
}

export default function PageEditor({ slug }: { slug: string }) {
  const [page, setPage] = useState<'login' | 'home'>('login')
  const [lang, setLang] = useState('')
  const langs = useLanguages()
  const key = ['page-editor', slug, page, lang]
  const q = useApi<Editor>(key, `/api/t/${enc(slug)}/manage/pages/${page}?lang=${enc(lang)}`)
  const qc = useQueryClient()
  const confirm = useConfirm()
  const wide = useMinWidth(1536)
  const [work, setWork] = useState<PageData>({ options: { background: 'none' }, blocks: [] })
  const [dirty, setDirty] = useState(false)
  const [busy, setBusy] = useState(false)
  const [fromDefault, setFromDefault] = useState(false)
  const [collapsed, setCollapsed] = useState(false)
  const [selected, setSelected] = useState<number | null>(null)
  const [over, setOver] = useState<number | null>(null)
  useEffect(() => {
    if (q.data) {
      setWork(withSlot(q.data.draft ?? q.data.published ?? q.data.default ?? { options: { background: 'none' }, blocks: [] }, page))
      setFromDefault(!q.data.draft && !q.data.published && !!q.data.default)
      setDirty(false)
      setSelected(null)
    }
  }, [q.data, page])
  const issues = useMemo(() => checkPage(work), [work])
  const issueOf = (block: number) => issues.filter((i) => i.block === block)
  const edit = (f: (p: PageData) => PageData) => {
    setWork((w) => f(w))
    setDirty(true)
  }
  const setBlock = (i: number, b: Block) => edit((w) => ({ ...w, blocks: w.blocks.map((x, j) => (j === i ? b : x)) }))
  const move = (i: number, d: number) => {
    const j = i + d
    if (j < 0 || j >= work.blocks.length) return
    edit((w) => ({ ...w, blocks: moveBlock(w.blocks, i, d > 0 ? j + 1 : j) }))
    setSelected((s) => (s === i ? j : s === j ? i : s))
  }
  const remove = (i: number) => {
    edit((w) => ({ ...w, blocks: w.blocks.filter((_, j) => j !== i) }))
    setSelected(null)
  }
  /** A component of the palette dropped at `at`, or a block of the page moved there (an insertion point). */
  const drop = (d: Drag, at: number) => {
    setOver(null)
    endDrag()
    if (d.kind === 'new') {
      edit((w) => ({ ...w, blocks: [...w.blocks.slice(0, at), NEW[d.type](), ...w.blocks.slice(at)] }))
      setSelected(at)
    } else {
      edit((w) => ({ ...w, blocks: moveBlock(w.blocks, d.index, at) }))
      setSelected(d.index < at ? at - 1 : at)
    }
  }
  const dropOn = (at: number) => {
    const d = dragging()
    setOver(null)
    if (d) drop(d, at)
  }
  const add = (type: Kind) => {
    const slotAt = work.blocks.findIndex((b) => b.type === 'slot')
    // a new block goes above the part of the product (as the blocks always did), at the end when the page has none
    drop({ kind: 'new', type }, slotAt >= 0 ? slotAt : work.blocks.length)
  }
  const applyTemplate = async (id: string) => {
    const tpl = TEMPLATES.find((x) => x.id === id)
    if (!tpl) return
    if (work.blocks.some((b) => b.type !== 'slot') && !(await confirm(t('Replace the blocks of the page with the template "{name}"?', { name: tpl.name() }), true))) return
    edit(() => tpl.page(page))
    setSelected(null)
  }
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
  const sel = selected !== null ? work.blocks[selected] : undefined
  const fields = (i: number, b: Block) => <Fields b={b} set={(nb) => setBlock(i, nb)} issues={issueOf(i)} />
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
          <div className="grid gap-1">
            <Label htmlFor="pe-intro">{page === 'home' ? t('Introduction of the product') : t('Panel of the product')}</Label>
            <select id="pe-intro" className={SELECT} data-testid="page-intro" value={work.options?.intro ?? 'show'} onChange={(e) => edit((w) => ({ ...w, options: { ...w.options, intro: e.target.value as 'show' | 'hide' } }))}>
              <option value="show">{t('Show')}</option>
              <option value="hide">{t('Hide')}</option>
            </select>
          </div>
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button variant="outline" data-testid="page-templates">
                <LayoutTemplate /> {t('Templates')} <ChevronDown />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start" className="w-72">
              {TEMPLATES.map((x) => (
                <DropdownMenuItem key={x.id} data-testid={`template-${x.id}`} className="grid gap-0.5" onSelect={() => void applyTemplate(x.id)}>
                  <b>{x.name()}</b>
                  <span className="text-xs text-muted-foreground">{x.text()}</span>
                </DropdownMenuItem>
              ))}
            </DropdownMenuContent>
          </DropdownMenu>
          {d && (
            <span className="ml-auto text-xs text-muted-foreground" data-testid="page-state">
              {dirty ? t('Unsaved changes') : fromDefault ? t('Default of the product') : d.draft ? t('Draft saved, not published') : d.published ? t('Published') : t('Nothing yet')}
            </span>
          )}
        </div>
        {page === 'login' && !q.isLoading && (
          <details className="rounded-lg border" data-testid="panel-settings">
            <summary className="cursor-pointer px-3 py-2 text-sm font-medium">{t('Side panel of the sign-in page')}</summary>
            <div className="border-t p-3">
              {work.options?.intro === 'hide' && <p className="mb-2 text-xs text-muted-foreground">{t('The panel is hidden: turn on «Panel of the product» to see these changes.')}</p>}
              <PanelFields panel={work.options?.panel} set={(p) => edit((w) => ({ ...w, options: { ...w.options, panel: p } }))} issues={issues.filter((i) => i.block === -1)} />
            </div>
          </details>
        )}
        {q.isLoading ? (
          <Loading />
        ) : (
          <div className={`grid gap-4 ${collapsed ? 'lg:grid-cols-[3rem_minmax(0,1fr)] 2xl:grid-cols-[3rem_minmax(0,1fr)_20rem]' : 'lg:grid-cols-[minmax(0,19rem)_minmax(0,1fr)] 2xl:grid-cols-[minmax(0,17rem)_minmax(0,1fr)_21rem]'}`}>
            <div className="flex min-h-0 min-w-0 flex-col rounded-lg border lg:sticky lg:top-16 lg:max-h-[calc(100svh-6rem)] lg:self-start" data-testid="page-blocks">
              <div className={`flex shrink-0 items-center gap-2 p-2 ${collapsed ? 'lg:flex-col' : 'border-b'}`}>
                <Button size="icon" variant="ghost" className="size-8" data-testid="page-collapse" aria-expanded={!collapsed} aria-label={collapsed ? t('Show the components') : t('Hide the components')} title={collapsed ? t('Show the components') : t('Hide the components')} onClick={() => setCollapsed((c) => !c)}>
                  {collapsed ? <PanelLeftOpen /> : <PanelLeftClose />}
                </Button>
                {!collapsed && <b className="text-sm">{t('Components')}</b>}
                {!collapsed && <span className="ml-auto text-xs text-muted-foreground">{work.blocks.length}</span>}
                {collapsed && <DropdownMenu>
                  <DropdownMenuTrigger asChild>
                    <Button size="sm" variant="outline" className="lg:size-8 lg:px-0" data-testid="add-menu" aria-label={t('Add a block')}>
                      <Plus />
                    </Button>
                  </DropdownMenuTrigger>
                  <DropdownMenuContent align="start">
                    {KINDS.map((type) => (
                      <DropdownMenuItem key={type} data-testid={`add-${type}`} onSelect={() => add(type)}>
                        {label(type)}
                      </DropdownMenuItem>
                    ))}
                  </DropdownMenuContent>
                </DropdownMenu>}
              </div>
              {!collapsed && (
                <div className="grid min-h-0 min-w-0 grid-cols-[minmax(0,1fr)] content-start gap-3 overflow-x-hidden overflow-y-auto p-3" data-testid="page-blocks-list">
                  <div className="grid gap-1.5" data-testid="page-palette">
                    <span className="text-xs text-muted-foreground">{t('Drag a component onto the preview, or click it.')}</span>
                    <div className="grid grid-cols-2 gap-1.5">
                      {KINDS.map((type) => (
                        <button key={type} type="button" draggable data-testid={`palette-${type}`} className="flex cursor-grab items-center gap-1 rounded-md border bg-background px-2 py-1.5 text-left text-xs hover:bg-muted active:cursor-grabbing" onDragStart={(e) => startDrag(e, { kind: 'new', type })} onDragEnd={endDrag} onClick={() => add(type)}>
                          <GripVertical className="size-3 shrink-0 text-muted-foreground" aria-hidden="true" />
                          <span className="truncate">{label(type)}</span>
                        </button>
                      ))}
                    </div>
                  </div>
                  <ol className="grid grid-cols-[minmax(0,1fr)] gap-1.5" aria-label={t('Blocks of the page')}>
                    {work.blocks.map((b, i) => {
                      const isSel = selected === i
                      const bad = issueOf(i).length > 0
                      return (
                        <li
                          key={i}
                          data-testid="page-block"
                          data-invalid={bad ? 'true' : undefined}
                          data-selected={isSel ? 'true' : undefined}
                          draggable
                          className={`grid min-w-0 grid-cols-[minmax(0,1fr)] gap-2 rounded-lg border bg-card p-2 ${bad ? 'border-destructive' : isSel ? 'border-primary ring-1 ring-primary' : ''} ${over === i ? 'border-t-4 border-t-primary' : ''}`}
                          onDragStart={(e) => startDrag(e, { kind: 'move', index: i })}
                          onDragEnd={() => {
                            endDrag()
                            setOver(null)
                          }}
                          onDragOver={(e) => {
                            e.preventDefault()
                            setOver(i)
                          }}
                          onDrop={(e) => {
                            e.preventDefault()
                            dropOn(i)
                          }}
                        >
                          <div className="flex items-center gap-1">
                            <GripVertical className="size-4 shrink-0 cursor-grab text-muted-foreground" aria-hidden="true" />
                            <button type="button" className="min-w-0 flex-1 text-left" aria-expanded={isSel} data-testid="page-block-select" onClick={() => setSelected(isSel ? null : i)}>
                              <b className="block truncate text-sm">{label(b.type, page)}</b>
                              {summary(b) && <span className="block truncate text-xs text-muted-foreground">{summary(b)}</span>}
                            </button>
                            <Button size="icon" variant="ghost" className="size-7" aria-label={t('Move up')} disabled={i === 0} onClick={() => move(i, -1)}>
                              <ArrowUp />
                            </Button>
                            <Button size="icon" variant="ghost" className="size-7" aria-label={t('Move down')} disabled={i === work.blocks.length - 1} onClick={() => move(i, 1)}>
                              <ArrowDown />
                            </Button>
                            {b.type !== 'slot' && (
                              <Button size="icon" variant="ghost" className="size-7" aria-label={t('Remove')} onClick={() => remove(i)}>
                                <Trash2 />
                              </Button>
                            )}
                          </div>
                          {isSel && !wide && <div className="grid gap-2 border-t pt-2">{fields(i, b)}</div>}
                        </li>
                      )
                    })}
                    <li
                      aria-hidden="true"
                      className={`h-4 rounded ${over === work.blocks.length ? 'border-t-4 border-t-primary' : ''}`}
                      onDragOver={(e) => {
                        e.preventDefault()
                        setOver(work.blocks.length)
                      }}
                      onDrop={(e) => {
                        e.preventDefault()
                        dropOn(work.blocks.length)
                      }}
                    />
                  </ol>
                </div>
              )}
            </div>
            <div className="grid content-start gap-3 lg:sticky lg:top-16 lg:self-start" aria-label={t('Preview')}>
              <PageFullPreview slug={slug} page={page} data={work} selected={selected} onSelect={setSelected} onDropAt={drop} />
              {/* the blocks alone, for a test that reads them and for a screen reader */}
              <div className="sr-only">{work.blocks.length ? <PageBlocks page={work} testid="page-preview" /> : null}</div>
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
            </div>
            {wide && (
              <aside className="rounded-lg border 2xl:sticky 2xl:top-16 2xl:max-h-[calc(100svh-6rem)] 2xl:self-start 2xl:overflow-y-auto" data-testid="page-settings" aria-label={t('Settings of the block')}>
                <div className="border-b p-3">
                  <b className="text-sm">{sel && selected !== null ? label(sel.type, page) : t('Settings')}</b>
                </div>
                <div className="grid gap-2 p-3">{sel && selected !== null ? fields(selected, sel) : <p className="text-sm text-muted-foreground">{t('Click a block in the preview or in the list to change it.')}</p>}</div>
              </aside>
            )}
          </div>
        )}
      </CardContent>
    </Card>
  )
}
