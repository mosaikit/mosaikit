// The area of an item on a map: a Leaflet map with OpenStreetMap tiles. It opens in navigation mode (pan and zoom); the
// "Draw area" toggle turns on drawing, where a drag draws the rectangle and the rectangle can be moved or resized.
// The numbers stay in the fields next to it.
import L from 'leaflet'
import 'leaflet/dist/leaflet.css'
import { Square, Trash2 } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { Button } from '@/components/ui/button'
import { useBrand } from '../brand.ts'
import { t } from './i18n.ts'

/** west, south, east, north */
export type Box = [number, number, number, number]

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v))
const bounds = (b: Box) =>
  L.latLngBounds([
    [b[1], b[0]],
    [b[3], b[2]],
  ])
const OSM = { tiles: 'https://tile.openstreetmap.org/{z}/{x}/{y}.png', attribution: '© OpenStreetMap contributors', max_zoom: 18 }
const STYLE = { color: 'var(--primary, #5b5bd6)', weight: 2, fillOpacity: 0.2 }
const HANDLE = '<div style="width:12px;height:12px;border:2px solid var(--primary,#5b5bd6);background:#fff;border-radius:2px"></div>'

type Grab = { kind: 'new' | 'move'; at: L.LatLng }

const escapeHtml = (x: string) => x.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')

export default function BboxMap({ box, onChange, readOnly, testid }: { box: Box | null; onChange?: (b: Box | null) => void; readOnly?: boolean; testid?: string }) {
  const host = useRef<HTMLDivElement>(null)
  const tiles = useBrand().map ?? OSM
  const source = useRef(tiles)
  const map = useRef<L.Map | null>(null)
  const rect = useRef<L.Rectangle | null>(null)
  const handles = useRef<L.Marker[]>([])
  const grab = useRef<Grab | null>(null)
  const show = useRef<(b: L.LatLngBounds) => void>(() => {})
  const drawing = useRef(false)
  const [draw, setDraw] = useState(false)
  const change = useRef(onChange)
  useEffect(() => {
    change.current = onChange
  })

  // the map is made once
  useEffect(() => {
    const el = host.current
    if (!el) return
    const m = L.map(el, { worldCopyJump: true, minZoom: 1, zoomSnap: 0.5 }).setView([30, 10], 2)
    const src = source.current
    L.tileLayer(src.tiles, {
      maxZoom: src.max_zoom,
      subdomains: 'abc',
      attribution: escapeHtml(src.attribution),
    }).addTo(m)
    map.current = m

    const done = () => {
      const bb = rect.current?.getBounds()
      if (!bb) return
      const b: Box = [clamp(bb.getWest(), -180, 180), clamp(bb.getSouth(), -90, 90), clamp(bb.getEast(), -180, 180), clamp(bb.getNorth(), -90, 90)]
      // a click without a drag draws nothing
      if (b[2] - b[0] > 0.001 && b[3] - b[1] > 0.001) change.current?.(b.map((v) => Math.round(v * 1e4) / 1e4) as Box)
    }
    const paint = (bb: L.LatLngBounds) => {
      if (rect.current) rect.current.setBounds(bb)
      else {
        rect.current = L.rectangle(bb, STYLE).addTo(m)
        rect.current.on('mousedown', (e: L.LeafletMouseEvent) => {
          if (!drawing.current) return
          L.DomEvent.stopPropagation(e)
          grab.current = { kind: 'move', at: e.latlng }
        })
      }
      rect.current.getElement()?.setAttribute('data-testid', 'bbox-rect')
      handles.current.forEach((h) => h.remove())
      handles.current = []
      if (!drawing.current) return
      const c = [bb.getSouthWest(), bb.getSouthEast(), bb.getNorthEast(), bb.getNorthWest()]
      c.forEach((p, i) => {
        const h = L.marker(p, { draggable: true, icon: L.divIcon({ className: '', html: HANDLE, iconSize: [12, 12] }) }).addTo(m)
        const opposite = c[(i + 2) % 4]
        // the opposite corner stays where it is; the rectangle follows the handle
        h.on('drag', () => rect.current?.setBounds(L.latLngBounds(opposite, h.getLatLng())))
        h.on('dragend', () => {
          done()
          if (rect.current) paint(rect.current.getBounds())
        })
        handles.current.push(h)
      })
    }
    show.current = paint

    m.on('mousedown', (e: L.LeafletMouseEvent) => {
      if (drawing.current && change.current) grab.current = { kind: 'new', at: e.latlng }
    })
    m.on('mousemove', (e: L.LeafletMouseEvent) => {
      const g = grab.current
      if (!g) return
      if (g.kind === 'move') {
        const cur = rect.current?.getBounds()
        if (!cur) return
        const dy = e.latlng.lat - g.at.lat
        const dx = e.latlng.lng - g.at.lng
        g.at = e.latlng
        paint(L.latLngBounds([cur.getSouth() + dy, cur.getWest() + dx], [cur.getNorth() + dy, cur.getEast() + dx]))
      } else paint(L.latLngBounds(g.at, e.latlng))
    })
    const end = () => {
      if (!grab.current) return
      grab.current = null
      done()
    }
    m.on('mouseup', end)
    document.addEventListener('mouseup', end)
    // the layout of a dialog settles after the first paint
    const size = new ResizeObserver(() => m.invalidateSize())
    size.observe(el)
    return () => {
      size.disconnect()
      document.removeEventListener('mouseup', end)
      m.remove()
      map.current = null
      rect.current = null
      handles.current = []
    }
  }, [])

  // the mode: navigation by default; drawing keeps the map still and shows the handles of the rectangle
  useEffect(() => {
    const m = map.current
    if (!m) return
    drawing.current = draw && !readOnly
    if (drawing.current) {
      m.dragging.disable()
      m.getContainer().style.cursor = 'crosshair'
    } else {
      m.dragging.enable()
      m.getContainer().style.cursor = ''
    }
    if (rect.current) show.current(rect.current.getBounds())
  }, [draw, readOnly])

  // the rectangle follows the numbers
  useEffect(() => {
    if (!box) {
      rect.current?.remove()
      rect.current = null
      handles.current.forEach((h) => h.remove())
      handles.current = []
      return
    }
    show.current(bounds(box))
  }, [box])

  // the first view shows the area
  const first = useRef(true)
  useEffect(() => {
    if (first.current && box && map.current) {
      map.current.fitBounds(bounds(box), { maxZoom: 8, padding: [20, 20] })
      first.current = false
    }
  }, [box])

  return (
    <div className="grid gap-2" data-testid={testid ?? 'bbox-map'}>
      <div className="flex flex-wrap items-center gap-1">
        {!readOnly && (
          <Button type="button" size="sm" variant={draw ? 'default' : 'outline'} aria-pressed={draw} data-testid="bbox-tool-draw" onClick={() => setDraw((v) => !v)}>
            <Square className="size-4" /> {t('Draw area')}
          </Button>
        )}
        {!readOnly && box && (
          <Button type="button" size="sm" variant="ghost" data-testid="bbox-clear" onClick={() => onChange?.(null)}>
            <Trash2 className="size-4" /> {t('Clear area')}
          </Button>
        )}
      </div>
      <div ref={host} className="z-0 aspect-2/1 min-h-56 w-full overflow-hidden rounded-md border" role="application" aria-label={t('Map of the area')} data-testid="bbox-map-canvas" />
      <p className="text-xs text-muted-foreground">
        {readOnly || !draw ? t('Drag to move the map, wheel to zoom.') : t('Drag on the map to draw the area, drag the rectangle to move it or a corner to resize it.')}
      </p>
    </div>
  )
}
