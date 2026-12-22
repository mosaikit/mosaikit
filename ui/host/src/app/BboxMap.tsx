// The area of an item on a map: the land of the world (an outline kept with the shell: no outside map server), a tool to
// draw a rectangle and a hand to move the map; the numbers stay in the fields next to it.
import { Hand, Maximize, Minus, Plus, Square, Trash2 } from 'lucide-react'
import { useEffect, useRef, useState, type PointerEvent as RPointerEvent } from 'react'
import { Button } from '@/components/ui/button'
import { boxOf, landPath, panView, viewOfBox, WORLD, zoomView, type Box, type View } from './bboxmap.ts'
import { t } from './i18n.ts'

let land: Promise<string> | null = null
/** The outline of the land, read once (`world-110m.json` next to the shell). */
function loadLand(): Promise<string> {
  land ??= fetch(new URL('world-110m.json', document.baseURI))
    .then((r) => (r.ok ? r.json() : Promise.reject(new Error('map'))))
    .then(landPath)
    .catch(() => '')
  return land
}

export default function BboxMap({ box, onChange, readOnly, testid }: { box: Box | null; onChange?: (b: Box | null) => void; readOnly?: boolean; testid?: string }) {
  const svg = useRef<SVGSVGElement>(null)
  const [path, setPath] = useState('')
  const [view, setView] = useState<View>(() => viewOfBox(box))
  const [tool, setTool] = useState<'draw' | 'move'>(readOnly ? 'move' : 'draw')
  const [drag, setDrag] = useState<{ from: [number, number]; to: [number, number] } | null>(null)
  const [pan, setPan] = useState<[number, number] | null>(null)

  useEffect(() => {
    let live = true
    void loadLand().then((p) => live && setPath(p))
    return () => {
      live = false
    }
  }, [])

  /** longitude and latitude of a pointer position */
  const at = (e: { clientX: number; clientY: number }): [number, number] => {
    const el = svg.current
    const m = el?.getScreenCTM()
    if (!el || !m) return [0, 0]
    const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(m.inverse())
    return [p.x, -p.y]
  }

  function down(e: RPointerEvent<SVGSVGElement>) {
    e.currentTarget.setPointerCapture(e.pointerId)
    if (tool === 'draw' && !readOnly) setDrag({ from: at(e), to: at(e) })
    else setPan(at(e))
  }
  function move(e: RPointerEvent<SVGSVGElement>) {
    if (drag) setDrag({ ...drag, to: at(e) })
    else if (pan) {
      const now = at(e)
      setView((v) => panView(v, pan[0] - now[0], now[1] - pan[1]))
    }
  }
  function up(e: RPointerEvent<SVGSVGElement>) {
    if (drag) {
      const b = boxOf(drag.from, at(e))
      // a click without a drag draws nothing
      if (b[2] - b[0] > 0.01 && b[3] - b[1] > 0.01) onChange?.(b)
      setDrag(null)
    }
    setPan(null)
  }
  const zoom = (f: number, p?: [number, number]) => setView((v) => zoomView(v, f, p ?? [v.x + v.w / 2, -(v.y + v.h / 2)]))

  const shown: Box | null = drag ? boxOf(drag.from, drag.to) : box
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
        <Button type="button" size="icon" variant="outline" aria-label={t('Zoom in')} onClick={() => zoom(2)}>
          <Plus className="size-4" />
        </Button>
        <Button type="button" size="icon" variant="outline" aria-label={t('Zoom out')} onClick={() => zoom(0.5)}>
          <Minus className="size-4" />
        </Button>
        <Button type="button" size="icon" variant="outline" aria-label={t('Show the whole world')} onClick={() => setView(WORLD)}>
          <Maximize className="size-4" />
        </Button>
        {!readOnly && box && (
          <Button type="button" size="sm" variant="ghost" data-testid="bbox-clear" onClick={() => onChange?.(null)}>
            <Trash2 className="size-4" /> {t('Clear area')}
          </Button>
        )}
      </div>
      <svg
        ref={svg}
        viewBox={`${view.x} ${view.y} ${view.w} ${view.h}`}
        className="aspect-2/1 w-full touch-none select-none rounded-md border bg-muted/40"
        style={{ cursor: tool === 'draw' && !readOnly ? 'crosshair' : pan ? 'grabbing' : 'grab' }}
        role="img"
        aria-label={t('Map of the area')}
        data-testid="bbox-map-svg"
        onPointerDown={down}
        onPointerMove={move}
        onPointerUp={up}
        onWheel={(e) => zoom(e.deltaY < 0 ? 1.5 : 1 / 1.5, at(e))}
      >
        <path d={path} className="fill-card stroke-muted-foreground" strokeWidth={0.5} vectorEffect="non-scaling-stroke" fillRule="evenodd" />
        {shown && (
          <rect x={shown[0]} y={-shown[3]} width={shown[2] - shown[0]} height={shown[3] - shown[1]} className="fill-primary/20 stroke-primary" strokeWidth={2} vectorEffect="non-scaling-stroke" data-testid="bbox-rect" />
        )}
      </svg>
      <p className="text-xs text-muted-foreground">{readOnly ? t('Drag to move the map, wheel to zoom.') : t('Choose "Draw area" and drag a rectangle on the map; the numbers below follow.')}</p>
    </div>
  )
}
