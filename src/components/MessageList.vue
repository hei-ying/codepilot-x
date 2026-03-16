<template>
  <div ref="listRef" class="message-list">
    <div v-if="messages.length === 0" class="empty-state">
      <div class="empty-content">
        <Sparkles class="empty-icon" :size="48" />
        <h2>Welcome to CodePilotX</h2>
        <p>Your AI coding assistant. Ask me anything about code, debugging, or software development.</p>
        
        <div class="quick-actions">
          <button 
            v-for="action in quickActions" 
            :key="action"
            class="quick-action-btn"
            @click="$emit('quick-action', action)"
          >
            {{ action }}
          </button>
        </div>
      </div>
    </div>

    <div v-else class="messages-container">
      <MessageItem
        v-for="message in messages"
        :key="message.id"
        :message="message"
      />
      
      <div v-if="loading" class="loading-indicator">
        <div class="loading-dots">
          <span></span>
          <span></span>
          <span></span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, watch, nextTick, onMounted } from 'vue'
import { Sparkles } from 'lucide-vue-next'
import MessageItem from './MessageItem.vue'
import type { ChatMessage } from '../stores/chat'

const props = defineProps<{
  messages: ChatMessage[]
  loading: boolean
}>()

defineEmits<{
  (e: 'quick-action', action: string): void
}>()

const listRef = ref<HTMLDivElement>()

const quickActions = [
  'Explain this code',
  'Refactor this function',
  'Write a unit test',
  'Debug this error',
]

const scrollToBottom = () => {
  if (listRef.value) {
    listRef.value.scrollTop = listRef.value.scrollHeight
  }
}

watch(() => props.messages.length, () => {
  nextTick(scrollToBottom)
})

watch(() => props.loading, () => {
  nextTick(scrollToBottom)
})

onMounted(scrollToBottom)
</script>

<style scoped>
.message-list {
  flex: 1;
  overflow-y: auto;
  padding: 16px 0;
}

.empty-state {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  padding: 32px;
}

.empty-content {
  text-align: center;
  max-width: 480px;
}

.empty-icon {
  color: var(--cp-primary);
  margin-bottom: 24px;
}

.empty-content h2 {
  font-size: 24px;
  font-weight: 600;
  margin: 0 0 12px;
  color: var(--cp-text-primary);
}

.empty-content p {
  font-size: 14px;
  color: var(--cp-text-secondary);
  margin: 0 0 24px;
  line-height: 1.6;
}

.quick-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  justify-content: center;
}

.quick-action-btn {
  padding: 8px 16px;
  border-radius: 20px;
  border: 1px solid var(--cp-border);
  background: var(--cp-bg-secondary);
  color: var(--cp-text-secondary);
  font-size: 13px;
  cursor: pointer;
  transition: all 0.2s;
}

.quick-action-btn:hover {
  background: var(--cp-bg-tertiary);
  border-color: var(--cp-primary);
  color: var(--cp-text-primary);
}

.messages-container {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 0 16px;
  max-width: 900px;
  margin: 0 auto;
}

.loading-indicator {
  display: flex;
  justify-content: center;
  padding: 16px;
}

.loading-dots {
  display: flex;
  gap: 6px;
}

.loading-dots span {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--cp-primary);
  animation: bounce 1.4s infinite ease-in-out both;
}

.loading-dots span:nth-child(1) {
  animation-delay: -0.32s;
}

.loading-dots span:nth-child(2) {
  animation-delay: -0.16s;
}

@keyframes bounce {
  0%, 80%, 100% {
    transform: scale(0);
    opacity: 0.5;
  }
  40% {
    transform: scale(1);
    opacity: 1;
  }
}
</style>
