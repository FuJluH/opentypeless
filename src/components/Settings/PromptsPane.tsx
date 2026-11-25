import { memo, useEffect, useMemo, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { AlertCircle, ChevronDown, Loader2, RotateCcw } from 'lucide-react'
import { useAppStore } from '../../stores/appStore'
import type { PromptOverride } from '../../stores/appStore'
import { getPromptDefinitions } from '../../lib/tauri'
import type { PromptDefinition } from '../../lib/tauri'

interface PromptGroup {
  category: string
  items: PromptDefinition[]
  overriddenCount: number
}

interface PromptBlockProps {
  definition: PromptDefinition
  value: string
  overridden: boolean
  expanded: boolean
  onToggleDefault: (id: string) => void
  onChange: (id: string, template: string) => void
  onReset: (id: string) => void
}

const PromptBlock = memo(function PromptBlock({
  definition,
  value,
  overridden,
  expanded,
  onToggleDefault,
  onChange,
  onReset,
}: PromptBlockProps) {
  const { t } = useTranslation()
  const title = t(`settings.promptBlocks.${definition.id}.title`, {
    defaultValue: definition.title || definition.id,
  })
  const description = t(`settings.promptBlocks.${definition.id}.description`, {
    defaultValue: definition.description,
  })

  return (
    <div className="border border-border rounded-[8px] p-3">
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <span className="text-[13px] font-medium text-text-primary">{title}</span>
            {overridden && (
              <span className="text-[10px] text-accent bg-accent/10 px-1.5 py-0.5 rounded-full flex-none">
                {t('settings.promptOverridden')}
              </span>
            )}
          </div>
          {description && (
            <p className="text-[11px] text-text-tertiary mt-0.5 leading-relaxed">
              {description}
            </p>
          )}
        </div>
        <button
          type="button"
          onClick={() => onReset(definition.id)}
          disabled={!overridden}
          className="flex flex-none items-center gap-1 text-[12px] text-text-tertiary bg-transparent border-none cursor-pointer hover:text-text-primary disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
        >
          <RotateCcw size={12} />
          {t('settings.promptReset')}
        </button>
      </div>

      <textarea
        value={value}
        aria-label={title}
        maxLength={definition.max_chars}
        rows={4}
        onChange={(event) => onChange(definition.id, event.target.value)}
        placeholder={t('settings.promptOverridePlaceholder')}
        className="mt-2 w-full resize-y px-3 py-2.5 bg-bg-secondary border border-border rounded-[10px] text-[13px] text-text-primary outline-none focus:border-border-focus transition-colors"
      />

      <div className="mt-1.5 flex items-center justify-between gap-2">
        <span className="text-[11px] text-text-tertiary">
          {t('settings.promptCharCount', { used: value.length, max: definition.max_chars })}
        </span>
        {!overridden && (
          <span className="text-[11px] text-text-tertiary">{t('settings.promptUsingDefault')}</span>
        )}
      </div>

      <button
        type="button"
        aria-expanded={expanded}
        onClick={() => onToggleDefault(definition.id)}
        className="mt-2 flex w-full items-center justify-between rounded-[8px] border border-border bg-bg-secondary/40 px-2.5 py-1.5 text-left text-[12px] text-text-secondary transition-colors hover:border-border-focus"
      >
        <span>{t('settings.promptDefault')}</span>
        <ChevronDown
          size={13}
          className={`flex-none text-text-tertiary transition-transform ${expanded ? 'rotate-180' : ''}`}
        />
      </button>

      {expanded && (
        <pre className="mt-2 max-h-[200px] overflow-y-auto whitespace-pre-wrap rounded-[8px] bg-bg-secondary px-3 py-2 text-[12px] leading-relaxed text-text-primary">
          {definition.default_text}
        </pre>
      )}
    </div>
  )
})

interface PromptSectionProps {
  group: PromptGroup
  templateById: Map<string, string>
  expandedDefaults: Record<string, boolean>
  expanded: boolean
  onToggleSection: (category: string) => void
  onToggleDefault: (id: string) => void
  onChange: (id: string, template: string) => void
  onReset: (id: string) => void
}

const PromptSection = memo(function PromptSection({
  group,
  templateById,
  expandedDefaults,
  expanded,
  onToggleSection,
  onToggleDefault,
  onChange,
  onReset,
}: PromptSectionProps) {
  const { t } = useTranslation()
  const panelId = `prompt-section-${group.category}`
  const categoryLabel = t(`settings.promptCategories.${group.category}`, {
    defaultValue: group.category,
  })
  const blockCountLabel = t('settings.promptCategoryBlockCount', {
    total: group.items.length,
    defaultValue: '{{total}} blocks',
  })
  const overriddenLabel = t('settings.promptCategoryOverriddenCount', {
    total: group.overriddenCount,
    defaultValue: '{{total}} overridden',
  })

  return (
    <section className="space-y-2">
      <h3>
        <button
          type="button"
          aria-expanded={expanded}
          aria-controls={panelId}
          onClick={() => onToggleSection(group.category)}
          className="flex w-full cursor-pointer items-center justify-between gap-3 rounded-[8px] border border-border bg-bg-secondary/40 px-3 py-2 text-left transition-colors hover:border-border-focus"
        >
          <span className="flex min-w-0 items-center gap-2">
            <ChevronDown
              size={13}
              className={`flex-none text-text-tertiary transition-transform ${expanded ? 'rotate-180' : ''}`}
            />
            <span className="truncate text-[12px] font-medium text-text-secondary">
              {categoryLabel}
            </span>
          </span>
          <span className="flex flex-none items-center gap-2 text-[11px] text-text-tertiary">
            <span>{blockCountLabel}</span>
            {group.overriddenCount > 0 && (
              <span className="rounded-full bg-accent/10 px-1.5 py-0.5 text-accent">
                {overriddenLabel}
              </span>
            )}
          </span>
        </button>
      </h3>
      <div id={panelId} hidden={!expanded} className="space-y-2">
        {group.items.map((definition) => (
          <PromptBlock
            key={definition.id}
            definition={definition}
            value={templateById.get(definition.id) ?? ''}
            overridden={templateById.has(definition.id)}
            expanded={Boolean(expandedDefaults[definition.id])}
            onToggleDefault={onToggleDefault}
            onChange={onChange}
            onReset={onReset}
          />
        ))}
      </div>
    </section>
  )
})

export function PromptsPane() {
  const { t } = useTranslation()
  const config = useAppStore((s) => s.config)
  const updateConfig = useAppStore((s) => s.updateConfig)
  const [definitions, setDefinitions] = useState<PromptDefinition[] | null>(null)
  const [loadError, setLoadError] = useState<string | null>(null)
  const [attempt, setAttempt] = useState(0)
  const [expandedDefaults, setExpandedDefaults] = useState<Record<string, boolean>>({})
  const [expandedSections, setExpandedSections] = useState<Record<string, boolean>>({})

  const overrides = useMemo<PromptOverride[]>(
    () => (Array.isArray(config.prompt_overrides) ? config.prompt_overrides : []),
    [config.prompt_overrides],
  )
  const overridesRef = useRef(overrides)
  overridesRef.current = overrides

  useEffect(() => {
    let cancelled = false
    setDefinitions(null)
    setLoadError(null)
    getPromptDefinitions()
      .then((items) => {
        if (cancelled) return
        setDefinitions(Array.isArray(items) ? items : [])
      })
      .catch((error) => {
        if (cancelled) return
        setDefinitions([])
        setLoadError(error instanceof Error ? error.message : String(error))
      })
    return () => {
      cancelled = true
    }
  }, [attempt])

  const templateById = useMemo(() => {
    const map = new Map<string, string>()
    for (const override of overrides) map.set(override.id, override.template)
    return map
  }, [overrides])

  const groups = useMemo<PromptGroup[]>(() => {
    const result: PromptGroup[] = []
    const groupByCategory = new Map<string, PromptGroup>()
    for (const definition of definitions ?? []) {
      let group = groupByCategory.get(definition.category)
      if (!group) {
        group = { category: definition.category, items: [], overriddenCount: 0 }
        groupByCategory.set(definition.category, group)
        result.push(group)
      }
      group.items.push(definition)
      if (templateById.has(definition.id)) group.overriddenCount += 1
    }
    return result
  }, [definitions, templateById])

  const applyOverride = (id: string, template: string) => {
    const current = overridesRef.current
    const next = template.trim()
      ? current.some((override) => override.id === id)
        ? current.map((override) => (override.id === id ? { id, template } : override))
        : [...current, { id, template }]
      : current.filter((override) => override.id !== id)
    updateConfig({ prompt_overrides: next })
  }

  const resetOverride = (id: string) => {
    updateConfig({
      prompt_overrides: overridesRef.current.filter((override) => override.id !== id),
    })
  }

  const toggleDefault = (id: string) => {
    setExpandedDefaults((current) => ({ ...current, [id]: !current[id] }))
  }

  const toggleSection = (category: string) => {
    setExpandedSections((current) => ({ ...current, [category]: current[category] === false }))
  }

  if (definitions === null && !loadError) {
    return (
      <div className="flex items-center gap-2 text-[13px] text-text-tertiary">
        <Loader2 size={14} className="animate-spin" />
        {t('settings.promptLoading')}
      </div>
    )
  }

  if (loadError) {
    return (
      <div className="border border-error/20 bg-error/10 rounded-[10px] px-3 py-3">
        <div className="flex items-start gap-1.5 text-[12px] text-error">
          <AlertCircle size={13} className="mt-[1px] flex-none" />
          <span>
            {t('settings.promptLoadFailed')}
            {`: ${loadError}`}
          </span>
        </div>
        <button
          type="button"
          onClick={() => setAttempt((value) => value + 1)}
          className="mt-2 px-3 py-1.5 rounded-[8px] border border-border bg-bg-primary text-[12px] text-text-primary cursor-pointer hover:border-border-focus transition-colors"
        >
          {t('settings.promptRetry')}
        </button>
      </div>
    )
  }

  if (groups.length === 0) {
    return <p className="text-[13px] text-text-tertiary">{t('settings.promptsEmpty')}</p>
  }

  return (
    <div className="space-y-5">
      <p className="text-[12px] text-text-secondary leading-relaxed">
        {t('settings.promptsDescription')}
      </p>
      {groups.map((group) => (
        <PromptSection
          key={group.category}
          group={group}
          templateById={templateById}
          expandedDefaults={expandedDefaults}
          expanded={expandedSections[group.category] !== false}
          onToggleSection={toggleSection}
          onToggleDefault={toggleDefault}
          onChange={applyOverride}
          onReset={resetOverride}
        />
      ))}
    </div>
  )
}
