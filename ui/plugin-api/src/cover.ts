// The default thumbnail of an item: the cover that the Home shows for an app (a colour per app, two circles, soft waves and
// the icon of the app in the middle), so a card without a picture looks the same in the Home and in the app.

const NS = 'http://www.w3.org/2000/svg'

function svg(attrs: Record<string, string>, ...kids: SVGElement[]): SVGElement {
  const s = document.createElementNS(NS, 'svg')
  for (const [k, v] of Object.entries(attrs)) s.setAttribute(k, v)
  s.append(...kids)
  return s
}

function path(d: string, attrs: Record<string, string> = {}): SVGElement {
  const p = document.createElementNS(NS, 'path')
  p.setAttribute('d', d)
  for (const [k, v] of Object.entries(attrs)) p.setAttribute(k, v)
  return p
}

/** The hue of an app, as the Home computes it from the id of the plugin. */
export function appHue(pluginId: string): number {
  let h = 0
  for (const ch of pluginId) h = (h * 31 + ch.charCodeAt(0)) % 360
  return h
}

/** The cover: `hue` from {@link appHue}, `icon` the paths of a 24×24 stroke icon (Lucide), `cls` extra classes (the size comes from them). */
export function appCover(hue: number, icon: string[], cls = ''): HTMLElement {
  const el = document.createElement('span')
  el.className = ('msk-cover ' + cls).trim()
  el.setAttribute('aria-hidden', 'true')
  el.style.setProperty('--hue', String(hue))
  const waves = svg(
    { class: 'msk-cover-waves', viewBox: '0 0 200 60', preserveAspectRatio: 'none' },
    ...[0, 1, 2, 3].map((i) => path(`M-5 ${15 + i * 12} C 50 ${i * 8}, 110 ${40 + i * 4}, 205 ${20 + i * 10}`, { fill: 'none', stroke: '#fff', 'stroke-width': '0.8' })),
  )
  const ico = svg({ class: 'msk-cover-icon', viewBox: '0 0 24 24', fill: 'none', stroke: 'currentColor', 'stroke-width': '2', 'stroke-linecap': 'round', 'stroke-linejoin': 'round' }, ...icon.map((d) => path(d)))
  el.append(waves, ico)
  return el
}

/** A description on at most three lines (`.msk-clamp3`): when it is cut, the pointer over it shows the whole text as a tooltip. */
export function clampedText(tag: 'p' | 'div', text: string, cls = ''): HTMLElement {
  const el = document.createElement(tag)
  el.className = ('msk-clamp3 ' + cls).trim()
  el.textContent = text
  el.addEventListener('pointerenter', () => {
    if (el.scrollHeight > el.clientHeight + 1) el.title = text
    else el.removeAttribute('title')
  })
  return el
}
