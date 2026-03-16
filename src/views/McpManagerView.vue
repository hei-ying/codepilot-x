<template>
  <div class="mcp-view">
    <div class="mcp-header">
      <h1>MCP Manager</h1>
      <button class="btn-primary" @click="showAddServer = true">
        <Plus :size="16" /> Add Server
      </button>
    </div>

    <div class="mcp-content">
      <div v-if="servers.length === 0" class="empty-state">
        <Cpu :size="48" class="empty-icon" />
        <h2>No MCP Servers</h2>
        <p>Add an MCP server to extend CodePilotX with external tools and capabilities.</p>
        
        <button class="btn-secondary" @click="showAddServer = true">
          Add Your First Server
        </button>
      </div>

      <div v-else class="servers-list">
        <div
          v-for="server in servers"
          :key="server.id"
          class="server-card"
          :class="{ expanded: expandedServer === server.id }"
        >
          <div class="server-header" @click="toggleExpand(server.id)">
            <div class="server-info">
              <div 
                class="status-dot"
                :class="server.status"
              ></div>
              
              <span class="server-name">{{ server.name }}</span>
              
              <span class="server-command">{{ server.command }}</span>
            </div>
            
            <div class="server-actions">
              <button
                class="icon-btn"
                :class="{ active: server.enabled }"
                @click.stop="toggleServer(server)"
                :title="server.enabled ? 'Disable' : 'Enable'"
              >
                <Power :size="16" />
              </button>
              
              <button
                class="icon-btn"
                @click.stop="testServer(server.id)"
                :class="{ testing: testingId === server.id }"
                title="Test connection"
              >
                <RefreshCw :size="16" :class="{ 'animate-spin': testingId === server.id }" />
              </button>
              
              <button
                class="icon-btn"
                @click.stop="editServer(server)"
                title="Edit"
              >
                <Edit3 :size="16" />
              </button>
              
              <button
                class="icon-btn danger"
                @click.stop="deleteServer(server.id)"
                title="Delete"
              >
                <Trash2 :size="16" />
              </button>
              
              <ChevronDown
                :size="16"
                class="expand-icon"
                :class="{ expanded: expandedServer === server.id }"
              />
            </div>
          </div>

          <div v-if="expandedServer === server.id" class="server-details">
            <div class="details-section">
              <h4>Configuration</h4>
              <div class="detail-row">
                <span class="detail-label">Command:</span>
                <code>{{ server.command }}</code>
              </div>
              
              <div class="detail-row">
                <span class="detail-label">Arguments:</span>
                <code>{{ server.args.join(' ') || 'None' }}</code>
              </div>
              
              <div v-if="Object.keys(server.env).length > 0" class="detail-row">
                <span class="detail-label">Environment:</span>
                <div class="env-list">
                  <div v-for="(value, key) in server.env" :key="key" class="env-item">
                    <span class="env-key">{{ key }}:</span>
                    <span class="env-value">{{ value }}</span>
                  </div>
                </div>
              </div>
            </div>

            <div v-if="server.tools && server.tools.length > 0" class="details-section">
              <h4>Available Tools ({{ server.tools.length }})</h4>
              
              <div class="tools-list">
                <div
                  v-for="tool in server.tools"
                  :key="tool.name"
                  class="tool-item"
                >
                  <Wrench :size="14" />
                  <div class="tool-info">
                    <span class="tool-name">{{ tool.name }}</span>
                    <span class="tool-desc">{{ tool.description }}</span>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Add/Edit Server Modal -->
    <Teleport to="body">
      <div v-if="showAddServer" class="modal-overlay" @click="closeModal">
        <div class="modal-content" @click.stop>
          <div class="modal-header">
            <h3>{{ editingServer ? 'Edit Server' : 'Add MCP Server' }}</h3>
            <button class="icon-btn" @click="closeModal">
              <X :size="18" />
            </button>
          </div>
          
          <div class="modal-body">
            <div class="form-group">
              <label>Server Name</label>
              <input v-model="serverForm.name" placeholder="e.g., Filesystem MCP" />
            </div>
            
            <div class="form-group">
              <label>Command</label>
              <input v-model="serverForm.command" placeholder="e.g., npx, node, python" />
            </div>
            
            <div class="form-group">
              <label>Arguments</label>
              <input v-model="argsString" placeholder="e.g., -y @modelcontextprotocol/server-filesystem" />
            </div>
            
            <div class="form-group">
              <div class="label-row">
                <label>Environment Variables</label>
                <button class="text-btn" @click="addEnvVar">+ Add</button>
              </div>
              
              <div v-for="(env, index) in envVars" :key="index" class="env-row">
                <input v-model="env.key" placeholder="KEY" class="env-key-input" />
                <input v-model="env.value" placeholder="value" class="env-value-input" />
                <button class="icon-btn small" @click="removeEnvVar(index)">
                  <X :size="14" />
                </button>
              </div>
            </div>
            
            <div class="form-group">
              <label class="checkbox-label">
                <input type="checkbox" v-model="serverForm.enabled" />
                Enable server
              </label>
            </div>
          </div>
          
          <div class="modal-footer">
            <button class="btn-secondary" @click="closeModal">Cancel</button>
            <button class="btn-primary" @click="saveServer">{{ editingServer ? 'Save' : 'Add' }}</button>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { Plus, Cpu, Power, RefreshCw, Edit3, Trash2, ChevronDown, X, Wrench } from 'lucide-vue-next'
import type { McpServer } from '../services/tauri'

// TODO: Replace with actual Tauri API calls
const servers = ref<McpServer[]>([
  {
    id: '1',
    name: 'Filesystem MCP',
    command: 'npx',
    args: ['-y', '@modelcontextprotocol/server-filesystem', '/home/user/projects'],
    env: {},
    enabled: true,
    status: 'connected',
    tools: [
      { name: 'read_file', description: 'Read contents of a file', parameters: {} },
      { name: 'write_file', description: 'Write content to a file', parameters: {} },
      { name: 'list_directory', description: 'List contents of a directory', parameters: {} },
    ],
  },
  {
    id: '2',
    name: 'GitHub MCP',
    command: 'npx',
    args: ['-y', '@modelcontextprotocol/server-github'],
    env: { GITHUB_TOKEN: '***' },
    enabled: false,
    status: 'disconnected',
  },
])

const showAddServer = ref(false)
const expandedServer = ref<string | null>(null)
const testingId = ref<string | null>(null)
const editingServer = ref<McpServer | null>(null)

const serverForm = ref({
  name: '',
  command: '',
  args: [] as string[],
  env: {} as Record<string, string>,
  enabled: true,
})

const envVars = ref<Array<{ key: string; value: string }>>([])

const argsString = computed({
  get: () => serverForm.value.args.join(' '),
  set: (val) => {
    serverForm.value.args = val.split(' ').filter(Boolean)
  },
})

const toggleExpand = (id: string) => {
  expandedServer.value = expandedServer.value === id ? null : id
}

const toggleServer = (server: McpServer) => {
  server.enabled = !server.enabled
  server.status = server.enabled ? 'connected' : 'disconnected'
  // TODO: Call Tauri API
}

const testServer = async (id: string) => {
  testingId.value = id
  // TODO: Call Tauri API
  await new Promise(resolve => setTimeout(resolve, 1000))
  testingId.value = null
}

const editServer = (server: McpServer) => {
  editingServer.value = server
  serverForm.value = {
    name: server.name,
    command: server.command,
    args: [...server.args],
    env: { ...server.env },
    enabled: server.enabled,
  }
  envVars.value = Object.entries(server.env).map(([key, value]) => ({ key, value }))
  showAddServer.value = true
}

const deleteServer = (id: string) => {
  if (confirm('Are you sure you want to delete this server?')) {
    servers.value = servers.value.filter(s => s.id !== id)
  }
}

const addEnvVar = () => {
  envVars.value.push({ key: '', value: '' })
}

const removeEnvVar = (index: number) => {
  envVars.value.splice(index, 1)
}

const saveServer = () => {
  const env: Record<string, string> = {}
  envVars.value.forEach(({ key, value }) => {
    if (key) env[key] = value
  })

  const serverData = {
    ...serverForm.value,
    env,
  }

  if (editingServer.value) {
    const index = servers.value.findIndex(s => s.id === editingServer.value!.id)
    if (index > -1) {
      servers.value[index] = { ...servers.value[index], ...serverData }
    }
  } else {
    const newServer: McpServer = {
      ...serverData,
      id: Date.now().toString(),
      status: serverData.enabled ? 'connected' : 'disconnected',
    }
    servers.value.push(newServer)
  }

  closeModal()
}

const closeModal = () => {
  showAddServer.value = false
  editingServer.value = null
  serverForm.value = {
    name: '',
    command: '',
    args: [],
    env: {},
    enabled: true,
  }
  envVars.value = []
}

onMounted(() => {
  // TODO: Load servers from Tauri
})
</script>

<style scoped>
.mcp-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--cp-bg-primary);
}

.mcp-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 24px;
  border-bottom: 1px solid var(--cp-border);
}

.mcp-header h1 {
  margin: 0;
  font-size: 24px;
  font-weight: 600;
}

.mcp-content {
  flex: 1;
  overflow-y: auto;
  padding: 24px;
}

.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 64px 32px;
  text-align: center;
}

.empty-icon {
  color: var(--cp-text-muted);
  margin-bottom: 24px;
}

.empty-state h2 {
  margin: 0 0 12px;
  font-size: 20px;
  color: var(--cp-text-primary);
}

.empty-state p {
  margin: 0 0 24px;
  color: var(--cp-text-secondary);
  max-width: 400px;
}

.servers-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
  max-width: 800px;
}

.server-card {
  background: var(--cp-bg-secondary);
  border: 1px solid var(--cp-border);
  border-radius: 8px;
  overflow: hidden;
}

.server-card.expanded {
  border-color: var(--cp-primary);
}

.server-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px;
  cursor: pointer;
  transition: background 0.2s;
}

.server-header:hover {
  background: var(--cp-bg-tertiary);
}

.server-info {
  display: flex;
  align-items: center;
  gap: 12px;
}

.status-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
}

.status-dot.connected {
  background: var(--cp-success);
}

.status-dot.disconnected {
  background: var(--cp-text-muted);
}

.status-dot.error {
  background: var(--cp-error);
}

.server-name {
  font-weight: 500;
}

.server-command {
  font-size: 12px;
  color: var(--cp-text-muted);
  font-family: monospace;
  background: var(--cp-bg-tertiary);
  padding: 2px 8px;
  border-radius: 4px;
}

.server-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.expand-icon {
  transition: transform 0.2s;
  color: var(--cp-text-muted);
}

.expand-icon.expanded {
  transform: rotate(180deg);
}

.server-details {
  padding: 16px;
  border-top: 1px solid var(--cp-border);
  background: var(--cp-bg-primary);
}

.details-section {
  margin-bottom: 20px;
}

.details-section:last-child {
  margin-bottom: 0;
}

.details-section h4 {
  margin: 0 0 12px;
  font-size: 14px;
  color: var(--cp-text-secondary);
}

.detail-row {
  display: flex;
  gap: 12px;
  margin-bottom: 8px;
  align-items: flex-start;
}

.detail-label {
  font-size: 13px;
  color: var(--cp-text-muted);
  min-width: 100px;
  flex-shrink: 0;
}

.detail-row code {
  font-family: monospace;
  font-size: 13px;
  background: var(--cp-bg-tertiary);
  padding: 4px 8px;
  border-radius: 4px;
  color: var(--cp-text-primary);
}

.env-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.env-item {
  display: flex;
  gap: 8px;
  font-family: monospace;
  font-size: 13px;
}

.env-key {
  color: var(--cp-text-muted);
}

.env-value {
  color: var(--cp-primary-light);
}

.tools-list {
  display: grid;
  gap: 8px;
}

.tool-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px;
  background: var(--cp-bg-tertiary);
  border-radius: 6px;
  color: var(--cp-text-muted);
}

.tool-info {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.tool-name {
  font-size: 13px;
  font-weight: 500;
  color: var(--cp-text-primary);
}

.tool-desc {
  font-size: 12px;
  color: var(--cp-text-muted);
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
  width: 500px;
  max-height: 80vh;
  overflow: hidden;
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
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.form-group {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.form-group label {
  font-size: 13px;
  font-weight: 500;
  color: var(--cp-text-secondary);
}

.form-group input,
.form-group select {
  padding: 10px 14px;
  border-radius: 6px;
  border: 1px solid var(--cp-border);
  background: var(--cp-bg-tertiary);
  color: var(--cp-text-primary);
  font-size: 14px;
}

.label-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.text-btn {
  background: none;
  border: none;
  color: var(--cp-primary);
  font-size: 13px;
  cursor: pointer;
}

.env-row {
  display: flex;
  gap: 8px;
}

.env-key-input {
  width: 120px;
}

.env-value-input {
  flex: 1;
}

.checkbox-label {
  display: flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
}

.modal-footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  padding: 16px;
  border-top: 1px solid var(--cp-border);
}

/* Buttons */
.btn-primary,
.btn-secondary {
  display: flex;
  align-items: center;
  gap: 6px;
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

.icon-btn.danger:hover {
  background: var(--cp-error);
  color: white;
}

.icon-btn.small {
  width: 28px;
  height: 28px;
}

.animate-spin {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  from {
    transform: rotate(0deg);
  }
  to {
    transform: rotate(360deg);
  }
}
</style>
