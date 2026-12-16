// The shell must also run on a page served over plain HTTP from a name that is not localhost, where the browser
// leaves out `crypto.randomUUID`, `navigator.clipboard` and `crypto.subtle`. This keeps the calls out of the code.
import { readdirSync, readFileSync, statSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((n) => {
    const p = join(dir, n)
    if (n === 'node_modules' || n === 'dist') return []
    return statSync(p).isDirectory() ? sources(p) : /\.(ts|tsx)$/.test(n) && !/\.test\./.test(n) ? [p] : []
  })
}

describe('secure-context only APIs', () => {
  const roots = [join(__dirname), join(__dirname, '../../plugin-api/src')]
  const files = roots.flatMap(sources).filter((f) => !/[\\/](uuid|clipboard)\.ts$/.test(f))

  it.each([
    ['crypto.randomUUID', /\.randomUUID\s*\(/],
    ['navigator.clipboard', /navigator\.clipboard/],
    ['crypto.subtle', /crypto\.subtle/],
    ['serviceWorker', /serviceWorker/],
  ])('no direct use of %s', (_name, re) => {
    const bad = files.filter((f) => re.test(readFileSync(f, 'utf8')))
    expect(bad).toEqual([])
  })
})
