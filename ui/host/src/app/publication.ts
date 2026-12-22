// Review of publications on the Home: the shapes of the API, the summary (polled like the other counts)
// and the clear messages of its error codes.

import { useQuery } from '@tanstack/react-query'
import { api, ApiError, errText } from '../api.ts'
import { t } from './i18n.ts'

export interface PublicationSummary {
  review_on: boolean
  is_reviewer: boolean
  pending: number
  only_managers: boolean
  nobody: boolean
}

export type RequestState = 'requested' | 'approved' | 'refused' | 'withdrawn'

export interface PublicationRequest {
  id: string
  resource_id: string
  plugin_id: string
  plugin: string
  kind: string
  title: string
  requested_by: string
  requester: string
  request_type: 'publish' | 'change'
  state: RequestState
  reason: string | null
  decided_by: string | null
  decided_at: string | null
  created_at: string
}

export interface Reviewer {
  principal_type: 'user' | 'group'
  principal_id: string
  name: string
}

/** The summary of the review: the entry of the navigation, the badge and the warnings of the settings. */
export function usePublicationSummary(slug: string, enabled = true) {
  return useQuery({
    queryKey: ['publication-summary', slug],
    queryFn: () => api<PublicationSummary>('GET', `/api/t/${encodeURIComponent(slug)}/publication/summary`),
    enabled: enabled && !!slug,
    refetchInterval: 60_000,
    refetchOnWindowFocus: true,
    retry: false,
  })
}

/** A readable message for the errors of a decision. */
export function reviewError(e: unknown): string {
  if (e instanceof ApiError) {
    switch (e.code) {
      case 'not_a_reviewer':
        return t('You are not a reviewer of this tenant.')
      case 'own_request':
        return t('You cannot decide your own request: another reviewer must do it.')
      case 'already_decided':
        return t('This request was already decided or taken back.')
      case 'reason_required':
        return t('Write the reason.')
      case 'cannot_publish':
        return t('The item cannot be published yet: {why}', { why: e.message })
    }
  }
  return errText(e)
}
