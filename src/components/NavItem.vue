<template>
  <button
    class="nav-item"
    :class="{ active }"
    @click="$emit('click')"
  >
    <component :is="iconComponent" :size="20" />
    <span class="nav-label">{{ label }}</span>
  </button>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import {
  MessageSquare,
  FolderOpen,
  Cpu,
  Wrench,
  Settings,
  Sparkles,
  User,
  Plus,
  Send,
  Copy,
  Check,
  MoreVertical,
  Trash2,
  Edit3,
  RefreshCw,
  ChevronRight,
  ChevronDown,
  FileCode,
  Terminal,
  Search,
  X,
  Menu,
  Github,
  Globe,
  Zap,
  Shield,
  Database,
  Key,
  Bell,
  Palette,
  Layout,
  Maximize2,
  Minimize2,
  Paperclip,
  Image,
  Mic,
  Loader2,
  Bot,
  UserCircle,
} from 'lucide-vue-next'

const props = defineProps<{
  icon: string
  label: string
  active?: boolean
}>()

defineEmits<{
  (e: 'click'): void
}>()

const iconMap: Record<string, any> = {
  MessageSquare,
  FolderOpen,
  Cpu,
  Wrench,
  Settings,
  Sparkles,
  User,
  Plus,
  Send,
  Copy,
  Check,
  MoreVertical,
  Trash2,
  Edit3,
  RefreshCw,
  ChevronRight,
  ChevronDown,
  FileCode,
  Terminal,
  Search,
  X,
  Menu,
  Github,
  Globe,
  Zap,
  Shield,
  Database,
  Key,
  Bell,
  Palette,
  Layout,
  Maximize2,
  Minimize2,
  Paperclip,
  Image,
  Mic,
  Loader2,
  Bot,
  UserCircle,
}

const iconComponent = computed(() => iconMap[props.icon] || MessageSquare)
</script>

<style scoped>
.nav-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 12px;
  border-radius: 8px;
  border: none;
  background: transparent;
  color: var(--cp-text-secondary);
  cursor: pointer;
  transition: all 0.2s;
  width: 100%;
  text-align: left;
  font-size: 14px;
}

.nav-item:hover {
  background: var(--cp-bg-tertiary);
  color: var(--cp-text-primary);
}

.nav-item.active {
  background: var(--cp-primary);
  color: white;
}

.nav-label {
  font-weight: 500;
}
</style>
