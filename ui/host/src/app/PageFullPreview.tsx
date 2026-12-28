// The preview of the page editor: the whole page as people see it (the Home with its banner and catalog, the sign-in page with its
// form), with the draft in the place of the published page. Nothing in it answers a click or a key (`inert`): a click selects the block
// under it (for the editor to configure), and a component or a block dragged over it drops where the line shows. The page is laid
// out as in a window of `WINDOW` pixels and drawn smaller to fit the width of its container.
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react'
import CatalogHome from './Catalog.tsx'
import { useSessionValue } from './core.ts'
import Login from './Login.tsx'
import type { PageData } from './PageBlocks.tsx'
import { dragging, type Drag } from './pagedrag.ts'
import { PagePreview } from './pagepreview.ts'

const WINDOW = 1280

interface Rect {
  top: number
  left: number
  width: number
  height: number
}

/** `fit`: `both` draws the page as large as the room (width and height) allows, so nothing scrolls; `width` fits the width only. */
export default function PageFullPreview({ slug, page, data, selected, onSelect, onDropAt, fit = 'width' }: { slug: string; page: 'login' | 'home'; data: PageData; selected: number | null; onSelect: (i: number | null) => void; onDropAt: (d: Drag, at: number) => void; fit?: 'both' | 'width' }) {
  const session = useSessionValue()
  const area = useRef<HTMLDivElement>(null)
  const box = useRef<HTMLDivElement>(null)
  const page_ = useRef<HTMLDivElement>(null)
  const [zoom, setZoom] = useState(0.6)
  const zoomRef = useRef(zoom)
  const [natural, setNatural] = useState(0)
  const [room, setRoom] = useState({ w: 0, h: 0 })
  const [frame, setFrame] = useState<Rect | null>(null)
  const [line, setLine] = useState<{ top: number; left: number; width: number } | null>(null)
  const blocks = useCallback(() => [...(page_.current?.querySelectorAll<HTMLElement>('[data-block]') ?? [])].map((el) => ({ el, i: Number(el.dataset.block) })).sort((a, b) => a.i - b.i), [])
  const place = useCallback(() => {
    const b = box.current?.getBoundingClientRect()
    const el = selected === null ? null : blocks().find((x) => x.i === selected)?.el
    if (!b || !el) return setFrame(null)
    const r = el.getBoundingClientRect()
    setFrame({ top: r.top - b.top, left: r.left - b.left, width: r.width, height: r.height })
  }, [blocks, selected])
  // the room the preview has
  useEffect(() => {
    const el = area.current
    if (!el) return
    const measure = () => setRoom({ w: el.clientWidth, h: el.clientHeight })
    measure()
    const ro = new ResizeObserver(measure)
    ro.observe(el)
    return () => ro.disconnect()
  }, [])
  // the height of the page laid out in a window of WINDOW pixels (what is measured is already drawn at the zoom)
  useEffect(() => {
    const el = page_.current
    if (!el) return
    const measure = () => {
      setNatural(Math.ceil(el.getBoundingClientRect().height / zoomRef.current))
      place()
    }
    measure()
    const ro = new ResizeObserver(measure)
    ro.observe(el)
    return () => ro.disconnect()
  }, [place])
  // the zoom: the page as large as the room allows
  useLayoutEffect(() => {
    if (!room.w) return
    const byWidth = room.w / WINDOW
    const byHeight = fit === 'both' && natural > 0 && room.h > 0 ? room.h / natural : Infinity
    const z = Math.round(Math.min(1, Math.max(0.2, Math.min(byWidth, byHeight))) * 1000) / 1000
    zoomRef.current = z
    setZoom(z)
  }, [room, natural, fit])
  // the frame follows the block when the draft changes
  useLayoutEffect(() => {
    place()
  }, [place, data, zoom, natural])
  // where a component dropped at this point lands: before the first block whose middle is below the pointer, and only when the
  // pointer is over the column the blocks are in (the part of the page where a block can be put), else nowhere
  const insertion = (x: number, y: number): { at: number; zone: { top: number; left: number; width: number } } | null => {
    const b = box.current?.getBoundingClientRect()
    const all = blocks()
    if (!b || all.length === 0) return null
    let ref = all[all.length - 1]!
    let at = ref.i + 1
    let edge = 'bottom'
    for (const k of all) {
      const r = k.el.getBoundingClientRect()
      if (y < r.top + r.height / 2) {
        ref = k
        at = k.i
        edge = 'top'
        break
      }
    }
    const r = ref.el.getBoundingClientRect()
    if (x < r.left - 8 || x > r.right + 8) return null
    return { at, zone: { top: (edge === 'top' ? r.top : r.bottom) - b.top, left: r.left - b.left, width: r.width } }
  }
  const pick = (e: React.MouseEvent) => {
    const hit = blocks().find((x) => {
      const r = x.el.getBoundingClientRect()
      return e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom
    })
    onSelect(hit ? hit.i : null)
  }
  return (
    <div ref={area} className={fit === 'both' ? 'flex h-full min-h-0 w-full justify-center' : 'w-full'} data-testid="page-full-preview">
      <div
        ref={box}
        className="relative shrink-0 cursor-pointer overflow-hidden rounded-lg border bg-background"
        style={{ width: Math.floor(WINDOW * zoom) + 2, height: natural ? Math.ceil(natural * zoom) + 2 : undefined }}
        data-testid="page-canvas"
        onClick={pick}
        onDragOver={(e) => {
          if (!dragging()) return
          const at = insertion(e.clientX, e.clientY)
          setLine(at ? at.zone : null)
          if (at) e.preventDefault()
        }}
        onDragLeave={(e) => {
          if (!e.currentTarget.contains(e.relatedTarget as Node | null)) setLine(null)
        }}
        onDrop={(e) => {
          const d = dragging()
          setLine(null)
          const at = insertion(e.clientX, e.clientY)
          if (!d || !at) return
          e.preventDefault()
          onDropAt(d, at.at)
        }}
      >
        <div ref={page_} inert aria-hidden="true" className="relative isolate overflow-hidden" style={{ zoom, width: WINDOW }}>
          <PagePreview.Provider value={data}>{page === 'home' ? <CatalogHome session={session} slug={slug} /> : <Login door="tenant" tenant={slug} preview />}</PagePreview.Provider>
        </div>
        {frame && <div aria-hidden="true" data-testid="page-selection" className="pointer-events-none absolute rounded-sm outline-2 -outline-offset-1 outline-primary" style={{ ...frame, outlineStyle: 'solid', background: 'color-mix(in srgb, var(--primary) 8%, transparent)' }} />}
        {line !== null && (
          <div aria-hidden="true" data-testid="page-drop-line" className="pointer-events-none absolute flex items-center" style={{ top: Math.max(0, line.top - 5), left: line.left, width: line.width, height: 10 }}>
            <span className="size-2.5 shrink-0 rounded-full bg-primary" />
            <span className="h-0.5 flex-1 bg-primary" />
            <span className="size-2.5 shrink-0 rounded-full bg-primary" />
          </div>
        )}
      </div>
    </div>
  )
}
