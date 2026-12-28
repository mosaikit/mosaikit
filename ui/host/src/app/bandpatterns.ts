// Ready-made patterns for the image under the top bar. Each one is drawn on a canvas as a transparent PNG with light shapes of low
// opacity, so it sits over any colour of the bar and the texts of the bar stay readable (the server darkens or refuses an image
// that would not). The same drawing gives the thumbnail and the PNG that is uploaded.
import { t } from './i18n.ts'

export const BAND_W = 1920
export const BAND_H = 100

export interface BandPattern {
  id: string
  name: () => string
  draw: (c: CanvasRenderingContext2D, w: number, h: number) => void
}

/** The same numbers every time for the same seed. */
function rng(seed: number) {
  let v = seed
  return () => {
    v = (v * 9301 + 49297) % 233280
    return v / 233280
  }
}

const white = (a: number) => `rgba(255,255,255,${a})`

export const BAND_PATTERNS: BandPattern[] = [
  {
    id: 'mosaic',
    name: () => t('Mosaic'),
    draw: (c, w, h) => {
      const r = rng(5)
      const s = 34
      for (let x = 0; x < w; x += s + 6) {
        const fade = x / w
        for (let y = 4; y < h - 4; y += s + 6) {
          const a = r()
          if (a < 0.35 * (0.3 + fade)) continue
          c.fillStyle = a > 0.9 ? 'rgba(240,178,58,0.35)' : white(0.04 + a * 0.12 * (0.3 + fade))
          c.beginPath()
          c.roundRect(x, y, s, s, 6)
          c.fill()
        }
      }
    },
  },
  {
    id: 'waves',
    name: () => t('Waves'),
    draw: (c, w, h) => {
      c.lineWidth = 2
      for (let k = 0; k < 4; k++) {
        c.strokeStyle = white(0.06 + k * 0.03)
        c.beginPath()
        for (let x = 0; x <= w; x += 8) {
          const y = h / 2 + Math.sin(x / (120 + k * 40) + k) * (14 + k * 5) + (k - 1.5) * 9
          if (x === 0) c.moveTo(x, y)
          else c.lineTo(x, y)
        }
        c.stroke()
      }
    },
  },
  {
    id: 'dots',
    name: () => t('Dots'),
    draw: (c, w, h) => {
      for (let x = 10; x < w; x += 20) {
        for (let y = 10; y < h; y += 20) {
          c.fillStyle = white(0.05 + (x / w) * 0.2)
          c.beginPath()
          c.arc(x, y, 2.2, 0, Math.PI * 2)
          c.fill()
        }
      }
    },
  },
  {
    id: 'diagonal',
    name: () => t('Diagonal'),
    draw: (c, w, h) => {
      c.lineWidth = 1.5
      for (let x = -h; x < w; x += 16) {
        c.strokeStyle = white(0.04 + (x / w) * 0.08)
        c.beginPath()
        c.moveTo(x, h)
        c.lineTo(x + h, 0)
        c.stroke()
      }
    },
  },
  {
    id: 'glow',
    name: () => t('Glow'),
    draw: (c, w, h) => {
      for (const [x, a] of [[w * 0.86, 0.22], [w * 0.55, 0.1], [w * 0.15, 0.07]] as const) {
        const g = c.createRadialGradient(x, h / 2, 0, x, h / 2, w * 0.18)
        g.addColorStop(0, white(a))
        g.addColorStop(1, white(0))
        c.fillStyle = g
        c.fillRect(0, 0, w, h)
      }
    },
  },
  {
    id: 'bars',
    name: () => t('Bars'),
    draw: (c, w, h) => {
      const r = rng(11)
      for (let x = 0; x < w; x += 14) {
        const bar = (0.15 + r() * 0.6) * h * (0.4 + (x / w) * 0.8)
        c.fillStyle = white(0.05 + (x / w) * 0.1)
        c.fillRect(x, h - Math.min(h, bar), 8, Math.min(h, bar))
      }
    },
  },
]

/** The pattern drawn on a canvas of the size of the band. */
export function renderPattern(p: BandPattern, w = BAND_W, h = BAND_H): HTMLCanvasElement {
  const canvas = document.createElement('canvas')
  canvas.width = w
  canvas.height = h
  const c = canvas.getContext('2d')
  if (c) p.draw(c, w, h)
  return canvas
}

/** The PNG to upload. */
export function patternBlob(p: BandPattern): Promise<Blob> {
  return new Promise((ok, no) => renderPattern(p).toBlob((b) => (b ? ok(b) : no(new Error('png'))), 'image/png'))
}
