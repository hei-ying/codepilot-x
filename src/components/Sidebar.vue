<template>
  <aside class="sidebar">
    <div class="sidebar-header">
      <div class="logo">
        <Sparkles class="logo-icon" :size="24" />
        <span class="logo-text">CodePilotX</span>
      </div>
    </div>

    <nav class="sidebar-nav">
      <NavItem
        icon="MessageSquare"
        label="Chat"
        :active="activeView === 'chat'"
        @click="$emit('change-view', 'chat')"
      />
      <NavItem
        icon="FolderOpen"
        label="Files"
        :active="activeView === 'files'"
        @click="$emit('change-view', 'files')"
      />
      <NavItem
        icon="Cpu"
        label="MCP"
        :active="activeView === 'mcp'"
        @click="$emit('change-view', 'mcp')"
      />
      <NavItem
        icon="Wrench"
        label="Skills"
        :active="activeView === 'skills'"
        @click="$emit('change-view', 'skills')"
      />
    </nav>

    <div class="sidebar-footer">
      <NavItem
        icon="Settings"
        label="Settings"
        :active="activeView === 'settings'"
        @click="$emit('change-view', 'settings')"
      />
      <div class="user-info">
        <div class="user-avatar">
          <User :size="18" />
        </div>
        <span class="user-name">User</span>
      </div>
    </div>
  </aside>
</template>

<script setup lang="ts">
import { Sparkles, User } from 'lucide-vue-next'
import NavItem from './NavItem.vue'
import type { ViewType } from '../App.vue'

defineProps<{
  activeView: ViewType
}>()

defineEmits<{
  (e: 'change-view', view: ViewType): void
}>()
</script>

<script lang="ts">
export default {
  name: 'Sidebar'
}
</script>

<style scoped>
.sidebar {
  width: 240px;
  background: var(--cp-bg-secondary);
  border-right: 1px solid var(--cp-border);
  display: flex;
  flex-direction: column;
  padding: 16px 12px;
}

.sidebar-header {
  padding: 8px 8px 24px;
}

.logo {
  display: flex;
  align-items: center;
  gap: 10px;
}

.logo-icon {
  color: var(--cp-primary);
}

.logo-text {
  font-size: 18px;
  font-weight: 600;
  background: linear-gradient(135deg, var(--cp-primary-light), var(--cp-primary));
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  background-clip: text;
}

.sidebar-nav {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.sidebar-footer {
  border-top: 1px solid var(--cp-border);
  padding-top: 12px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.user-info {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px 8px;
  margin-top: 8px;
  border-radius: 8px;
  background: var(--cp-bg-tertiary);
}

.user-avatar {
  width: 28px;
  height: 28px;
  border-radius: 6px;
  background: var(--cp-primary);
  display: flex;
  align-items: center;
  justify-content: center;
  color: white;
}

.user-name {
  font-size: 13px;
  color: var(--cp-text-secondary);
}
</style>
