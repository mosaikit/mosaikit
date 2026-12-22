// Pure helpers of the area picker: the outline of the land from a TopoJSON file (Natural Earth 110m, public domain) as
// an SVG path in degrees (x = longitude, y = minus latitude), and the rectangle drawn on it.

export type Box = [number, number, number, number]

interface Topology {
  transform?: { scale: [number, number]; translate: [number, number] }
  arcs: number[][][]
  objects: Record<string, { geometries: { type: string; arcs: number[][] | number[][][] }[] }>
}

/** The land of a TopoJSON world file as one SVG path, in degrees (the y axis points down: minus the latitude). */
export function landPath(topo: Topology): string {
  const [sx, sy] = topo.transform?.scale ?? [1, 1]
  const [tx, ty] = topo.transform?.translate ?? [0, 0]
  const arcs = topo.arcs.map((a) => {
    let x = 0
    let y = 0
    return a.map(([dx, dy]) => {
      x += dx
      y += dy
      return [x * sx + tx, y * sy + ty] as [number, number]
    })
  })
  const ring = (idx: number[]): [number, number][] => {
    const pts: [number, number][] = []
    for (const i of idx) {
      const a = i >= 0 ? arcs[i] : [...arcs[~i]].reverse()
      pts.push(...(pts.length ? a.slice(1) : a))
    }
    return pts
  }
  const parts: string[] = []
  const draw = (rings: number[][]) => {
    for (const r of rings) {
      const p = ring(r)
      if (p.length > 2) parts.push('M' + p.map(([x, y]) => `${+x.toFixed(2)} ${+(-y).toFixed(2)}`).join('L') + 'Z')
    }
  }
  for (const obj of Object.values(topo.objects))
    for (const g of obj.geometries) {
      if (g.type === 'Polygon') draw(g.arcs as number[][])
      else if (g.type === 'MultiPolygon') for (const poly of g.arcs as number[][][]) draw(poly)
    }
  return parts.join('')
}

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v))
const round = (v: number) => Math.round(v * 1e4) / 1e4

/** The rectangle between two corners (longitude, latitude), as west, south, east, north, kept on the globe. */
export function boxOf(a: [number, number], b: [number, number]): Box {
  const lon = (v: number) => clamp(v, -180, 180)
  const lat = (v: number) => clamp(v, -90, 90)
  return [round(Math.min(lon(a[0]), lon(b[0]))), round(Math.min(lat(a[1]), lat(b[1]))), round(Math.max(lon(a[0]), lon(b[0]))), round(Math.max(lat(a[1]), lat(b[1])))]
}

/** A view of the map in degrees: the window (x, y downwards) and its size. */
export interface View {
  x: number
  y: number
  w: number
  h: number
}

export const WORLD: View = { x: -180, y: -90, w: 360, h: 180 }

/** Zooms by `factor` (>1 closer) around a point of the map, never beyond the whole world nor under half a degree. */
export function zoomView(v: View, factor: number, at: [number, number]): View {
  const w = clamp(v.w / factor, 0.5, WORLD.w)
  const h = w / 2
  const x = clamp(at[0] - ((at[0] - v.x) / v.w) * w, -180, 180 - w)
  const y = clamp(-at[1] - ((-at[1] - v.y) / v.h) * h, -90, 90 - h)
  return { x, y, w, h }
}

/** Moves the view by a step in degrees, kept on the globe. */
export function panView(v: View, dx: number, dy: number): View {
  return { ...v, x: clamp(v.x + dx, -180, 180 - v.w), y: clamp(v.y + dy, -90, 90 - v.h) }
}

/** The view that shows a box with some margin (the whole world when there is none). */
export function viewOfBox(b: Box | null): View {
  if (!b) return WORLD
  const w = clamp(Math.max((b[2] - b[0]) * 1.6, (b[3] - b[1]) * 3.2, 4), 4, 360)
  const h = w / 2
  return { x: clamp((b[0] + b[2]) / 2 - w / 2, -180, 180 - w), y: clamp(-((b[1] + b[3]) / 2) - h / 2, -90, 90 - h), w, h }
}
