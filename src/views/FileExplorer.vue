<template>
  <div class="file-explorer">
    <div class="explorer-header">
      <h1>File Explorer</h1>
      
      <div class="explorer-actions">
        <button v-if="!workspaceStore.hasWorkspace" class="btn-primary" @click="openWorkspace">
          <FolderOpen :size="16" /> Open Workspace
        </button>
        
        <template v-else>
          <button class="icon-btn" @click="refresh" title="Refresh">
            <RefreshCw :size="16" />
          </button>
          
          <button class="icon-btn" @click="showSearch = !showSearch" title="Search">
            <Search :size="16" />
          </button>
        </template>
      </div>
    </div>

    <div v-if="showSearch" class="search-bar">
      <input
        v-model="searchQuery"
        placeholder="Search files..."
        @keyup.enter="performSearch"
      />
      <button class="icon-btn" @click="showSearch = false">
        <X :size="16" />
      </button>
    </div>

    <div class="explorer-content">
      <!-- Empty State -->
      <div v-if="!workspaceStore.hasWorkspace" class="empty-state">
        <FolderOpen :size="48" class="empty-icon" />
        <h2>No Workspace Open</h2>
        <p>Open a folder to browse and manage your project files.</p>
        
        <button class="btn-secondary" @click="openWorkspace">
          Open Folder
        </button>
      </div>

      <!-- Search Results -->
      <div v-else-if="searchResults.length > 0" class="search-results">
        <div class="results-header">
          <span>{{ searchResults.length }} results for "{{ searchQuery }}"</span>
          <button class="text-btn" @click="clearSearch">Clear</button>
        </div>
        
        <div
          v-for="result in searchResults"
          :key="result.path"
          class="search-result-item"
          @click="openFile(result)"
        >
          <FileCode :size="16" />
          <span class="result-path">{{ result.path }}</span>
        </div>
      </div>

      <!-- File Tree -->
      <div v-else class="file-tree">
        <div class="tree-header">
          <span class="workspace-name">{{ workspaceStore.currentWorkspace?.name }}</span>
          <button class="icon-btn small" @click="workspaceStore.closeWorkspace(workspaceStore.currentWorkspace!.id)">
            <X :size="14" />
          </button>
        </div>
        
        <FileTreeNode
          v-for="node in workspaceStore.rootNodes"
          :key="node.id"
          :node="node"
          @toggle="toggleNode"
          @select="selectNode"
          @open="openFile"
        />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { FolderOpen, RefreshCw, Search, X, FileCode } from 'lucide-vue-next'
import { useWorkspaceStore, type FileNode } from '../stores/workspace'
import FileTreeNode from '../components/FileTreeNode.vue'

const workspaceStore = useWorkspaceStore()
const showSearch = ref(false)
const searchQuery = ref('')
const searchResults = ref<FileNode[]>([])

const openWorkspace = async () => {
  // TODO: Open folder dialog via Tauri
  // For demo, use a mock path
  await workspaceStore.openWorkspace('/home/user/projects/demo')
}

const refresh = () => {
  workspaceStore.refreshWorkspace()
}

const performSearch = async () => {
  if (!searchQuery.value.trim()) return
  searchResults.value = await workspaceStore.searchFiles(searchQuery.value)
}

const clearSearch = () => {
  searchQuery.value = ''
  searchResults.value = []
  showSearch.value = false
}

const toggleNode = (node: FileNode) => {
  workspaceStore.toggleNode(node)
}

const selectNode = (node: FileNode) => {
  workspaceStore.selectNode(node)
}

const openFile = (node: FileNode) => {
  workspaceStore.openFile(node)
  clearSearch()
}

onMounted(() => {
  workspaceStore.loadWorkspaces()
})
</script>

<style scoped>
.file-explorer {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--cp-bg-primary);
}

.explorer-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 24px;
  border-bottom: 1px solid var(--cp-border);
}

.explorer-header h1 {
  margin: 0;
  font-size: 24px;
  font-weight: 600;
}

.explorer-actions {
  display: flex;
  gap: 8px;
}

.search-bar {
  display: flex;
  gap: 8px;
  padding: 12px 24px;
  border-bottom: 1px solid var(--cp-border);
  background: var(--cp-bg-secondary);
}

.search-bar input {
  flex: 1;
  padding: 8px 12px;
  border-radius: 6px;
  border: 1px solid var(--cp-border);
  background: var(--cp-bg-tertiary);
  color: var(--cp-text-primary);
  font-size: 14px;
}

.explorer-content {
  flex: 1;
  overflow-y: auto;
  padding: 16px;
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

.file-tree {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.tree-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 12px;
  margin-bottom: 8px;
  background: var(--cp-bg-secondary);
  border-radius: 6px;
}

.workspace-name {
  font-weight: 500;
  font-size: 14px;
}

.search-results {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.results-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 12px;
  color: var(--cp-text-secondary);
  font-size: 13px;
}

.search-result-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  border-radius: 6px;
  cursor: pointer;
  color: var(--cp-text-secondary);
  transition: all 0.2s;
}

.search-result-item:hover {
  background: var(--cp-bg-secondary);
  color: var(--cp-text-primary);
}

.result-path {
  font-size: 13px;
  font-family: monospace;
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
  border: 1px solid var(--cp-border);
  background: var(--cp-bg-tertiary);
  color: var(--cp-text-secondary);
  cursor: pointer;
  transition: all 0.2s;
}

.icon-btn:hover {
  background: var(--cp-bg-hover);
  color: var(--cp-text-primary);
}

.icon-btn.small {
  width: 24px;
  height: 24px;
}

.text-btn {
  background: none;
  border: none;
  color: var(--cp-primary);
  font-size: 13px;
  cursor: pointer;
}

.text-btn:hover {
  text-decoration: underline;
}
</style>
