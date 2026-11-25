import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { render, screen, fireEvent, cleanup, within } from '@testing-library/react'
import { PromptsPane } from '../PromptsPane'
import * as tauri from '../../../lib/tauri'
import type { PromptDefinition } from '../../../lib/tauri'

vi.mock('../../../lib/tauri')

vi.mock('react-i18next', () => ({
  useTranslation: () => ({
    t: (key: string, options?: Record<string, unknown>) => {
      const translations: Record<string, string> = {
        'settings.prompts': 'Prompts',
        'settings.promptsDescription': 'Built-in prompts used for AI polish.',
        'settings.promptsEmpty': 'No prompts are available.',
        'settings.promptLoading': 'Loading prompts…',
        'settings.promptLoadFailed': 'Could not load prompts',
        'settings.promptRetry': 'Retry',
        'settings.promptDefault': 'Built-in default',
        'settings.promptUsingDefault': 'Using the built-in default',
        'settings.promptOverridden': 'Overridden',
        'settings.promptOverridePlaceholder': 'Leave empty to use the built-in default',
        'settings.promptReset': 'Reset to default',
        'settings.promptCategories.core': 'Core',
        'settings.promptCategories.operations': 'Operations',
        'settings.promptBlocks.base_prompt.title': 'Localized base prompt',
        'settings.promptBlocks.base_prompt.description': 'Localized base description',
      }
      if (key === 'settings.promptCharCount') {
        return `${options?.used} / ${options?.max} characters`
      }
      if (translations[key]) return translations[key]
      const fallback = options?.defaultValue
      return typeof fallback === 'string' ? fallback : key
    },
  }),
}))

const mockAppStore: {
  config: Record<string, unknown>
  updateConfig: ReturnType<typeof vi.fn>
} = {
  config: {},
  updateConfig: vi.fn(),
}

vi.mock('../../../stores/appStore', () => ({
  useAppStore: (selector: (state: typeof mockAppStore) => unknown) =>
    typeof selector === 'function' ? selector(mockAppStore) : mockAppStore,
}))

const definitionList: PromptDefinition[] = [
  {
    id: 'polish_base',
    title: 'Polish base',
    description: 'Base polishing rules',
    default_text: 'Fix grammar and keep meaning.',
    max_chars: 4000,
    category: 'polish',
  },
  {
    id: 'translate_base',
    title: 'Translate base',
    description: 'Translation rules',
    default_text: 'Translate naturally.',
    max_chars: 2000,
    category: 'translate',
  },
]

describe('PromptsPane', () => {
  beforeEach(() => {
    mockAppStore.config = { prompt_overrides: [] }
    mockAppStore.updateConfig = vi.fn()
    vi.mocked(tauri.getPromptDefinitions).mockResolvedValue(definitionList)
  })

  afterEach(() => {
    cleanup()
    vi.clearAllMocks()
  })

  it('renders every prompt block grouped by category', async () => {
    render(<PromptsPane />)

    const polishField = await screen.findByLabelText('Polish base')
    expect(polishField).toBeInTheDocument()
    expect(screen.getByLabelText('Translate base')).toBeInTheDocument()
    expect(screen.getByText('polish')).toBeInTheDocument()
    expect(screen.getByText('translate')).toBeInTheDocument()
    expect(screen.getByText('Base polishing rules')).toBeInTheDocument()
    expect(screen.getAllByText('Built-in default')).toHaveLength(2)
    expect(screen.getByText('0 / 4000 characters')).toBeInTheDocument()
  })

  it('shows the built-in default text in a collapsible section', async () => {
    render(<PromptsPane />)

    expect(await screen.findByLabelText('Polish base')).toBeInTheDocument()
    expect(screen.queryByText('Fix grammar and keep meaning.')).not.toBeInTheDocument()

    fireEvent.click(screen.getAllByRole('button', { name: /built-in default/i })[0])

    expect(screen.getByText('Fix grammar and keep meaning.')).toBeInTheDocument()
  })

  it('writes an override into the config when a block is edited', async () => {
    render(<PromptsPane />)

    const field = await screen.findByLabelText('Polish base')
    fireEvent.change(field, { target: { value: 'Keep it short.' } })

    expect(mockAppStore.updateConfig).toHaveBeenCalledWith({
      prompt_overrides: [{ id: 'polish_base', template: 'Keep it short.' }],
    })
  })

  it('marks overridden blocks and resets them back to the default', async () => {
    mockAppStore.config = { prompt_overrides: [{ id: 'polish_base', template: 'Keep it short.' }] }
    render(<PromptsPane />)

    const field = await screen.findByLabelText('Polish base')
    expect(field).toHaveValue('Keep it short.')
    expect(screen.getByText('Overridden')).toBeInTheDocument()

    const card = field.closest('div') as HTMLElement
    fireEvent.click(within(card).getByRole('button', { name: /reset to default/i }))

    expect(mockAppStore.updateConfig).toHaveBeenCalledWith({ prompt_overrides: [] })
  })

  it('keeps the reset action disabled for untouched blocks', async () => {
    render(<PromptsPane />)

    const field = await screen.findByLabelText('Translate base')
    const card = field.closest('div') as HTMLElement
    expect(within(card).getByRole('button', { name: /reset to default/i })).toBeDisabled()
  })

  it('prefers a localized title and description while falling back to backend text', async () => {
    vi.mocked(tauri.getPromptDefinitions).mockResolvedValue([
      {
        id: 'base_prompt',
        title: 'Backend base prompt',
        description: 'Backend base description',
        default_text: 'Base rules.',
        max_chars: 12000,
        category: 'core',
      },
      {
        id: 'unknown_block',
        title: 'Backend title',
        description: 'Backend description',
        default_text: 'Unknown rules.',
        max_chars: 100,
        category: 'operations',
      },
    ])

    render(<PromptsPane />)

    expect(await screen.findByLabelText('Localized base prompt')).toBeInTheDocument()
    expect(screen.getByText('Localized base description')).toBeInTheDocument()
    expect(screen.queryByText('Backend base prompt')).not.toBeInTheDocument()
    expect(screen.getByLabelText('Backend title')).toBeInTheDocument()
    expect(screen.getByText('Backend description')).toBeInTheDocument()
    expect(screen.getByText('Core')).toBeInTheDocument()
    expect(screen.getByText('Operations')).toBeInTheDocument()
    expect(screen.getByText('0 / 12000 characters')).toBeInTheDocument()
    expect(screen.getByText('0 / 100 characters')).toBeInTheDocument()
  })

  it('shows an error state without crashing when definitions fail to load', async () => {
    vi.mocked(tauri.getPromptDefinitions).mockRejectedValue(new Error('backend offline'))

    render(<PromptsPane />)

    expect(await screen.findByText(/Could not load prompts/)).toBeInTheDocument()
    expect(screen.getByText(/backend offline/)).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Retry' })).toBeInTheDocument()
    expect(screen.queryByLabelText('Polish base')).not.toBeInTheDocument()
  })
})
