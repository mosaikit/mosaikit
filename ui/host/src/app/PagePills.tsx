// The pills above the Home and above every page a tenant added: the first leads to the Home of the product, then one per page. Nothing
// shows while the tenant has added no page. The pill of the page one is on is marked.
import { cn } from '@/lib/utils'
import { t } from './i18n.ts'
import { to } from './router.ts'
import { useTenantPageList } from './tenantpage.ts'

export default function PagePills({ slug, current }: { slug: string; current: 'home' | string }) {
  const pages = useTenantPageList(slug)
  if (pages.length === 0) return null
  const items = [{ id: 'home', title: t('Home'), href: to.tenant(slug) }, ...pages.map((p) => ({ id: p.id, title: p.title, href: to.page(slug, p.id) }))]
  return (
    <nav aria-label={t('Pages')} className="flex flex-wrap gap-2" data-testid="page-pills">
      {items.map((p) => (
        <a
          key={p.id}
          href={p.href}
          data-testid={`pill-${p.id}`}
          aria-current={p.id === current ? 'page' : undefined}
          className={cn(
            'rounded-full border px-3.5 py-1 text-sm font-medium transition-colors focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none',
            p.id === current ? 'border-primary bg-primary text-primary-foreground' : 'bg-card text-foreground hover:bg-accent',
          )}
        >
          {p.title}
        </a>
      ))}
    </nav>
  )
}
