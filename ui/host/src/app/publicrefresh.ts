import { useQueryClient } from '@tanstack/react-query'

/** Refreshes what shows the publication: the Home catalog and the Tenant Manager's list. */
export function usePublicRefresh(slug: string) {
  const qc = useQueryClient()
  return () => {
    void qc.invalidateQueries({ queryKey: ['catalog', slug] })
    void qc.invalidateQueries({ queryKey: ['public-items', slug] })
  }
}
