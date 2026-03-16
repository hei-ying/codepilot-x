<template>
  <div 
    class="message-item"
    :class="{ 'message-user': message.role === 'user', 'message-assistant': message.role === 'assistant' }"
  >
    <div class="message-avatar">
      <UserCircle v-if="message.role === 'user'" :size="24" />
      <Bot v-else :size="24" />
    </div>
    
    <div class="message-content">
      <div class="message-header">
        <span class="message-author">{{ message.role === 'user' ? 'You' : 'CodePilotX' }}</span>
        <span class="message-time">{{ formatTime(message.timestamp) }}</span>
      </div>
      
      <div class="message-body" v-html="renderedContent"></div>
      
      <div v-if="message.role === 'assistant'" class="message-actions">
        <button 
          class="action-btn-small"
          @click="copyToClipboard"
          :title="copied ? 'Copied!' : 'Copy'"
        >
          <Check v-if="copied" :size="14" />
          <Copy v-else :size="14" />
          <span>{{ copied ? 'Copied' : 'Copy' }}</span>
        </button>
        
        <button 
          class="action-btn-small"
          @click="$emit('regenerate')"
          title="Regenerate"
        >
          <RefreshCw :size="14" />
          <span>Regenerate</span>
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { UserCircle, Bot, Copy, Check, RefreshCw } from 'lucide-vue-next'
import { marked } from 'marked'
import hljs from 'highlight.js'
import type { ChatMessage } from '../stores/chat'

const props = defineProps<{
  message: ChatMessage
}>()

defineEmits<{
  (e: 'regenerate'): void
}>()

const copied = ref(false)

// Configure marked with syntax highlighting
marked.setOptions({
  highlight: (code, lang) => {
    if (lang && hljs.getLanguage(lang)) {
      return hljs.highlight(code, { language: lang }).value
    }
    return hljs.highlightAuto(code).value
  },
  breaks: true,
  gfm: true,
})

const renderedContent = computed(() => {
  return marked(props.message.content)
})

const formatTime = (timestamp: number) => {
  const date = new Date(timestamp)
  return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
}

const copyToClipboard = async () => {
  try {
    await navigator.clipboard.writeText(props.message.content)
    copied.value = true
    setTimeout(() => {
      copied.value = false
    }, 2000)
  } catch (err) {
    console.error('Failed to copy:', err)
  }
}
</script>

<style scoped>
.message-item {
  display: flex;
  gap: 12px;
  padding: 16px;
  border-radius: 12px;
  margin-bottom: 8px;
  animation: fadeIn 0.3s ease-out;
}

.message-user {
  background: linear-gradient(135deg, var(--cp-primary-dark), var(--cp-primary));
  margin-left: 48px;
}

.message-assistant {
  background: var(--cp-bg-secondary);
  border: 1px solid var(--cp-border);
  margin-right: 48px;
}

.message-avatar {
  width: 32px;
  height: 32px;
  border-radius: 8px;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.message-user .message-avatar {
  background: rgba(255, 255, 255, 0.2);
  color: white;
}

.message-assistant .message-avatar {
  background: var(--cp-primary);
  color: white;
}

.message-content {
  flex: 1;
  min-width: 0;
}

.message-header {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 4px;
}

.message-author {
  font-size: 13px;
  font-weight: 600;
}

.message-user .message-author {
  color: white;
}

.message-assistant .message-author {
  color: var(--cp-primary-light);
}

.message-time {
  font-size: 11px;
  color: var(--cp-text-muted);
}

.message-user .message-time {
  color: rgba(255, 255, 255, 0.7);
}

.message-body {
  font-size: 14px;
  line-height: 1.6;
  color: var(--cp-text-primary);
}

.message-user .message-body {
  color: white;
}

.message-body :deep(p) {
  margin: 0 0 12px;
}

.message-body :deep(p:last-child) {
  margin-bottom: 0;
}

.message-body :deep(code) {
  background: rgba(0, 0, 0, 0.3);
  padding: 2px 6px;
  border-radius: 4px;
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 12px;
}

.message-body :deep(pre) {
  background: var(--cp-code-bg);
  border: 1px solid var(--cp-code-border);
  border-radius: 8px;
  padding: 16px;
  overflow-x: auto;
  margin: 12px 0;
}

.message-body :deep(pre code) {
  background: none;
  padding: 0;
  font-size: 13px;
  line-height: 1.6;
}

.message-body :deep(ul),
.message-body :deep(ol) {
  margin: 12px 0;
  padding-left: 24px;
}

.message-body :deep(li) {
  margin: 4px 0;
}

.message-body :deep(blockquote) {
  border-left: 3px solid var(--cp-primary);
  margin: 12px 0;
  padding-left: 16px;
  color: var(--cp-text-secondary);
}

.message-body :deep(a) {
  color: var(--cp-primary-light);
  text-decoration: none;
}

.message-body :deep(a:hover) {
  text-decoration: underline;
}

.message-body :deep(table) {
  width: 100%;
  border-collapse: collapse;
  margin: 12px 0;
}

.message-body :deep(th),
.message-body :deep(td) {
  border: 1px solid var(--cp-border);
  padding: 8px 12px;
  text-align: left;
}

.message-body :deep(th) {
  background: var(--cp-bg-tertiary);
  font-weight: 600;
}

.message-actions {
  display: flex;
  gap: 8px;
  margin-top: 12px;
  opacity: 0;
  transition: opacity 0.2s;
}

.message-item:hover .message-actions {
  opacity: 1;
}

.action-btn-small {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 4px 8px;
  border-radius: 4px;
  border: none;
  background: var(--cp-bg-tertiary);
  color: var(--cp-text-secondary);
  font-size: 11px;
  cursor: pointer;
  transition: all 0.2s;
}

.action-btn-small:hover {
  background: var(--cp-bg-hover);
  color: var(--cp-text-primary);
}

@keyframes fadeIn {
  from {
    opacity: 0;
    transform: translateY(10px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}
</style>
