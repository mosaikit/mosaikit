import { afterEach, describe, expect, it } from 'vitest'
import { handleHashLinkClick } from './hashlinks.ts'

// the shell at /app/ with a base at the root: the sign-in "browse public items" link and the Home button
function click(href: string, init: MouseEventInit = {}, target?: string) {
  const a = document.createElement('a')
  a.setAttribute('href', href)
  if (target) a.target = target
  a.textContent = 'x'
  document.body.append(a)
  const loc = { hash: '#/login/dev' } as Location
  const ev = new MouseEvent('click', { bubbles: true, cancelable: true, button: 0, ...init })
  Object.defineProperty(ev, 'target', { value: a })
  handleHashLinkClick(ev, loc)
  return { ev, loc, a }
}

afterEach(() => {
  document.body.innerHTML = ''
  document.head.innerHTML = ''
})

describe('hash links under a base href', () => {
  it('a plain click sets the hash of the current page (public link on the sign-in page)', () => {
    const base = document.createElement('base')
    base.href = 'http://host/'
    document.head.append(base)
    const { ev, loc } = click('#/t/dev')
    expect(ev.defaultPrevented).toBe(true)
    expect(loc.hash).toBe('#/t/dev')
  })

  it('the Home button of the sidebar and the admin link too', () => {
    expect(click('#/t/dev').loc.hash).toBe('#/t/dev')
    expect(click('#/admin').loc.hash).toBe('#/admin')
  })

  it('leaves new tab, modified clicks, targets and other links alone', () => {
    for (const r of [click('#/t/dev', { ctrlKey: true }), click('#/t/dev', { button: 1 }), click('#/t/dev', {}, '_blank'), click('/x'), click('#')]) {
      expect(r.ev.defaultPrevented).toBe(false)
      expect(r.loc.hash).toBe('#/login/dev')
    }
  })
})
