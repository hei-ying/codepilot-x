<template>
  <div class="tree-node" :style="{ paddingLeft: `${depth * 16}px` }">
    <div
      class="node-content"
      :class="{ 
        selected: node.isSelected,
        active: isActive
      }"
      @click="handleClick"
      @dblclick="handleDoubleClick"
    >
      <button
        v-if="node.type === 'directory'"
        class="toggle-btn"
        :class="{ expanded: node.isOpen }"
        @click.stop="toggle"
      >
        <ChevronRight :size="14" />
      </button>
      
      <span v-else class="toggle-placeholder"></span>
      
      <div class="node-icon">
        <FolderOpen v-if="node.type === 'directory' && node.isOpen" :size="16" class="folder-icon" />
        <Folder v-else-if="node.type === 'directory'" :size="16" class="folder-icon" />
        <FileCode v-else :size="16" class="file-icon" />
      </div>
      
      <span class="node-name">{{ node.name }}</span>
    </div>
    
    <div v-if="node.type === 'directory' && node.isOpen && node.children">
      <FileTreeNode
        v-for="child in node.children"
        :key="child.id"
        :node="child"
        :depth="depth + 1"
        @toggle="$emit('toggle', $event)"
        @select="$emit('select', $event)"
        @open="$emit('open', $event)"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { ChevronRight, Folder, FolderOpen, FileCode } from 'lucide-vue-next'
import type { FileNode } from '../stores/workspace'

const props = withDefaults(defineProps<{
  node: FileNode
  depth?: number
  activePath?: string
}>(), {
  depth: 0,
  activePath: ''
})

const emit = defineEmits<{
  (e: 'toggle', node: FileNode): void
  (e: 'select', node: FileNode): void
  (e: 'open', node: FileNode): void
}>()

const isActive = computed(() => props.node.path === props.activePath)

const toggle = () => {
  emit('toggle', props.node)
}

const handleClick = () => {
  emit('select', props.node)
  if (props.node.type === 'directory') {
    toggle()
  }
}

const handleDoubleClick = () => {
  if (props.node.type === 'file') {
    emit('open', props.node)
  }
}
</script>

<style scoped>
.tree-node {
  user-select: none;
}

.node-content {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 8px;
  border-radius: 4px;
  cursor: pointer;
  transition: all 0.15s;
}

.node-content:hover {
  background: var(--cp-bg-secondary);
}

.node-content.selected {
  background: var(--cp-primary);
  color: white;
}

.node-content.selected .node-icon,
.node-content.selected .node-name {
  color: white;
}

.toggle-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  border: none;
  background: transparent;
  color: var(--cp-text-muted);
  cursor: pointer;
  transition: all 0.2s;
}

.toggle-btn:hover {
  color: var(--cp-text-primary);
}

.toggle-btn.expanded {
  transform: rotate(90deg);
}

.toggle-placeholder {
  width: 16px;
}

.node-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--cp-text-muted);
}

.folder-icon {
  color: var(--cp-accent-blue);
}

.file-icon {
  color: var(--cp-text-muted);
}

.node-name {
  font-size: 13px;
  color: var(--cp-text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
</style>
