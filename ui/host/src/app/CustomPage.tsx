// A page the tenant added (Tenant settings › Identity and appearance › Pages), open to everybody like the Home: the pills on top, the
// blocks under them. In the editor the draft is drawn in its place (`PagePreview`).
import type { Session } from '../types.ts'
import { t } from './i18n.ts'
import { Empty, FillPage } from './kit.tsx'
import { PageRun } from './PageBlocks.tsx'
import PagePills from './PagePills.tsx'
import { useTenantPage } from './tenantpage.ts'

export default function CustomPage({ slug, id }: { session?: Session; slug: string; id: string }) {
  const pg = useTenantPage(slug, id)
  return (
    <FillPage>
      <div className="grid gap-4 overflow-y-auto px-6 pt-6 pb-6 max-[620px]:px-4" data-testid="custom-page">
        <PagePills slug={slug} current={id} />
        {pg.loading ? null : pg.found ? (
          <>
            <h1 className="sr-only">{pg.title}</h1>
            <PageRun page={pg.before} at={0} testid="tenant-page-custom" />
          </>
        ) : (
          <Empty title={t('This page does not exist')}>{t('It may have been taken down. Go back to the Home.')}</Empty>
        )}
      </div>
    </FillPage>
  )
}
