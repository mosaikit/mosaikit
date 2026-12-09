/** The roles of the identity provider mapped to the roles of Mosaikit. The server keeps two lists (the values
 *  that make a Tenant Manager, the values that make a User): the table is another way to write them. */
export type MosaikitRole = 'tenant_manager' | 'user'
export interface RoleRow {
  value: string
  role: MosaikitRole
}

/** The table from the two lists of the server. */
export function rowsOf(managers: string[], users: string[]): RoleRow[] {
  return [...managers.map((value) => ({ value, role: 'tenant_manager' as const })), ...users.map((value) => ({ value, role: 'user' as const }))]
}

/** The two lists of the server from the table (empty values left out, each value once). */
export function listsOf(rows: RoleRow[]): { manager_groups: string[]; user_groups: string[] } {
  const seen = new Set<string>()
  const out = { manager_groups: [] as string[], user_groups: [] as string[] }
  for (const r of rows) {
    const v = r.value.trim()
    if (!v || seen.has(`${r.role}:${v}`)) continue
    seen.add(`${r.role}:${v}`)
    ;(r.role === 'tenant_manager' ? out.manager_groups : out.user_groups).push(v)
  }
  return out
}
