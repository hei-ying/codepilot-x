import { defineStore } from 'pinia'
import { ref, computed } from 'vue'

export interface ModelConfig {
  id: string
  name: string
  provider: string
  apiKey?: string
  baseUrl?: string
  enabled: boolean
  default?: boolean
}

export interface AppSettings {
  theme: 'dark' | 'light' | 'system'
  fontSize: 'small' | 'medium' | 'large'
  codeTheme: string
  autoSave: boolean
  notifications: boolean
  enterToSend: boolean
  streamResponse: boolean
}

export const useSettingsStore = defineStore('settings', () => {
  // State
  const settings = ref<AppSettings>({
    theme: 'dark',
    fontSize: 'medium',
    codeTheme: 'github-dark',
    autoSave: true,
    notifications: true,
    enterToSend: true,
    streamResponse: true,
  })

  const models = ref<ModelConfig[]>([
    {
      id: 'gpt-4',
      name: 'GPT-4',
      provider: 'openai',
      enabled: true,
      default: true,
    },
    {
      id: 'gpt-3.5-turbo',
      name: 'GPT-3.5 Turbo',
      provider: 'openai',
      enabled: true,
    },
    {
      id: 'claude-3-opus',
      name: 'Claude 3 Opus',
      provider: 'anthropic',
      enabled: false,
    },
    {
      id: 'claude-3-sonnet',
      name: 'Claude 3 Sonnet',
      provider: 'anthropic',
      enabled: false,
    },
  ])

  const activeModel = computed(() => {
    return models.value.find(m => m.default && m.enabled) || models.value.find(m => m.enabled)
  })

  const enabledModels = computed(() => {
    return models.value.filter(m => m.enabled)
  })

  // Actions
  const loadSettings = async () => {
    // TODO: Load from Tauri backend
    const saved = localStorage.getItem('settings')
    if (saved) {
      settings.value = { ...settings.value, ...JSON.parse(saved) }
    }
    const savedModels = localStorage.getItem('models')
    if (savedModels) {
      models.value = JSON.parse(savedModels)
    }
  }

  const saveSettings = () => {
    localStorage.setItem('settings', JSON.stringify(settings.value))
    localStorage.setItem('models', JSON.stringify(models.value))
    // TODO: Sync to Tauri backend
  }

  const updateSetting = <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => {
    settings.value[key] = value
    saveSettings()
  }

  const addModel = (model: Omit<ModelConfig, 'id'>) => {
    const newModel: ModelConfig = {
      ...model,
      id: Date.now().toString(),
    }
    models.value.push(newModel)
    saveSettings()
  }

  const updateModel = (id: string, updates: Partial<ModelConfig>) => {
    const index = models.value.findIndex(m => m.id === id)
    if (index > -1) {
      models.value[index] = { ...models.value[index], ...updates }
      saveSettings()
    }
  }

  const deleteModel = (id: string) => {
    const index = models.value.findIndex(m => m.id === id)
    if (index > -1) {
      models.value.splice(index, 1)
      saveSettings()
    }
  }

  const setDefaultModel = (id: string) => {
    models.value.forEach(m => {
      m.default = m.id === id
    })
    saveSettings()
  }

  const toggleModel = (id: string) => {
    const model = models.value.find(m => m.id === id)
    if (model) {
      model.enabled = !model.enabled
      saveSettings()
    }
  }

  const exportSettings = (): string => {
    return JSON.stringify({
      settings: settings.value,
      models: models.value,
    }, null, 2)
  }

  const importSettings = (json: string) => {
    try {
      const data = JSON.parse(json)
      if (data.settings) {
        settings.value = { ...settings.value, ...data.settings }
      }
      if (data.models) {
        models.value = data.models
      }
      saveSettings()
      return true
    } catch (error) {
      console.error('Failed to import settings:', error)
      return false
    }
  }

  return {
    settings,
    models,
    activeModel,
    enabledModels,
    loadSettings,
    saveSettings,
    updateSetting,
    addModel,
    updateModel,
    deleteModel,
    setDefaultModel,
    toggleModel,
    exportSettings,
    importSettings,
  }
})
