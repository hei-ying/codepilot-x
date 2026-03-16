<template>
  <header class="chat-header">
    <div class="header-left">
      <button 
        class="action-btn"
        @click="chatStore.createNewConversation"
        title="New Chat"
      >
        <Plus :size="18" />
        <span>New Chat</span>
      </button>
    </div>
    
    <div class="header-center">
      <div v-if="chatStore.currentConversation" class="conversation-info">
        <span class="conversation-title">{{ chatStore.currentConversation.title }}</span>
      </div>
    </div>
    
    <div class="header-right">
      <button 
        class="icon-btn"
        @click="showHistory = true"
        title="History"
      >
        <Menu :size="18" />
      </button>
    </div>

    <!-- Conversation History Modal -->
    <Teleport to="body">
      <div 
        v-if="showHistory" 
        class="modal-overlay"
        @click="showHistory = false"
      >
        <div class="modal-content" @click.stop>
          <div class="modal-header">
            <h3>Conversations</h3>
            <button class="icon-btn" @click="showHistory = false">
              <X :size="18" />
            </button>
          </div>
          
          <div class="conversation-list">
            <div
              v-for="conv in chatStore.conversations"
              :key="conv.id"
              class="conversation-item"
              :class="{ active: conv.id === chatStore.currentConversation?.id }"
              @click="selectConversation(conv.id)"
            >
              <MessageSquare :size="16" />
              <span class="conversation-name">{{ conv.title }}</span>
              <button 
                class="delete-btn"
                @click.stop="deleteConversation(conv.id)"
              >
                <Trash2 :size="14" />
              </button>
            </div>
          </div>
        </div>
      </div>
    </Teleport>
  </header>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { Plus, Menu, X, MessageSquare, Trash2 } from 'lucide-vue-next'
import { useChatStore } from '../stores/chat'

const chatStore = useChatStore()
const showHistory = ref(false)

const selectConversation = (id: string) => {
  chatStore.loadConversation(id)
  showHistory.value = false
}

const deleteConversation = async (id: string) => {
  await chatStore.deleteConversation(id)
}
</script>

<style scoped>
.chat-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 16px;
  border-bottom: 1px solid var(--cp-border);
  background: var(--cp-bg-secondary);
}

.header-left,
.header-right {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 120px;
}

.header-right {
  justify-content: flex-end;
}

.header-center {
  flex: 1;
  text-align: center;
}

.action-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 14px;
  border-radius: 6px;
  border: 1px solid var(--cp-border);
  background: var(--cp-bg-tertiary);
  color: var(--cp-text-primary);
  font-size: 13px;
  cursor: pointer;
  transition: all 0.2s;
}

.action-btn:hover {
  background: var(--cp-bg-hover);
  border-color: var(--cp-border-light);
}

.icon-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 34px;
  height: 34px;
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

.conversation-info {
  display: flex;
  align-items: center;
  gap: 8px;
}

.conversation-title {
  font-size: 15px;
  font-weight: 500;
  color: var(--cp-text-primary);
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

.conversation-list {
  overflow-y: auto;
  padding: 8px;
}

.conversation-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.2s;
  color: var(--cp-text-secondary);
}

.conversation-item:hover {
  background: var(--cp-bg-tertiary);
  color: var(--cp-text-primary);
}

.conversation-item.active {
  background: var(--cp-primary);
  color: white;
}

.conversation-name {
  flex: 1;
  font-size: 14px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.delete-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  border-radius: 4px;
  border: none;
  background: transparent;
  color: currentColor;
  opacity: 0;
  cursor: pointer;
  transition: all 0.2s;
}

.conversation-item:hover .delete-btn {
  opacity: 0.6;
}

.delete-btn:hover {
  opacity: 1 !important;
  background: rgba(239, 68, 68, 0.2);
  color: var(--cp-error);
}
</style>
