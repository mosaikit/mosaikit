// The badge with the state of a request to publish.

import { Badge } from '@/components/ui/badge'
import { t } from './i18n.ts'
import type { RequestState } from './publication.ts'

export function StateBadge({ state }: { state: RequestState }) {
  const map: Record<RequestState, [string, string]> = {
    requested: [t('Requested'), 'bg-warn/10 text-warn'],
    approved: [t('Approved'), 'bg-ok/10 text-ok'],
    refused: [t('Refused'), 'bg-destructive/10 text-destructive dark:text-red-300'],
    withdrawn: [t('Taken back'), ''],
  }
  const [label, cls] = map[state]
  return (
    <Badge variant="secondary" className={`font-normal ${cls}`} data-testid="review-state">
      {label}
    </Badge>
  )
}
