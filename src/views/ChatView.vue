<template>
  <div class="chat-view">
    <ChatHeader />
    <MessageList 
      :messages="chatStore.messages"
      :loading="chatStore.isLoading"
    />
    <ChatInput 
      :disabled="chatStore.isLoading"
      @send="handleSend"
      @stop="handleStop"
    />
  </div>
</template>

<script setup lang="ts">
import { onMounted } from 'vue'
import { useChatStore } from '../stores/chat'
import ChatHeader from '../components/ChatHeader.vue'
import MessageList from '../components/MessageList.vue'
import ChatInput from '../components/ChatInput.vue'

const chatStore = useChatStore()

const handleSend = async (content: string) => {
  if (!content.trim()) return
  await chatStore.sendMessage(content)
}

const handleStop = () => {
  chatStore.stopGeneration()
}

onMounted(() => {
  chatStore.loadConversations()
})
</script>

<style scoped>
.chat-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--cp-bg-primary);
}
</style>
