import { Plus, Trash2 } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { t } from './i18n.ts'
import type { MosaikitRole, RoleRow } from './roleMapLists.ts'

/** A table "value of the token → role in Mosaikit", rows added and removed. */
export function RoleMap({ rows, onChange, error, id }: { rows: RoleRow[]; onChange: (rows: RoleRow[]) => void; error?: string; id: string }) {
  const set = (i: number, p: Partial<RoleRow>) => onChange(rows.map((r, j) => (j === i ? { ...r, ...p } : r)))
  return (
    <div className="grid gap-2" role="group" aria-label={t('Roles of the provider')}>
      {rows.length > 0 && (
        <div className="grid grid-cols-[1fr_11rem_auto] items-center gap-2 text-xs text-muted-foreground">
          <span>{t('Value in the token')}</span>
          <span>{t('Role in Mosaikit')}</span>
          <span className="w-9" />
        </div>
      )}
      {rows.map((r, i) => (
        <div key={i} className="grid grid-cols-[1fr_11rem_auto] items-center gap-2">
          <Input
            id={i === 0 ? `${id}-first` : undefined}
            name={i === 0 ? 'role_map' : undefined}
            className="font-mono"
            aria-label={t('Value in the token')}
            aria-invalid={(error && !r.value.trim()) || undefined}
            placeholder="ROLE_BACKOFFICE"
            value={r.value}
            onChange={(e) => set(i, { value: e.target.value })}
          />
          <Select value={r.role} onValueChange={(v) => set(i, { role: v as MosaikitRole })}>
            <SelectTrigger aria-label={t('Role in Mosaikit')}>
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="tenant_manager">{t('Tenant Manager')}</SelectItem>
              <SelectItem value="user">{t('User')}</SelectItem>
            </SelectContent>
          </Select>
          <Button type="button" variant="ghost" size="icon" aria-label={t('Remove the row')} onClick={() => onChange(rows.filter((_, j) => j !== i))}>
            <Trash2 />
          </Button>
        </div>
      ))}
      <div>
        <Button type="button" variant="outline" size="sm" onClick={() => onChange([...rows, { value: '', role: rows.length ? 'user' : 'tenant_manager' }])}>
          <Plus /> {t('Add a role')}
        </Button>
      </div>
      {error ? (
        <p id={`${id}-error`} role="alert" className="text-xs text-destructive">
          {error}
        </p>
      ) : (
        <p className="text-xs text-muted-foreground">{t('With a Tenant Manager value, a person is a Tenant Manager. If there are User rows, only people with one of those values can sign in; with none, everybody else signs in as a User.')}</p>
      )}
    </div>
  )
}
