import { useEffect, useRef, useState, type ReactNode } from 'react'
import { Loader2 } from 'lucide-react'
import { toast } from 'sonner'
import { api, enc } from '../api.ts'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Switch } from '@/components/ui/switch'
import { ASSISTANT_PLUGIN } from '../bridge.ts'
import type { PluginTenant } from '../types.ts'
import { useAction, useApi } from './core.ts'
import { t } from './i18n.ts'
import { ErrorBox, Loading, SaveBar } from './kit.tsx'

interface AssistantSettings {
  configured: boolean
  provider: string
  base_url: string | null
  model: string
  has_key: boolean
  enabled: boolean
  allow_byok: boolean
  hourly_limit: number
  user_models: string[]
}

interface ModelInfo {
  id: string
  label: string
}

interface Draft {
  provider: string
  base_url: string
  model: string
  api_key: string
  clear_key: boolean
  enabled: boolean
  allow_byok: boolean
  hourly_limit: string
  user_models: string[]
}

/** A model name to suggest, by provider. */
const EXAMPLE_MODEL: Record<string, string> = { anthropic: 'claude-sonnet-5-5', openai: 'gpt-4.1', openai_compatible: 'llama3.1' }

const PROVIDERS: { id: string; label: string; hint: string }[] = [
  { id: 'anthropic', label: 'Anthropic (Claude)', hint: '' },
  { id: 'openai', label: 'OpenAI', hint: '' },
  { id: 'openai_compatible', label: 'OpenAI-compatible (Ollama, vLLM, LM Studio, Azure, Mistral, Groq…)', hint: 'http://localhost:11434/v1' },
]

function draftOf(s: AssistantSettings): Draft {
  return {
    provider: s.provider,
    base_url: s.base_url ?? '',
    model: s.model,
    api_key: '',
    clear_key: false,
    enabled: s.configured ? s.enabled : true,
    allow_byok: s.allow_byok,
    hourly_limit: String(s.hourly_limit),
    user_models: s.user_models ?? [],
  }
}

/** The same address as the server keeps it (trimmed, no closing slash). */
const addr = (u: string) => u.trim().replace(/\/+$/, '')

/**
 * Whether the models can be asked with these values. The key that is saved counts only for the saved provider and address: the
 * server never sends it anywhere else.
 */
function canAsk(x: Draft, saved: AssistantSettings): boolean {
  if (!x.provider || x.provider === 'fake') return false
  if (x.provider === 'openai_compatible') return /^https?:\/\/\S+$/.test(addr(x.base_url))
  const sameServer = x.provider === saved.provider && addr(x.base_url) === addr(saved.base_url ?? '')
  return !!x.api_key.trim() || (saved.has_key && !x.clear_key && sameServer)
}

/** System › AI assistant: the provider, the key and the limits of the platform (the Administrator). */
export function PlatformAssistantPanel() {
  const q = useApi<AssistantSettings>(['admin-assistant'], '/api/admin/assistant')
  const [d, setD] = useState<Draft | null>(null)
  // the models the provider offers, asked with the values on the page (saved or not)
  const [offered, setOffered] = useState<ModelInfo[] | null>(null)
  const [loading, setLoading] = useState(false)
  const [loadError, setLoadError] = useState('')
  const [filter, setFilter] = useState('')
  // the last values asked, so that leaving a field without changing it does not ask again
  const asked = useRef('')
  const loadModels = async (x: Draft, force = false) => {
    const sig = JSON.stringify([x.provider, addr(x.base_url), x.api_key, x.clear_key])
    if (!force && sig === asked.current) return
    asked.current = sig
    setLoading(true)
    setLoadError('')
    try {
      setOffered(
        await api<ModelInfo[]>('POST', '/api/admin/assistant/models', {
          provider: x.provider,
          base_url: addr(x.base_url) || null,
          // absent: the saved key (the server uses it only for the saved address); empty: none
          ...(x.clear_key ? { api_key: '' } : x.api_key ? { api_key: x.api_key } : {}),
        }),
      )
    } catch (e) {
      setOffered(null)
      setLoadError(e instanceof Error ? e.message : String(e))
    }
    setLoading(false)
  }
  const save = useAction(
    (x: Draft) =>
      api('PUT', '/api/admin/assistant', {
        provider: x.provider,
        base_url: x.base_url.trim() || null,
        model: x.model.trim(),
        // absent: keep the key; empty: remove it
        ...(x.clear_key ? { api_key: '' } : x.api_key ? { api_key: x.api_key } : {}),
        enabled: x.enabled,
        allow_byok: x.allow_byok,
        hourly_limit: Number(x.hourly_limit) || 60,
        user_models: x.user_models,
      }),
    { ok: t('Assistant settings saved'), invalidate: [['admin-assistant'], ['assistant-status']] },
  )
  // the provider is saved: its models are asked at once, so the default is chosen from a list
  const ready = !!q.data?.configured
  useEffect(() => {
    if (ready && q.data && canAsk(draftOf(q.data), q.data)) void loadModels(draftOf(q.data))
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ready, q.data?.provider, q.data?.base_url])
  if (q.isLoading) return <Loading />
  if (q.error) return <ErrorBox error={q.error} />
  const saved = draftOf(q.data!)
  const cur = d ?? saved
  const dirty = !!d && JSON.stringify(d) !== JSON.stringify(saved)
  const set = (p: Partial<Draft>) => setD({ ...cur, ...p })
  const needsAddress = cur.provider === 'openai_compatible'
  const askable = canAsk(cur, q.data!)
  // what is missing, said before the server has to refuse it
  const problem = !cur.provider
    ? t('Choose the provider.')
    : needsAddress && !cur.base_url.trim()
      ? t('Write the address of the server (for example {name}).', { name: 'http://localhost:11434/v1' })
      : !cur.model.trim()
        ? t('Choose the default model: load the list, or write its name (for example {name}).', { name: EXAMPLE_MODEL[cur.provider] ?? 'llama3.1' })
        : ''
  // the failure of the models is told next to the address (or the key, when the provider has no address)
  const showsAddress = needsAddress || !!cur.base_url
  const error = loadError && (
    <span role="alert" className="grid gap-0.5 text-xs font-medium text-destructive" data-testid="assistant-models-error">
      <span>{loadError}</span>
      {needsAddress && !/\/v1$/.test(addr(cur.base_url)) && (
        <span className="font-normal text-muted-foreground">{t('For OpenAI-compatible servers such as Ollama the address usually ends in /v1.')}</span>
      )}
    </span>
  )
  const loadButton = (
    <Button type="button" variant="outline" size="sm" onClick={() => void loadModels(cur, true)} disabled={loading || !askable} data-testid="assistant-load-models">
      {loading && <Loader2 className="animate-spin" />}
      {t('Load the models')}
    </Button>
  )
  // the default is one of the rows; the model written by hand (or saved, but not offered any more) is a row too
  const rows = offered ? [...(offered.some((m) => m.id === cur.model) || !cur.model ? [] : [{ id: cur.model, label: cur.model }]), ...offered] : []
  return (
    <div className="grid gap-6" data-testid="assistant-admin">
      <Card>
        <CardHeader>
          <CardTitle>{t('AI assistant')}</CardTitle>
          <CardDescription>
            {t('The language model behind the assistant and the MCP server. The key is stored encrypted and is never shown again. Every tenant uses it unless a Tenant Manager brings a key of their own (when you allow it below).')}
          </CardDescription>
        </CardHeader>
        <CardContent className="grid gap-4 sm:max-w-xl">
          <PluginNotice />
          <div className="flex items-center justify-between gap-4">
            <Label htmlFor="as-enabled" className="text-sm font-semibold">{t('Assistant on')}</Label>
            <Switch id="as-enabled" checked={cur.enabled} onCheckedChange={(v) => set({ enabled: v })} />
          </div>
          <div className="grid gap-1.5">
            <Label className="text-sm font-semibold">{t('Provider')}</Label>
            <Select
              value={cur.provider}
              // an OpenAI-compatible server starts with the address of a local Ollama, so the field is never an empty-looking one
              onValueChange={(v) => {
                const x = { ...cur, provider: v, base_url: v === 'openai_compatible' && !cur.base_url.trim() ? 'http://localhost:11434/v1' : cur.base_url }
                setD(x)
                setOffered(null)
                setLoadError('')
                // Anthropic and OpenAI have no address: with a key at hand the list comes at once
                if (v !== 'openai_compatible' && canAsk(x, q.data!)) void loadModels(x)
              }}
            >
              <SelectTrigger aria-label={t('Provider')}>
                <SelectValue placeholder={t('Choose the provider')} />
              </SelectTrigger>
              <SelectContent>
                {PROVIDERS.map((p) => (
                  <SelectItem key={p.id} value={p.id}>{p.label}</SelectItem>
                ))}
                {q.data!.provider === 'fake' && <SelectItem value="fake">{t('Test provider (no model)')}</SelectItem>}
              </SelectContent>
            </Select>
          </div>
          {showsAddress && (
            <div className="grid gap-1.5">
              <Label htmlFor="as-url" className="text-sm font-semibold">{t('Address of the server')}</Label>
              <div className="flex items-center gap-2">
                <Input
                  id="as-url"
                  value={cur.base_url}
                  aria-invalid={!!loadError || undefined}
                  onChange={(e) => {
                    set({ base_url: e.target.value })
                    setLoadError('')
                  }}
                  // the address is typed: the models of the server come without saving
                  onBlur={() => canAsk(cur, q.data!) && void loadModels(cur)}
                  onKeyDown={(e) => e.key === 'Enter' && canAsk(cur, q.data!) && void loadModels(cur, true)}
                />
                {loadButton}
              </div>
              {error}
              <span className="text-xs text-muted-foreground">{t('Only the Administrator sets an address. Leave it empty for Anthropic and OpenAI.')}</span>
            </div>
          )}
          <div className="grid gap-1.5">
            <Label htmlFor="as-key" className="text-sm font-semibold">{t('Key')}</Label>
            <div className="flex items-center gap-2">
              <Input
                id="as-key"
                type="password"
                autoComplete="off"
                value={cur.api_key}
                placeholder={q.data!.has_key && !cur.clear_key ? t('A key is saved: write another to replace it') : t('No key (a local server may not need one)')}
                onChange={(e) => {
                  set({ api_key: e.target.value, clear_key: false })
                  setLoadError('')
                }}
                onBlur={() => canAsk(cur, q.data!) && void loadModels(cur)}
              />
              {!showsAddress && loadButton}
            </div>
            {!showsAddress && error}
            {q.data!.has_key && (
              <label className="flex items-center gap-2 text-xs text-muted-foreground">
                <Switch checked={cur.clear_key} onCheckedChange={(v) => set({ clear_key: v, api_key: '' })} aria-label={t('Remove the saved key')} />
                {t('Remove the saved key')}
              </label>
            )}
          </div>
          <div className="grid gap-2 rounded-lg border p-3" data-testid="assistant-models">
            <div>
              <Label className="text-sm font-semibold">{t('Models people may choose')}</Label>
              <p className="text-xs text-muted-foreground">{t('Choose the default one (used when a person has not chosen another) and tick the others people may use. Tenant Managers may use every model of the provider.')}</p>
            </div>
            {rows.length > 0 ? (
              <>
                <div className="flex items-center gap-2">
                  <Input value={filter} onChange={(e) => setFilter(e.target.value)} placeholder={t('Filter the models')} aria-label={t('Filter the models')} className="h-8" />
                  <Button type="button" variant="ghost" size="sm" onClick={() => set({ user_models: rows.map((m) => m.id).filter((id) => id !== cur.model) })}>{t('All')}</Button>
                  <Button type="button" variant="ghost" size="sm" onClick={() => set({ user_models: [] })}>{t('None')}</Button>
                </div>
                <div className="grid grid-cols-[auto_auto_1fr] items-center gap-x-3 gap-y-1 text-sm">
                  <span className="text-xs text-muted-foreground">{t('Default')}</span>
                  <span className="text-xs text-muted-foreground">{t('Allowed')}</span>
                  <span />
                  <div className="col-span-3 grid max-h-56 grid-cols-subgrid gap-y-1 overflow-auto">
                    {rows
                      .filter((m) => !filter.trim() || m.id.toLowerCase().includes(filter.toLowerCase()) || m.label.toLowerCase().includes(filter.toLowerCase()))
                      .map((m) => (
                        <div key={m.id} className="col-span-3 grid grid-cols-subgrid items-center" data-testid="assistant-model-row">
                          <input
                            type="radio"
                            name="as-default"
                            checked={m.id === cur.model}
                            aria-label={`${t('Default')}: ${m.label}`}
                            onChange={() => set({ model: m.id, user_models: cur.user_models.filter((x) => x !== m.id) })}
                          />
                          <input
                            type="checkbox"
                            // the default is always allowed
                            checked={m.id === cur.model || cur.user_models.includes(m.id)}
                            disabled={m.id === cur.model}
                            aria-label={`${t('Allowed')}: ${m.label}`}
                            onChange={(e) => set({ user_models: e.target.checked ? [...cur.user_models, m.id] : cur.user_models.filter((x) => x !== m.id) })}
                          />
                          <span className="min-w-0 truncate">
                            {m.label}
                            {m.label !== m.id && <span className="ml-2 text-xs text-muted-foreground">{m.id}</span>}
                          </span>
                        </div>
                      ))}
                  </div>
                </div>
              </>
            ) : (
              // the provider could not be asked (yet): the default is written by hand, the list comes when it can
              <div className="grid gap-1.5">
                <Label htmlFor="as-model" className="text-xs text-muted-foreground">
                  {askable ? t('The list is not loaded: write the name of the default model.') : t('Fill in the provider, the address and the key: the list of the models comes here.')}
                </Label>
                <Input
                  id="as-model"
                  value={cur.model}
                  placeholder={t('e.g. {name}', { name: EXAMPLE_MODEL[cur.provider] ?? 'llama3.1' })}
                  aria-label={t('Default model')}
                  aria-invalid={!cur.model.trim() || undefined}
                  aria-describedby={problem ? 'as-problem' : undefined}
                  onChange={(e) => set({ model: e.target.value })}
                />
                {!offered && cur.user_models.length > 0 && (
                  <p className="text-xs text-muted-foreground">{t('{n} models allowed', { n: String(cur.user_models.length) })}</p>
                )}
              </div>
            )}
            {problem && (
              <span id="as-problem" role="alert" className="text-xs font-medium text-destructive">
                {problem}
              </span>
            )}
          </div>
          <div className="grid gap-1.5">
            <Label htmlFor="as-limit" className="text-sm font-semibold">{t('Requests per person per hour')}</Label>
            <Input id="as-limit" inputMode="numeric" value={cur.hourly_limit} onChange={(e) => set({ hourly_limit: e.target.value.replace(/\D/g, '') })} className="w-32" />
          </div>
          <div className="flex items-center justify-between gap-4">
            <div>
              <Label htmlFor="as-byok" className="text-sm font-semibold">{t('Tenants may bring their own key')}</Label>
              <p className="text-xs text-muted-foreground">{t('A Tenant Manager can then choose Anthropic or OpenAI with their own key; the cost and the data go to that account.')}</p>
            </div>
            <Switch id="as-byok" checked={cur.allow_byok} onCheckedChange={(v) => set({ allow_byok: v })} />
          </div>
        </CardContent>
      </Card>
      <SaveBar dirty={dirty} busy={save.isPending} onSave={() => (problem ? toast.error(problem) : save.mutate(cur, { onSuccess: () => setD(null) }))} onCancel={() => setD(null)} />
    </div>
  )
}

/**
 * The icon of the assistant is in a tenant only when the plugin is on there and a provider is set. Whoever sets the provider is
 * told how many tenants have the plugin on, or that no tenant has it.
 */
function PluginNotice() {
  const plugins = useApi<{ id: string }[]>(['admin-plugins'], '/api/admin/plugins')
  const installed = !!plugins.data?.some((p) => p.id === ASSISTANT_PLUGIN)
  const tenants = useApi<{ tenants: PluginTenant[] }>(['plugin-tenants', ASSISTANT_PLUGIN], installed ? `/api/admin/plugins/${enc(ASSISTANT_PLUGIN)}/tenants` : null)
  if (!plugins.data) return null
  if (!installed) {
    return <Notice>{t('The plugin “AI assistant” is not installed: without it the assistant has no icon in any tenant. Install it in System › Plugins.')}</Notice>
  }
  if (!tenants.data) return null
  const list = tenants.data.tenants
  const on = list.filter((x) => x.on).length
  if (on === 0) {
    return <Notice>{t('The plugin “AI assistant” is off in every tenant: the assistant has no icon until it is made available and turned on in System › Plugins and by each Tenant Manager.')}</Notice>
  }
  return (
    <p className="text-xs text-muted-foreground" data-testid="assistant-plugin-on">
      {t('The plugin “AI assistant” is on in {n} of {m} tenants: only there the assistant has its icon.', { n: String(on), m: String(list.length) })}
    </p>
  )
}

function Notice({ children }: { children: ReactNode }) {
  return (
    <p role="status" className="rounded-lg border border-amber-500/40 bg-amber-500/10 p-3 text-sm" data-testid="assistant-plugin-notice">
      {children}
    </p>
  )
}
