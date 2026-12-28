// The line between two panes of the page editor: dragged (or moved with the arrow keys) it sets the width of the pane beside it.
import { t } from './i18n.ts'

export function Splitter({ value, onChange, min, max, side, label }: { value: number; onChange: (w: number) => void; min: number; max: number; side: 'left' | 'right'; label: string }) {
  const clamp = (w: number) => Math.min(max, Math.max(min, Math.round(w)))
  // the pane on the left grows when the line goes right; the pane on the right grows when it goes left
  const sign = side === 'left' ? 1 : -1
  const start = (e: React.PointerEvent<HTMLDivElement>) => {
    e.preventDefault()
    const x0 = e.clientX
    const w0 = value
    const move = (m: PointerEvent) => onChange(clamp(w0 + sign * (m.clientX - x0)))
    const stop = () => {
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', stop)
    }
    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', stop)
  }
  return (
    <div
      role="separator"
      aria-orientation="vertical"
      aria-label={label}
      aria-valuenow={value}
      aria-valuemin={min}
      aria-valuemax={max}
      tabIndex={0}
      title={t('Drag to resize')}
      data-testid={`splitter-${side}`}
      onPointerDown={start}
      onKeyDown={(e) => {
        if (e.key === 'ArrowLeft') onChange(clamp(value - sign * 16))
        if (e.key === 'ArrowRight') onChange(clamp(value + sign * 16))
      }}
      className="group relative mx-0.5 w-1 shrink-0 cursor-col-resize touch-none rounded bg-transparent outline-none before:absolute before:inset-y-0 before:-left-1.5 before:w-4 before:content-[''] hover:bg-primary/60 focus-visible:bg-primary"
    />
  )
}
