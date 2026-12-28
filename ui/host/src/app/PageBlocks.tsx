// The pages a tenant composes with blocks (sign-in page, Home): a closed set of blocks and style tokens, drawn here for the page
// itself and for the preview of the editor. Text is plain text (never HTML); an address is https, mailto or a place of the app.
import { useContext } from 'react'
import { cn } from '@/lib/utils'
import { useApi } from './core.ts'
import { useLang } from './i18n.ts'
import { PagePreview } from './pagepreview.ts'

export type Align = 'left' | 'center'
export type Block =
  | { type: 'heading'; text: string; level: 1 | 2 | 3; align?: Align }
  | { type: 'text'; text: string; tone?: 'default' | 'muted' | 'accent'; align?: Align }
  | { type: 'button'; label: string; href: string; style?: 'primary' | 'outline'; align?: Align }
  | { type: 'cards'; items: { title: string; text: string; href?: string }[] }
  | { type: 'divider' }
  | { type: 'spacer'; size?: 's' | 'm' | 'l' }

export interface PageData {
  options: { background?: 'none' | 'soft' | 'accent' }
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

export function PageBlocks({ page, testid }: { page: PageData; testid?: string }) {
  const bg = BACKGROUND[page.options?.background ?? 'none'] ?? ''
  const accent = page.options?.background === 'accent'
  return (
    <div className={cn('grid gap-3', bg)} data-testid={testid}>
      {page.blocks.map((b, i) => {
        switch (b.type) {
          case 'heading': {
            const cls = cn('font-semibold', b.level === 1 ? 'text-3xl' : b.level === 2 ? 'text-2xl' : 'text-lg', alignOf(b.align))
            return b.level === 1 ? (
              <h2 key={i} className={cls}>
                {b.text}
              </h2>
            ) : b.level === 2 ? (
              <h3 key={i} className={cls}>
                {b.text}
              </h3>
            ) : (
              <h4 key={i} className={cls}>
                {b.text}
              </h4>
            )
          }
          case 'text':
            return (
              <p key={i} className={cn('whitespace-pre-wrap', alignOf(b.align), !accent && b.tone === 'muted' && 'text-muted-foreground', !accent && b.tone === 'accent' && 'font-medium text-primary-strong')}>
                {b.text}
              </p>
            )
          case 'button':
            return (
              <div key={i} className={cn('flex', alignOf(b.align))}>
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
              <div key={i} className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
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
            return <hr key={i} className="border-current/20" />
          case 'spacer':
            return <div key={i} aria-hidden="true" className={b.size === 'l' ? 'h-10' : b.size === 's' ? 'h-2' : 'h-5'} />
          default:
            return null
        }
      })}
    </div>
  )
}

/** The published page of a tenant for the language of the person (nothing when the tenant did not compose it). */
export function TenantPage({ slug, page }: { slug: string; page: 'login' | 'home' }) {
  const preview = useContext(PagePreview)
  const lang = useLang()
  const path = page === 'login' ? `/api/auth/tenants/${encodeURIComponent(slug)}/page/login?lang=${lang}` : `/api/t/${encodeURIComponent(slug)}/page/home?lang=${lang}`
  const q = useApi<{ page: PageData | null }>(['tenant-page', slug, page, lang], path)
  const p = preview !== undefined ? preview : q.data?.page
  if (!p || p.blocks.length === 0) return null
  return <PageBlocks page={p} testid={`tenant-page-${page}`} />
}
