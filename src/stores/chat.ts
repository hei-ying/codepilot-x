import { defineStore } from 'pinia'
import { ref, computed } from 'vue'

export interface ChatMessage {
  id: string
  role: 'user' | 'assistant' | 'system'
  content: string
  timestamp: number
  metadata?: {
    model?: string
    tokens?: number
    latency?: number
  }
}

export interface Conversation {
  id: string
  title: string
  messages: ChatMessage[]
  createdAt: number
  updatedAt: number
  model?: string
}

export const useChatStore = defineStore('chat', () => {
  // State
  const conversations = ref<Conversation[]>([])
  const currentConversation = ref<Conversation | null>(null)
  const isLoading = ref(false)
  const currentStreamingMessage = ref('')

  // Getters
  const messages = computed(() => {
    return currentConversation.value?.messages || []
  })

  const hasActiveConversation = computed(() => {
    return currentConversation.value !== null
  })

  // Actions
  const loadConversations = async () => {
    // TODO: Load from Tauri backend
    const saved = localStorage.getItem('conversations')
    if (saved) {
      conversations.value = JSON.parse(saved)
    }
  }

  const saveConversations = () => {
    localStorage.setItem('conversations', JSON.stringify(conversations.value))
  }

  const createNewConversation = () => {
    const newConversation: Conversation = {
      id: Date.now().toString(),
      title: 'New Conversation',
      messages: [],
      createdAt: Date.now(),
      updatedAt: Date.now(),
    }
    conversations.value.unshift(newConversation)
    currentConversation.value = newConversation
    saveConversations()
  }

  const loadConversation = (id: string) => {
    const conversation = conversations.value.find(c => c.id === id)
    if (conversation) {
      currentConversation.value = conversation
    }
  }

  const deleteConversation = async (id: string) => {
    const index = conversations.value.findIndex(c => c.id === id)
    if (index > -1) {
      conversations.value.splice(index, 1)
      if (currentConversation.value?.id === id) {
        currentConversation.value = conversations.value[0] || null
      }
      saveConversations()
    }
  }

  const generateTitle = (content: string): string => {
    const maxLength = 40
    const cleanContent = content.trim().split('\n')[0]
    if (cleanContent.length <= maxLength) {
      return cleanContent
    }
    return cleanContent.substring(0, maxLength) + '...'
  }

  const sendMessage = async (content: string) => {
    if (!currentConversation.value) {
      createNewConversation()
    }

    const conversation = currentConversation.value!
    
    // Add user message
    const userMessage: ChatMessage = {
      id: Date.now().toString(),
      role: 'user',
      content,
      timestamp: Date.now(),
    }
    conversation.messages.push(userMessage)
    
    // Update title if first message
    if (conversation.messages.length === 1) {
      conversation.title = generateTitle(content)
    }
    
    conversation.updatedAt = Date.now()
    saveConversations()

    // Send to AI
    isLoading.value = true
    currentStreamingMessage.value = ''

    try {
      // TODO: Call Tauri backend for AI response
      // For now, simulate streaming response
      await simulateStreamingResponse(conversation)
    } catch (error) {
      console.error('Failed to send message:', error)
      const errorMessage: ChatMessage = {
        id: Date.now().toString(),
        role: 'assistant',
        content: 'Sorry, I encountered an error. Please try again.',
        timestamp: Date.now(),
      }
      conversation.messages.push(errorMessage)
    } finally {
      isLoading.value = false
      currentStreamingMessage.value = ''
      conversation.updatedAt = Date.now()
      saveConversations()
    }
  }

  const simulateStreamingResponse = async (conversation: Conversation) => {
    const responseText = `I'm a simulated response. In the actual implementation, this would stream from the Tauri backend which connects to various LLM providers.

Here's some example code:

\`\`\`typescript
function greet(name: string): string {
  return \`Hello, \${name}!\`;
}

console.log(greet('World'));
\`\`\`

This demonstrates the streaming capability and code block rendering.`

    const assistantMessage: ChatMessage = {
      id: Date.now().toString(),
      role: 'assistant',
      content: '',
      timestamp: Date.now(),
    }
    conversation.messages.push(assistantMessage)

    const chunks = responseText.split(' ')
    for (const chunk of chunks) {
      await new Promise(resolve => setTimeout(resolve, 50))
      currentStreamingMessage.value += chunk + ' '
      assistantMessage.content = currentStreamingMessage.value
    }
  }

  const stopGeneration = () => {
    // TODO: Implement stop generation via Tauri
    isLoading.value = false
  }

  const clearMessages = () => {
    if (currentConversation.value) {
      currentConversation.value.messages = []
      saveConversations()
    }
  }

  return {
    conversations,
    currentConversation,
    isLoading,
    currentStreamingMessage,
    messages,
    hasActiveConversation,
    loadConversations,
    createNewConversation,
    loadConversation,
    deleteConversation,
    sendMessage,
    stopGeneration,
    clearMessages,
  }
})
