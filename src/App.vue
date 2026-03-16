<template>
  <div class="app-container">
    <Sidebar 
      :active-view="activeView"
      @change-view="changeView"
    />
    <main class="main-content">
      <ChatView v-if="activeView === 'chat'" />
      <SettingsView v-else-if="activeView === 'settings'" />
      <McpManagerView v-else-if="activeView === 'mcp'" />
      <SkillsView v-else-if="activeView === 'skills'" />
      <FileExplorer v-else-if="activeView === 'files'" />
    </main>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import Sidebar from './components/Sidebar.vue'
import ChatView from './views/ChatView.vue'
import SettingsView from './views/SettingsView.vue'
import McpManagerView from './views/McpManagerView.vue'
import SkillsView from './views/SkillsView.vue'
import FileExplorer from './views/FileExplorer.vue'

export type ViewType = 'chat' | 'files' | 'mcp' | 'skills' | 'settings'

const activeView = ref<ViewType>('chat')

const changeView = (view: ViewType) => {
  activeView.value = view
}
</script>

<style scoped>
.app-container {
  display: flex;
  width: 100%;
  height: 100vh;
  background: var(--cp-bg-primary);
}

.main-content {
  flex: 1;
  overflow: hidden;
  display: flex;
  flex-direction: column;
}
</style>
