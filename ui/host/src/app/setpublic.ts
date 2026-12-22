import { toast } from 'sonner'
import { api, errText } from '../api.ts'
import { t } from './i18n.ts'

const enc = encodeURIComponent

/** Puts an item on the Home or takes it off; `refresh` reloads the lists. */
export async function setPublic(slug: string, id: string, on: boolean, refresh: () => void) {
  try {
    const r = await api<{ inside?: number; status?: 'published' | 'requested' }>(on ? 'PUT' : 'DELETE', `/api/t/${enc(slug)}/resources/${id}/public`)
    toast.success(on ? (r?.status === 'requested' ? t('Asked for review') : r?.inside ? t('Published on the home, with the {n} items inside it', { n: r.inside }) : t('Published on the home')) : t('Removed from the home'))
    refresh()
  } catch (e) {
    toast.error(errText(e))
  }
}
