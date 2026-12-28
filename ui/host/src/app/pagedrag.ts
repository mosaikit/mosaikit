// What is being dragged in the page editor: a component of the palette (a new block) or a block of the page (to move it). The browser
// does not let a page read the data of a drag while it is over a target, so the thing dragged is kept here.
import type { Block } from './PageBlocks.tsx'

export type Drag = { kind: 'new'; type: Exclude<Block['type'], 'slot'> } | { kind: 'move'; index: number }

let current: Drag | null = null

export const startDrag = (e: React.DragEvent, d: Drag) => {
  current = d
  e.dataTransfer.effectAllowed = 'copyMove'
  e.dataTransfer.setData('text/plain', d.kind === 'new' ? d.type : String(d.index))
}
export const endDrag = () => {
  current = null
}
export const dragging = (): Drag | null => current

/** The block moved to the place `to` (an insertion point: 0 is before the first block, `length` after the last). */
export function moveBlock<T>(blocks: T[], from: number, to: number): T[] {
  const out = [...blocks]
  const [b] = out.splice(from, 1)
  if (b === undefined) return blocks
  out.splice(to > from ? to - 1 : to, 0, b)
  return out
}
