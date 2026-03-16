<template>
  <div class="settings-view">
    <div class="settings-header">
      <h1>Settings</h1>
    </div>
    
    <div class="settings-content">
      <!-- Appearance Section -->
      <section class="settings-section">
        <h2><Palette :size="18" /> Appearance</h2>
        
        <div class="setting-item">
          <label>Theme</label>
          <select v-model="settings.theme" @change="save">
            <option value="dark">Dark</option>
            <option value="light">Light</option>
            <option value="system">System</option>
          </select>
        </div>
        
        <div class="setting-item">
          <label>Font Size</label>
          <select v-model="settings.fontSize" @change="save">
            <option value="small">Small</option>
            <option value="medium">Medium</option>
            <option value="large">Large</option>
          </select>
        </div>
        
        <div class="setting-item">
          <label>Code Theme</label>
          <select v-model="settings.codeTheme" @change="save">
            <option value="github-dark">GitHub Dark</option>
            <option value="github-light">GitHub Light</option>
            <option value="dracula">Dracula</option>
            <option value="monokai">Monokai</option>
          </select>
        </div>
      </section>

      <!-- Behavior Section -->
      <section class="settings-section">
        <h2><Zap :size="18" /> Behavior</h2>
        
        <div class="setting-item">
          <label><input type="checkbox" v-model="settings.autoSave" @change="save" /> Auto-save conversations</label>
        </div>
        
        <div class="setting-item">
          <label><input type="checkbox" v-model="settings.notifications" @change="save" /> Enable notifications</label>
        </div>
        
        <div class="setting-item">
          <label><input type="checkbox" v-model="settings.enterToSend" @change="save" /> Enter to send (Shift+Enter for new line)</label>
        </div>
        
        <div class="setting-item">
          <label><input type="checkbox" v-model="settings.streamResponse" @change="save" /> Stream responses</label>
        </div>
      </section>

      <!-- Models Section -->
      <section class="settings-section">
        <div class="section-header">
          <h2><Bot :size="18" /> AI Models</h2>
          <button class="btn-primary" @click="showAddModel = true">Add Model</button>
        </div>
        
        <div v-for="model in settingsStore.models" :key="model.id" class="model-card">
          <div class="model-header">
            <div class="model-info">
              <span class="model-name">{{ model.name }}</span>
              <span class="model-provider">{{ model.provider }}</span>
              <span v-if="model.default" class="badge badge-default">Default</span>
            </div>
            
            <div class="model-actions">
              <button 
                class="icon-btn"
                :class="{ active: model.enabled }"
                @click="toggleModel(model.id)"
                :title="model.enabled ? 'Disable' : 'Enable'"
              >
                <Zap :size="16" />
              </button>
              
              <button 
                class="icon-btn"
                @click="editModel(model)"
                title="Edit"
              >
                <Edit3 :size="16" />
              </button>
              
              <button 
                class="icon-btn"
                @click="deleteModel(model.id)"
                title="Delete"
              >
                <Trash2 :size="16" />
              </button>
            </div>
          </div>
          
          <div v-if="editingModel?.id === model.id" class="model-edit">
            <input v-model="editingModel.name" placeholder="Model name" />
            <input v-model="editingModel.apiKey" type="password" placeholder="API Key" />
            <input v-model="editingModel.baseUrl" placeholder="Base URL (optional)" />
            <div class="edit-actions">
              <button class="btn-secondary" @click="editingModel = null">Cancel</button>
              <button class="btn-primary" @click="saveModel">Save</button>
            </div>
          </div>
        </div>
      </section>

      <!-- Data Section -->
      <section class="settings-section">
        <h2><Database :size="18" /> Data</h2>
        
        <div class="setting-item">
          <button class="btn-secondary" @click="exportData">Export Settings</button>
          <button class="btn-secondary" @click="importData">Import Settings</button>
          <button class="btn-danger" @click="clearData">Clear All Data</button>
        </div>
      </section>
    </div>

    <!-- Add Model Modal -->
    <Teleport to="body">
      <div v-if="showAddModel" class="modal-overlay" @click="showAddModel = false">
        <div class="modal-content" @click.stop>
          <div class="modal-header">
            <h3>Add Model</h3>
            <button class="icon-btn" @click="showAddModel = false">
              <X :size="18" />
            </button>
          </div>
          
          <div class="modal-body">
            <input v-model="newModel.name" placeholder="Model name (e.g., GPT-4)" />
            <select v-model="newModel.provider">
              <option value="openai">OpenAI</option>
              <option value="anthropic">Anthropic</option>
              <option value="google">Google</option>
              <option value="azure">Azure</option>
              <option value="custom">Custom</option>
            </select>
            <input v-model="newModel.apiKey" type="password" placeholder="API Key" />
            <input v-model="newModel.baseUrl" placeholder="Base URL (optional)" />
            
            <label><input type="checkbox" v-model="newModel.default" /> Set as default</label>
          </div>
          
          <div class="modal-footer">
            <button class="btn-secondary" @click="showAddModel = false">Cancel</button>
            <button class="btn-primary" @click="addModel">Add</button>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { Palette, Zap, Bot, Database, Edit3, Trash2, X } from 'lucide-vue-next'
import { useSettingsStore, type ModelConfig } from '../stores/settings'

const settingsStore = useSettingsStore()
const settings = settingsStore.settings

const showAddModel = ref(false)
const editingModel = ref<ModelConfig | null>(null)

const newModel = ref({
  name: '',
  provider: 'openai',
  apiKey: '',
  baseUrl: '',
  default: false,
  enabled: true,
})

const save = () => {
  settingsStore.saveSettings()
}

const toggleModel = (id: string) => {
  settingsStore.toggleModel(id)
}

const editModel = (model: ModelConfig) => {
  editingModel.value = { ...model }
}

const saveModel = () => {
  if (editingModel.value) {
    settingsStore.updateModel(editingModel.value.id, editingModel.value)
    editingModel.value = null
  }
}

const deleteModel = (id: string) => {
  if (confirm('Are you sure you want to delete this model?')) {
    settingsStore.deleteModel(id)
  }
}

const addModel = () => {
  if (!newModel.value.name) return
  
  settingsStore.addModel({
    name: newModel.value.name,
    provider: newModel.value.provider,
    apiKey: newModel.value.apiKey,
    baseUrl: newModel.value.baseUrl || undefined,
    enabled: true,
    default: newModel.value.default,
  })
  
  showAddModel.value = false
  newModel.value = {
    name: '',
    provider: 'openai',
    apiKey: '',
    baseUrl: '',
    default: false,
    enabled: true,
  }
}

const exportData = () => {
  const data = settingsStore.exportSettings()
  const blob = new Blob([data], { type: 'application/json' })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = 'codepilotx-settings.json'
  a.click()
  URL.revokeObjectURL(url)
}

const importData = () => {
  const input = document.createElement('input')
  input.type = 'file'
  input.accept = '.json'
  input.onchange = async (e) => {
    const file = (e.target as HTMLInputElement).files?.[0]
    if (file) {
      const text = await file.text()
      if (settingsStore.importSettings(text)) {
        alert('Settings imported successfully!')
      } else {
        alert('Failed to import settings. Invalid file format.')
      }
    }
  }
  input.click()
}

const clearData = () => {
  if (confirm('Are you sure you want to clear all data? This cannot be undone.')) {
    localStorage.clear()
    window.location.reload()
  }
}

onMounted(() => {
  settingsStore.loadSettings()
})
</script>

<style scoped>
.settings-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--cp-bg-primary);
}

.settings-header {
  padding: 16px 24px;
  border-bottom: 1px solid var(--cp-border);
}

.settings-header h1 {
  margin: 0;
  font-size: 24px;
  font-weight: 600;
}

.settings-content {
  flex: 1;
  overflow-y: auto;
  padding: 24px;
  max-width: 800px;
}

.settings-section {
  margin-bottom: 32px;
}

.settings-section h2 {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 16px;
  font-weight: 600;
  margin: 0 0 16px;
  padding-bottom: 8px;
  border-bottom: 1px solid var(--cp-border);
}

.section-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16px;
  padding-bottom: 8px;
  border-bottom: 1px solid var(--cp-border);
}

.section-header h2 {
  margin: 0;
  border: none;
  padding: 0;
}

.setting-item {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 12px 0;
  flex-wrap: wrap;
}

.setting-item label {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
  color: var(--cp-text-primary);
  cursor: pointer;
}

.setting-item input[type="checkbox"] {
  width: 18px;
  height: 18px;
  cursor: pointer;
}

.setting-item select,
.setting-item input[type="text"],
.setting-item input[type="password"] {
  padding: 8px 12px;
  border-radius: 6px;
  border: 1px solid var(--cp-border);
  background: var(--cp-bg-tertiary);
  color: var(--cp-text-primary);
  font-size: 14px;
  min-width: 200px;
}

.model-card {
  background: var(--cp-bg-secondary);
  border: 1px solid var(--cp-border);
  border-radius: 8px;
  padding: 16px;
  margin-bottom: 12px;
}

.model-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.model-info {
  display: flex;
  align-items: center;
  gap: 8px;
}

.model-name {
  font-weight: 500;
}

.model-provider {
  font-size: 12px;
  color: var(--cp-text-muted);
  text-transform: uppercase;
  padding: 2px 6px;
  background: var(--cp-bg-tertiary);
  border-radius: 4px;
}

.badge {
  font-size: 11px;
  padding: 2px 8px;
  border-radius: 10px;
  font-weight: 500;
}

.badge-default {
  background: var(--cp-primary);
  color: white;
}

.model-actions {
  display: flex;
  gap: 8px;
}

.icon-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border-radius: 6px;
  border: none;
  background: var(--cp-bg-tertiary);
  color: var(--cp-text-secondary);
  cursor: pointer;
  transition: all 0.2s;
}

.icon-btn:hover {
  background: var(--cp-bg-hover);
  color: var(--cp-text-primary);
}

.icon-btn.active {
  background: var(--cp-success);
  color: white;
}

.model-edit {
  margin-top: 16px;
  padding-top: 16px;
  border-top: 1px solid var(--cp-border);
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.model-edit input,
.modal-body input,
.modal-body select {
  padding: 10px 14px;
  border-radius: 6px;
  border: 1px solid var(--cp-border);
  background: var(--cp-bg-tertiary);
  color: var(--cp-text-primary);
  font-size: 14px;
}

.edit-actions {
  display: flex;
  gap: 8px;
  justify-content: flex-end;
}

.btn-primary,
.btn-secondary,
.btn-danger {
  padding: 8px 16px;
  border-radius: 6px;
  border: none;
  font-size: 14px;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-primary {
  background: var(--cp-primary);
  color: white;
}

.btn-primary:hover {
  background: var(--cp-primary-dark);
}

.btn-secondary {
  background: var(--cp-bg-tertiary);
  color: var(--cp-text-primary);
  border: 1px solid var(--cp-border);
}

.btn-secondary:hover {
  background: var(--cp-bg-hover);
}

.btn-danger {
  background: var(--cp-error);
  color: white;
}

.btn-danger:hover {
  background: #dc2626;
}

/* Modal Styles */
.modal-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.5);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 100;
}

.modal-content {
  background: var(--cp-bg-secondary);
  border: 1px solid var(--cp-border);
  border-radius: 12px;
  width: 400px;
  display: flex;
  flex-direction: column;
}

.modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 16px;
  border-bottom: 1px solid var(--cp-border);
}

.modal-header h3 {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
}

.modal-body {
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.modal-body label {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
}

.modal-footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  padding: 16px;
  border-top: 1px solid var(--cp-border);
}
</style>
