// The details of an item of the Home: a panel on the right, over the list and as wide as the filter panel. It shows every
// metadata field, with the map when the item has an area, and in its header the actions on the item: open it, and, for the
// owner, publish it on the Home or take it off.
import { ArrowUpRight, Download, EyeOff, FileText, Folder, Globe, X } from 'lucide-react'
import { useQuery } from '@tanstack/react-query'
import { useEffect, useRef, useState } from 'react'
import { api, errText, fmtBytes } from '../api.ts'
import type { HomeCatalogItem, ResourceLink } from '../types.ts'
import { Button } from '@/components/ui/button'
import BboxMap, { type Box } from './BboxMap.tsx'
import { useApi, useTenantCtx } from './core.ts'
import { lang, t } from './i18n.ts'
import { Empty, Loading } from './kit.tsx'
import { setPublic } from './setpublic.ts'
import { defaultsOf, displayValue, withDefaults, type MetaSheet } from './metadataform.ts'
import MetadataSheet from './MetadataSheet.tsx'
import { go, to } from './router.ts'

const enc = encodeURIComponent
interface FolderEntry {
  id: string
  name: string
  is_dir: boolean
  size: number
}

/** The files of a folder of the Home, live: visitors download them one by one or the whole folder as a ZIP. */
function FolderContent({ slug, item }: { slug: string; item: HomeCatalogItem }) {
  const base = `api/t/${enc(slug)}/p/${enc(item.plugin_id)}/files`
  const q = useApi<{ entries: FolderEntry[] }>(['folder-content', slug, item.id], `/${base}?parent=${enc(item.id)}`)
  const entries = q.data?.entries ?? []
  if (q.isLoading || q.error || !entries.length) return null
  // a folder with an index.html is a website, not a collection: its pages are served from a public link of the folder
  const isSite = entries.some((e) => !e.is_dir && e.name.toLowerCase() === 'index.html')
  return (
    <div className="grid gap-1" data-testid="details-folder">
      <div className="flex items-center gap-2">
        <h3 className="text-sm font-semibold">{t('In this folder')}</h3>
        <a className="ml-auto text-xs font-medium text-primary-strong hover:underline" href={`${base}/${enc(item.id)}/zip`} data-testid="details-zip">
          {t('Download as ZIP')}
        </a>
      </div>
      {isSite && (
        <p className="rounded-md bg-muted px-2 py-1.5 text-xs text-muted-foreground" data-testid="details-site">
          {t('This folder is a website: it has an index.html. Share it with a public link to publish it as a site.')}
        </p>
      )}
      <ul className="grid gap-0.5 text-sm">
        {entries.map((e) => (
          <li key={e.id} className="flex items-center gap-2" data-testid="details-folder-entry">
            {e.is_dir ? <Folder className="size-4 shrink-0 text-muted-foreground" /> : <Download className="size-4 shrink-0 text-muted-foreground" />}
            {e.is_dir ? (
              <span className="min-w-0 flex-1 truncate">{e.name}</span>
            ) : (
              <a className="min-w-0 flex-1 truncate text-primary-strong hover:underline" href={`${base}/${enc(e.id)}/content`} download>
                {e.name}
              </a>
            )}
            {!e.is_dir && <span className="shrink-0 text-xs text-muted-foreground">{fmtBytes(e.size)}</span>}
          </li>
        ))}
      </ul>
    </div>
  )
}

/** A link of the app of the item (`[[resources.links]]`): it opens the item in a page of the app, when its condition holds. */
function AppLink({ slug, item, link, anonymous = false }: { slug: string; item: HomeCatalogItem; link: ResourceLink; anonymous?: boolean }) {
  const cond = useQuery({
    queryKey: ['resource-link', slug, item.plugin_id, link.condition, item.id],
    enabled: !!link.condition && !anonymous,
    queryFn: () => api<{ result: unknown }>('POST', `/api/t/${enc(slug)}/p/${enc(item.plugin_id)}/call/${enc(link.condition!)}`, { args: { id: item.id } }),
  })
  // a visitor cannot ask the app: a link with a condition is not shown to them
  if (link.condition && (anonymous || cond.data?.result !== true)) return null
  const href = to.plugin(slug, item.plugin_id, link.route.replace('{id}', item.id))
  return (
    <li>
      <a
        href={href}
        className={LINK}
        data-testid={link.open ? 'details-open-item' : `details-link-${link.key}`}
        onClick={(e) => {
          if (e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return
          e.preventDefault()
          go(href)
        }}
      >
        <ArrowUpRight className="size-4" /> {link.label}
      </a>
    </li>
  )
}

const LINK = 'flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left font-medium text-primary-strong hover:bg-accent hover:underline'

export default function ItemDetails({ item, slug, anonymous, publishing, width, refresh, onClose }: { item: HomeCatalogItem; slug: string; anonymous: boolean; publishing: boolean; width: number; refresh: () => void; onClose: () => void }) {
  const q = useApi<MetaSheet>(['metadata', slug, item.id], `/api/t/${enc(slug)}/resources/${enc(item.id)}/metadata`)
  const [edit, setEdit] = useState(false)
  const ctx = useTenantCtx(slug)
  const allLinks = ctx.data?.plugins.find((p) => p.id === item.plugin_id)?.resources?.find((r) => r.name === item.kind)?.links ?? []
  const openLinks = allLinks.filter((l) => l.open)
  const appLinks = anonymous ? [] : allLinks
  const panel = useRef<HTMLElement>(null)
  // a click outside the panel closes it (not while the metadata dialog is open, nor on dialogs, menus and messages)
  useEffect(() => {
    if (edit) return
    const away = (e: PointerEvent) => {
      const el = e.target as Element | null
      if (!el || panel.current?.contains(el) || el.closest('[role="dialog"], [role="menu"], [data-sonner-toast], [data-radix-popper-content-wrapper]')) return
      onClose()
    }
    document.addEventListener('pointerdown', away)
    return () => document.removeEventListener('pointerdown', away)
  }, [edit, onClose])
  const owner = !anonymous && item.mine
  const canPublish = owner && item.level === 'manage' && publishing && !item.published
  const fields = q.data?.profile.fields ?? []
  const defaults = defaultsOf(item, lang())
  const data = withDefaults(q.data?.data ?? {}, defaults)
  const rows = (from: 'base' | 'plugin') =>
    fields
      .filter((f) => (f.from === 'plugin') === (from === 'plugin') && f.kind !== 'bbox')
      .map((f) => ({ f, text: displayValue(f, data[f.key]) }))
      .filter((r) => r.text)
  const area = data['bbox']
  const box = Array.isArray(area) && area.length === 4 && area.every((x) => typeof x === 'number') ? (area as Box) : null
  const row = ({ f, text }: { f: (typeof fields)[number]; text: string }) => (
    <div key={f.key} className="grid gap-0.5 text-sm" data-testid={`details-field-${f.key}`}>
      <span className="text-xs text-muted-foreground">{t(f.label)}</span>
      <span className="break-words whitespace-pre-wrap">{f.kind === 'bool' ? t('Yes') : text}</span>
    </div>
  )
  const base = rows('base')
  const plugin = rows('plugin')
  return (
    <aside
      ref={panel}
      className="absolute inset-y-0 right-0 z-20 flex w-(--pw) max-w-full flex-col border-l bg-card shadow-2xl max-[820px]:w-full"
      style={{ '--pw': `${width}px` } as React.CSSProperties}
      aria-label={t('Details')}
      data-testid="item-details"
    >
      <div className="flex h-14 shrink-0 items-center gap-2 border-b px-4">
        {item.thumb && (
          <img src={`api/t/${enc(slug)}/resources/${item.id}/thumb?v=${enc(item.updated_at)}`} alt="" className="size-10 shrink-0 rounded-md border object-cover" onError={(e) => (e.currentTarget.style.display = 'none')} />
        )}
        <div className="min-w-0 flex-1">
          <h2 className="truncate text-base leading-tight font-semibold" title={item.title}>
            {item.title || t('(untitled)')}
          </h2>
          <p className="truncate text-xs text-muted-foreground">{[ctx.data?.plugins.find((p) => p.id === item.plugin_id)?.label ?? item.plugin, anonymous ? '' : item.owner].filter(Boolean).join(' · ')}</p>
        </div>
        <Button variant="ghost" size="icon" className="size-7 shrink-0" aria-label={t('Close')} data-testid="details-close" onClick={onClose}>
          <X />
        </Button>
      </div>
      <ul className="shrink-0 border-b p-2 text-sm" aria-label={t('Actions')}>
        {/* what the app declares as the way to open the item itself (the map, the dashboard…), first, for everybody who can read it */}
        {openLinks.map((l) => <AppLink key={l.key} slug={slug} item={item} link={l} anonymous={anonymous} />)}
        <li>
          <a
            href={to.item(slug, item.id)}
            className={LINK}
            data-testid="details-open"
            onClick={(e) => {
              if (e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return
              e.preventDefault()
              go(to.item(slug, item.id))
            }}
          >
            <ArrowUpRight className="size-4" /> {t('Go to the item')}
          </a>
        </li>
        {q.data?.can_edit && (
          <li>
            <button type="button" className={LINK} data-testid="details-metadata" onClick={() => setEdit(true)}>
              <FileText className="size-4" /> {t('Edit metadata')}
            </button>
          </li>
        )}
        {q.data?.can_edit && appLinks.filter((l) => !l.open).map((l) => <AppLink key={l.key} slug={slug} item={item} link={l} />)}
        {canPublish && (
          <li>
            <button type="button" className={LINK} data-testid="details-publish" onClick={() => void setPublic(slug, item.id, true, refresh)}>
              <Globe className="size-4" /> {t('Publish on the home')}
            </button>
          </li>
        )}
        {owner && item.published && (
          <li>
            <button type="button" className={LINK} data-testid="details-unpublish" onClick={() => void setPublic(slug, item.id, false, refresh)}>
              <EyeOff className="size-4" /> {t('Remove from the home')}
            </button>
          </li>
        )}
      </ul>
      <div className="msk-hoverscroll grid min-h-0 flex-1 content-start gap-4 overflow-y-auto p-4">
        {q.isLoading ? (
          <Loading />
        ) : q.error ? (
          <p className="text-sm text-destructive" role="alert">
            {errText(q.error)}
          </p>
        ) : (
          <>
            {item.description && (
              <div className="grid gap-0.5 text-sm" data-testid="details-field-description">
                <span className="text-xs text-muted-foreground">{t('Description')}</span>
                <span className="break-words whitespace-pre-wrap">{item.description}</span>
              </div>
            )}
            {base.map(row)}
            {item.kind === 'folder' && <FolderContent slug={slug} item={item} />}
            {box && (
              <div className="grid gap-1" data-testid="details-area">
                <span className="text-xs text-muted-foreground">{t('Area')}</span>
                <BboxMap box={box} readOnly testid="details-map" />
              </div>
            )}
            {plugin.length > 0 && <h3 className="mt-1 text-sm font-semibold">{t('Fields of the app')}</h3>}
            {plugin.map(row)}
            {!item.description && base.length + plugin.length === 0 && !box && item.kind !== 'folder' && (
              <Empty
                art="documents"
                title={t('No details yet')}
                actions={
                  q.data?.can_edit && (
                    <Button size="sm" onClick={() => setEdit(true)}>
                      {t('Edit metadata')}
                    </Button>
                  )
                }
              >
                {t('This item has no description, keywords or area yet.')}
              </Empty>
            )}
          </>
        )}
      </div>
      {edit && <MetadataSheet slug={slug} id={item.id} title={item.title} defaults={defaults} open={edit} onOpenChange={setEdit} />}
    </aside>
  )
}
