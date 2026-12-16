// Restricted access (docs/shell-scope-plan.md): who sees one app only, or one item of it, without the sidebar.
// A table of assignments, saved with the setting `access.scopes` (Settings › Navigation of the tenant).

import { Plus, Trash2 } from 'lucide-react'
import type { Group, Member, ResourceRow } from '../types.ts'
import { Button } from '@/components/ui/button'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { useApi } from './core.ts'
import { t } from './i18n.ts'
import { Empty } from './kit.tsx'
import { newUuid } from '../uuid.ts'

const enc = encodeURIComponent

export interface ScopeAssignment {
  id: string
  subject: { kind: 'user' | 'group'; id: string }
  app: string
  resource?: string
  level?: 'read' | 'write'
}

export interface ScopeApp {
  id: string
  label: string
}

const WHOLE = '__app__'

function Pick({ label, value, onChange, options, className }: { label: string; value: string; onChange: (v: string) => void; options: [string, string][]; className?: string }) {
  return (
    <Select value={value} onValueChange={onChange}>
      <SelectTrigger aria-label={label} className={className ?? 'w-48'}>
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        {options.map(([v, text]) => (
          <SelectItem key={v} value={v}>
            {text}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  )
}

function ItemPick({ slug, app, value, onChange }: { slug: string; app: string; value?: string; onChange: (v: string | undefined) => void }) {
  const items = useApi<ResourceRow[]>(['scope-items', slug, app], `/api/t/${enc(slug)}/manage/resources?plugin=${enc(app)}`)
  const rows = items.data ?? []
  return (
    <Pick
      label={t('Item')}
      value={value ?? WHOLE}
      onChange={(v) => onChange(v === WHOLE ? undefined : v)}
      options={[[WHOLE, t('The whole app')], ...rows.map((r): [string, string] => [r.id, r.title || r.kind])]}
      className="w-56"
    />
  )
}

type Option = [string, string]

export default function ScopesEditor({ slug, value, apps, onChange }: { slug: string; value: ScopeAssignment[]; apps: ScopeApp[]; onChange: (v: ScopeAssignment[]) => void }) {
  const members = useApi<Member[]>(['scope-members', slug], `/api/t/${enc(slug)}/manage/members`)
  const groups = useApi<Group[]>(['scope-groups', slug], `/api/t/${enc(slug)}/manage/groups`)
  const everyone: Option[] = [
    ...(members.data ?? []).filter((m) => m.role === 'user' && m.membership === 'active').map((m): Option => [`user:${m.user_id}`, m.display_name || m.username]),
    ...(groups.data ?? []).map((g): Option => [`group:${g.id}`, g.builtin === 'all' ? t('All members') : g.name]),
  ]
  const key = (a: ScopeAssignment) => `${a.subject.kind}:${a.subject.id}`
  // one assignment for each person or group: the ones already used by the other rows are not offered
  const subjects = (a: ScopeAssignment): Option[] => everyone.filter(([v]) => v === key(a) || !value.some((x) => key(x) === v))
  const free = everyone.find(([v]) => !value.some((x) => key(x) === v))
  const add = () => {
    if (!free || !apps.length) return
    const [kind, id] = free[0].split(':') as ['user' | 'group', string]
    onChange([...value, { id: `a${newUuid().slice(0, 8)}`, subject: { kind, id }, app: apps[0].id }])
  }
  const patch = (id: string, p: Partial<ScopeAssignment>) => onChange(value.map((a) => (a.id === id ? { ...a, ...p } : a)))
  const addButton = (
    <Button type="button" size="sm" onClick={add} disabled={!free || !apps.length} data-testid="scope-add">
      <Plus />
      {t('Add access')}
    </Button>
  )
  if (!value.length)
    return (
      <Empty art="people" title={t('Everybody sees the whole tenant')} compact actions={addButton}>
        {t('Limit a person or a group to one app, or to one item of an app, without the sidebar.')}
      </Empty>
    )
  return (
    <div className="grid gap-3" data-testid="scopes">
      <ul className="grid gap-2">
        {value.map((a) => (
          <li key={a.id} data-testid="scope-row" className="flex flex-wrap items-center gap-2 rounded-md border p-2">
            <Pick
              label={t('Person or group')}
              value={key(a)}
              options={subjects(a)}
              onChange={(v) => {
                const [kind, id] = v.split(':') as ['user' | 'group', string]
                patch(a.id, { subject: { kind, id } })
              }}
            />
            <span className="text-sm text-muted-foreground">{t('sees only')}</span>
            <Pick label={t('App')} value={a.app} options={apps.map((p): Option => [p.id, p.label])} onChange={(v) => patch(a.id, { app: v, resource: undefined, level: undefined })} />
            <ItemPick slug={slug} app={a.app} value={a.resource} onChange={(r) => patch(a.id, { resource: r, level: r ? (a.level ?? 'read') : undefined })} />
            {a.resource && (
              <Pick
                label={t('What they may do')}
                value={a.level ?? 'read'}
                options={[
                  ['read', t('Read')],
                  ['write', t('Read and edit')],
                ]}
                onChange={(v) => patch(a.id, { level: v as 'read' | 'write' })}
                className="w-40"
              />
            )}
            <Button type="button" variant="ghost" size="icon" aria-label={t('Remove')} onClick={() => onChange(value.filter((x) => x.id !== a.id))}>
              <Trash2 />
            </Button>
          </li>
        ))}
      </ul>
      <div>{addButton}</div>
    </div>
  )
}
