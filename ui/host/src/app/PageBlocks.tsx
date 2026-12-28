// The pages a tenant composes with blocks (sign-in page, Home): a closed set of blocks and style tokens, drawn here for the page
// itself and for the preview of the editor. Text is plain text (never HTML); an address is https, mailto or a place of the app.
import { cn } from '@/lib/utils'

export type Align = 'left' | 'center'
export type Block =
  | { type: 'heading'; text: string; level: 1 | 2 | 3; align?: Align }
  | { type: 'text'; text: string; tone?: 'default' | 'muted' | 'accent'; align?: Align }
  | { type: 'button'; label: string; href: string; style?: 'primary' | 'outline'; align?: Align }
  | { type: 'cards'; items: { title: string; text: string; href?: string }[] }
  | { type: 'divider' }
  | { type: 'spacer'; size?: 's' | 'm' | 'l' }
  | { type: 'hero'; title: string; text: string; label: string; href: string; tone?: 'plain' | 'soft' | 'accent'; align?: Align }
  | { type: 'columns'; items: { title: string; text: string; label?: string; href?: string }[] }
  | { type: 'links'; title: string; items: { label: string; href: string }[] }
  | { type: 'note'; text: string; tone?: 'info' | 'success' | 'warning' }
  /** the part the product draws itself (the catalog of the Home, the form of the sign-in page), where the page puts it */
  | { type: 'slot'; slot: 'catalog' | 'form' }

/** The side panel of the sign-in page: texts, colours and whether the image of the band shows under them. */
export interface SidePanel {
  title?: string
  text?: string
  features?: string[]
  tone?: 'band' | 'accent' | 'soft' | 'plain'
  image?: 'show' | 'hide'
}

export interface PageData {
  options: { background?: 'none' | 'soft' | 'accent'; intro?: 'show' | 'hide'; panel?: SidePanel; /** the name of a page the tenant added (its pill) */ title?: string }
  blocks: Block[]
}

const BACKGROUND: Record<string, string> = {
  none: '',
  soft: 'rounded-xl bg-muted/70 p-5',
  accent: 'rounded-xl bg-primary p-5 text-primary-foreground [&_a]:text-inherit',
}

const external = (href: string) => !href.startsWith('#/')

function Link({ href, className, children }: { href: string; className?: string; children: React.ReactNode }) {
  return (
    <a href={href} className={className} {...(external(href) && !href.startsWith('mailto:') ? { target: '_blank', rel: 'noreferrer noopener' } : {})}>
      {children}
    </a>
  )
}

const alignOf = (a?: Align) => (a === 'center' ? 'text-center justify-center' : '')

const NOTE: Record<string, string> = {
  info: 'border-primary/40 bg-primary/10',
  success: 'border-emerald-500/50 bg-emerald-500/10',
  warning: 'border-amber-500/60 bg-amber-500/10',
}

export function PageBlocks({ page, testid, at = 0 }: { page: PageData; testid?: string; at?: number }) {
  const bg = BACKGROUND[page.options?.background ?? 'none'] ?? ''
  const accent = page.options?.background === 'accent'
  return (
    <div className={cn('grid gap-3', bg)} data-testid={testid}>
      {page.blocks.map((b, i) => {
        const place = { 'data-block': at + i }
        switch (b.type) {
          case 'heading': {
            const cls = cn('font-semibold', b.level === 1 ? 'text-3xl' : b.level === 2 ? 'text-2xl' : 'text-lg', alignOf(b.align))
            return b.level === 1 ? (
              <h2 key={i} {...place} className={cls}>
                {b.text}
              </h2>
            ) : b.level === 2 ? (
              <h3 key={i} {...place} className={cls}>
                {b.text}
              </h3>
            ) : (
              <h4 key={i} {...place} className={cls}>
                {b.text}
              </h4>
            )
          }
          case 'text':
            return (
              <p key={i} {...place} className={cn('whitespace-pre-wrap', alignOf(b.align), !accent && b.tone === 'muted' && 'text-muted-foreground', !accent && b.tone === 'accent' && 'font-medium text-primary-strong')}>
                {b.text}
              </p>
            )
          case 'button':
            return (
              <div key={i} {...place} className={cn('flex', alignOf(b.align))}>
                <Link
                  href={b.href}
                  className={cn(
                    'inline-flex items-center rounded-md px-4 py-2 text-sm font-medium',
                    b.style === 'outline' ? 'border border-current' : accent ? 'bg-background text-foreground' : 'bg-primary text-primary-foreground hover:opacity-90',
                  )}
                >
                  {b.label}
                </Link>
              </div>
            )
          case 'cards':
            return (
              <div key={i} {...place} className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                {b.items.map((c, j) => (
                  <div key={j} className={cn('grid content-start gap-1 rounded-lg border p-3', accent ? 'border-current/30' : 'bg-card text-card-foreground')}>
                    <b>{c.title}</b>
                    {c.text && <span className="text-sm opacity-80">{c.text}</span>}
                    {c.href && (
                      <Link href={c.href} className="mt-1 text-sm font-medium underline underline-offset-4">
                        →
                      </Link>
                    )}
                  </div>
                ))}
              </div>
            )
          case 'divider':
            return <hr key={i} {...place} className="border-current/20" />
          case 'spacer':
            return <div key={i} {...place} aria-hidden="true" className={b.size === 'l' ? 'h-10' : b.size === 's' ? 'h-2' : 'h-5'} />
          case 'hero':
            return (
              <div key={i} {...place} className={cn('grid gap-2 rounded-xl p-6', alignOf(b.align), b.tone === 'accent' ? 'bg-primary text-primary-foreground [&_a]:text-inherit' : b.tone === 'plain' ? '' : 'bg-muted/70')}>
                {b.title && <h3 className="text-2xl font-semibold">{b.title}</h3>}
                {b.text && <p className="whitespace-pre-wrap opacity-90">{b.text}</p>}
                {b.label && b.href && (
                  <div className={cn('mt-2 flex', alignOf(b.align))}>
                    <Link href={b.href} className={cn('inline-flex items-center rounded-md px-4 py-2 text-sm font-medium', b.tone === 'accent' ? 'bg-background text-foreground' : 'bg-primary text-primary-foreground hover:opacity-90')}>
                      {b.label}
                    </Link>
                  </div>
                )}
              </div>
            )
          case 'columns':
            return (
              <div key={i} {...place} className={cn('grid gap-4', b.items.length >= 3 ? 'sm:grid-cols-3' : b.items.length === 2 ? 'sm:grid-cols-2' : '')}>
                {b.items.map((c, j) => (
                  <div key={j} className="grid content-start gap-1">
                    {c.title && <b>{c.title}</b>}
                    {c.text && <span className="whitespace-pre-wrap text-sm opacity-80">{c.text}</span>}
                    {c.label && c.href && (
                      <Link href={c.href} className="mt-1 text-sm font-medium underline underline-offset-4">
                        {c.label}
                      </Link>
                    )}
                  </div>
                ))}
              </div>
            )
          case 'links':
            return (
              <div key={i} {...place} className="grid gap-1">
                {b.title && <b>{b.title}</b>}
                <ul className="grid gap-1 text-sm">
                  {b.items.map((l, j) => (
                    <li key={j}>
                      <Link href={l.href} className="font-medium underline underline-offset-4">
                        {l.label}
                      </Link>
                    </li>
                  ))}
                </ul>
              </div>
            )
          case 'note':
            return (
              <p key={i} {...place} role="note" className={cn('whitespace-pre-wrap rounded-lg border-l-4 px-3 py-2 text-sm', NOTE[b.tone ?? 'info'])}>
                {b.text}
              </p>
            )
          default:
            return null
        }
      })}
    </div>
  )
}

/** A run of the blocks of the page (above or below the part of the product); nothing when it is empty. */
export function PageRun({ page, at, testid }: { page: PageData; at: number; testid: string }) {
  return page.blocks.length === 0 ? null : <PageBlocks page={page} at={at} testid={testid} />
}
