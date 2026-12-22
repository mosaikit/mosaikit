import { describe, expect, it } from 'vitest'
import { boxOf, landPath, panView, viewOfBox, WORLD, zoomView } from './bboxmap.ts'

describe('area picker helpers', () => {
  it('draws the land of a topology, with the latitude upside down', () => {
    const topo = {
      transform: { scale: [1, 1] as [number, number], translate: [10, 20] as [number, number] },
      arcs: [[[0, 0], [2, 0], [0, 3], [-2, 0], [0, -3]]],
      objects: { c: { geometries: [{ type: 'Polygon', arcs: [[0]] }] } },
    }
    expect(landPath(topo)).toBe('M10 -20L12 -20L12 -23L10 -23L10 -20Z')
  })

  it('orders the corners and keeps the box on the globe', () => {
    expect(boxOf([12, 45], [6, 36])).toEqual([6, 36, 12, 45])
    expect(boxOf([-200, 100], [200, -100])).toEqual([-180, -90, 180, 90])
  })

  it('zooms around a point and stays inside the world', () => {
    const v = zoomView(WORLD, 2, [0, 0])
    expect(v.w).toBe(180)
    expect(zoomView(WORLD, 0.5, [0, 0])).toEqual(WORLD)
    const edge = zoomView(WORLD, 4, [-180, 90])
    expect([edge.x, edge.y]).toEqual([-180, -90])
    expect(panView(v, 1000, 1000).x).toBe(180 - v.w)
  })

  it('shows a box with a margin, the world without one', () => {
    expect(viewOfBox(null)).toEqual(WORLD)
    const v = viewOfBox([6, 36, 19, 47])
    expect(v.x).toBeLessThan(6)
    expect(v.x + v.w).toBeGreaterThan(19)
  })
})
