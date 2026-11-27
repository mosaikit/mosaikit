// Your changes to the generated pages, by entity name. `mosaikit-plugin gen` never rewrites this file.
// Every option of `mountCrud` is allowed (columns, cell, editor, detail, bar, reader, empty...): what you give here wins
// over what the model generated.
//
//   export const overrides: Record<string, Partial<CrudOptions>> = {
//     task: { columns: ['title', 'status'] },
//   }

import type { CrudOptions } from '@mosaikit/plugin-api'

export const overrides: Record<string, Partial<CrudOptions>> = {}
