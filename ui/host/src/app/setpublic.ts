import { toast } from 'sonner'
import { ApiError, api, errText } from '../api.ts'
import { t } from './i18n.ts'
import { go, to } from './router.ts'

const enc = encodeURIComponent

/** Where the app says the person completes an item that cannot be published (`data.link` of the refusal), if it is well formed. */
function refusalLink(data: unknown): { plugin: string; label: string; route: string } | null {
  const l = (data as { link?: Record<string, unknown> } | null | undefined)?.link
  if (!l || typeof l.plugin !== 'string' || typeof l.label !== 'string' || typeof l.route !== 'string') return null
  return { plugin: l.plugin, label: l.label, route: l.route }
}

/** Puts an item on the Home or takes it off; `refresh` reloads the lists. */
export async function setPublic(slug: string, id: string, on: boolean, refresh: () => void) {
  try {
    const r = await api<{ inside?: number; status?: 'published' | 'requested' }>(on ? 'PUT' : 'DELETE', `/api/t/${enc(slug)}/resources/${id}/public`)
    toast.success(on ? (r?.status === 'requested' ? t('Asked for review') : r?.inside ? t('Published on the home, with the {n} items inside it', { n: r.inside }) : t('Published on the home')) : t('Removed from the home'))
    refresh()
  } catch (e) {
    if (e instanceof ApiError && e.code === 'cannot_publish') {
      // the reasons stay as the app wrote them; the sentence around them is translated
      const why = e.message.replace(/^the item cannot be published:\s*/i, '')
      const link = refusalLink(e.data)
      toast.error(t('The item cannot be published yet: {why}', { why }), link ? { action: { label: link.label, onClick: () => go(to.plugin(slug, link.plugin, link.route)) } } : undefined)
      return
    }
    toast.error(errText(e))
  }
}
