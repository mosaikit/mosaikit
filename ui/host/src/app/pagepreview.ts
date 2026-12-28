import { createContext } from 'react'
import type { PageData } from './PageBlocks.tsx'

/** The editor shows the real pages with the draft in the place of the published page: `undefined` outside the preview, `null` for none. */
export const PagePreview = createContext<PageData | null | undefined>(undefined)
