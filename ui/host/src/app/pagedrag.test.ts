import { describe, expect, it } from 'vitest'
import { moveBlock } from './pagedrag.ts'

describe('moving a block to an insertion point', () => {
  it('moves it down and up, and leaves it when it would not move', () => {
    expect(moveBlock(['a', 'b', 'c', 'd'], 0, 3)).toEqual(['b', 'c', 'a', 'd'])
    expect(moveBlock(['a', 'b', 'c', 'd'], 0, 4)).toEqual(['b', 'c', 'd', 'a'])
    expect(moveBlock(['a', 'b', 'c', 'd'], 3, 1)).toEqual(['a', 'd', 'b', 'c'])
    expect(moveBlock(['a', 'b', 'c'], 1, 1)).toEqual(['a', 'b', 'c'])
    expect(moveBlock(['a', 'b', 'c'], 1, 2)).toEqual(['a', 'b', 'c'])
  })
})
