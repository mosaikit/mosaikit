// The area of an item on a map: a Leaflet map with OpenStreetMap tiles, a tool to draw a rectangle and a hand to move the map;
// the numbers stay in the fields next to it.
import L from 'leaflet'
import 'leaflet/dist/leaflet.css'
import { Hand, Square, Trash2 } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { Button } from '@/components/ui/button'
import { t } from './i18n.ts'

/** west, south, east, north */
export type Box = [number, number, number, number]

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v))
const bounds = (b: Box): L.LatLngBoundsExpression => [
  [b[1], b[0]],
  [b[3], b[2]],
]

export default function BboxMap({ box, onChange, readOnly, testid }: { box: Box | null; onChange?: (b: Box | null) => void; readOnly?: boolean; testid?: string }) {
  const host = useRef<HTMLDivElement>(null)
  const map = useRef<L.Map | null>(null)
  const rect = useRef<L.Rectangle | null>(null)
  const [tool, setTool] = useState<'draw' | 'move'>(readOnly ? 'move' : 'draw')
  const toolRef = useRef(tool)
  const change = useRef(onChange)
  useEffect(() => {
    toolRef.current = tool
    change.current = onChange
  })

  // the map is made once
  useEffect(() => {
    const el = host.current
    if (!el) return
    const m = L.map(el, { worldCopyJump: true, minZoom: 1, zoomSnap: 0.5 }).setView([30, 10], 2)
    L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', {
      maxZoom: 18,
      attribution: '&copy; <a href="https://www.openstreetmap.org/copyright" target="_blank" rel="noreferrer">OpenStreetMap</a>',
    }).addTo(m)
    map.current = m
    let from: L.LatLng | null = null
    const style = { color: 'var(--primary, #5b5bd6)', weight: 2, fillOpacity: 0.2 }
    const set = (a: L.LatLng, b: L.LatLng) => {
      const bb = L.latLngBounds(a, b)
      if (rect.current) rect.current.setBounds(bb)
      else rect.current = L.rectangle(bb, style).addTo(m)
      return bb
    }
    m.on('mousedown', (e: L.LeafletMouseEvent) => {
      if (toolRef.current !== 'draw' || !change.current) return
      from = e.latlng
    })
    m.on('mousemove', (e: L.LeafletMouseEvent) => {
      if (from) set(from, e.latlng)
    })
    m.on('mouseup', (e: L.LeafletMouseEvent) => {
      if (!from) return
      const bb = set(from, e.latlng)
      from = null
      const b: Box = [clamp(bb.getWest(), -180, 180), clamp(bb.getSouth(), -90, 90), clamp(bb.getEast(), -180, 180), clamp(bb.getNorth(), -90, 90)]
      // a click without a drag draws nothing
      if (b[2] - b[0] > 0.001 && b[3] - b[1] > 0.001) change.current?.(b.map((v) => Math.round(v * 1e4) / 1e4) as Box)
    })
    // the layout of a dialog settles after the first paint
    const size = new ResizeObserver(() => m.invalidateSize())
    size.observe(el)
    return () => {
      size.disconnect()
      m.remove()
      map.current = null
      rect.current = null
    }
  }, [])

  // the tool: drawing keeps the map still
  useEffect(() => {
    const m = map.current
    if (!m) return
    if (tool === 'draw' && !readOnly) {
      m.dragging.disable()
      m.getContainer().style.cursor = 'crosshair'
    } else {
      m.dragging.enable()
      m.getContainer().style.cursor = ''
    }
  }, [tool, readOnly])

  // the rectangle follows the numbers
  useEffect(() => {
    const m = map.current
    if (!m) return
    if (!box) {
      rect.current?.remove()
      rect.current = null
      return
    }
    if (rect.current) rect.current.setBounds(bounds(box))
    else rect.current = L.rectangle(bounds(box), { color: 'var(--primary, #5b5bd6)', weight: 2, fillOpacity: 0.2 }).addTo(m)
    rect.current.getElement()?.setAttribute('data-testid', 'bbox-rect')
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
          <>
            <Button type="button" size="sm" variant={tool === 'draw' ? 'default' : 'outline'} aria-pressed={tool === 'draw'} data-testid="bbox-tool-draw" onClick={() => setTool('draw')}>
              <Square className="size-4" /> {t('Draw area')}
            </Button>
            <Button type="button" size="sm" variant={tool === 'move' ? 'default' : 'outline'} aria-pressed={tool === 'move'} data-testid="bbox-tool-move" onClick={() => setTool('move')}>
              <Hand className="size-4" /> {t('Move map')}
            </Button>
          </>
        )}
        {!readOnly && box && (
          <Button type="button" size="sm" variant="ghost" data-testid="bbox-clear" onClick={() => onChange?.(null)}>
            <Trash2 className="size-4" /> {t('Clear area')}
          </Button>
        )}
      </div>
      <div ref={host} className="z-0 aspect-2/1 min-h-56 w-full overflow-hidden rounded-md border" role="application" aria-label={t('Map of the area')} data-testid="bbox-map-canvas" />
      <p className="text-xs text-muted-foreground">{readOnly ? t('Drag to move the map, wheel to zoom.') : t('Choose "Draw area" and drag a rectangle on the map; the numbers below follow.')}</p>
    </div>
  )
}
