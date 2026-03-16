<template>
  <div class="chat-input">
    <div class="input-container">
      <div class="input-toolbar">
        <button 
          class="toolbar-btn"
          @click="attachFile"
          title="Attach file"
        >
          <Paperclip :size="18" />
        </button>
        
        <button 
          class="toolbar-btn"
          @click="showSkillsMenu = !showSkillsMenu"
          :class="{ active: showSkillsMenu }"
          title="Skills"
        >
          <Zap :size="18" />
        </button>
      </div>
      
      <div class="textarea-wrapper">
        <textarea
          ref="textareaRef"
          v-model="message"
          :placeholder="disabled ? 'AI is thinking...' : 'Type a message... (Shift+Enter for new line)'"
          :disabled="disabled"
          @keydown="handleKeydown"
          @input="autoResize"
          rows="1"
        ></textarea>
      </div>
      
      <div class="input-actions">
        <button
          v-if="disabled"
          class="send-btn stop-btn"
          @click="$emit('stop')"
          title="Stop generating"
        >
          <Square :size="18" />
        </button>
        
        <button
          v-else
          class="send-btn"
          :disabled="!canSend"
          @click="sendMessage"
          title="Send message"
        >
          <Send :size="18" />
        </button>
      </div>
    </div>
    
    <!-- Skills Menu -->
    <Transition name="slide-up">
      <div v-if="showSkillsMenu" class="skills-menu">
        <div class="skills-header">
          <span>Quick Skills</span>
          <button class="close-btn" @click="showSkillsMenu = false">
            <X :size="16" />
          </button>
        </div>
        
        <div class="skills-grid">
          <button
            v-for="skill in skills"
            :key="skill.id"
            class="skill-item"
            @click="applySkill(skill)"
          >
            <component :is="skill.icon" :size="18" />
            <div class="skill-info">
              <span class="skill-name">{{ skill.name }}</span>
              <span class="skill-desc">{{ skill.description }}</span>
            </div>
          </button>
        </div>
      </div>
    </Transition>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, nextTick, onMounted } from 'vue'
import { Send, Paperclip, Zap, X, Square, FileCode, Terminal, Search, Wand2, Bug, BookOpen, FileText } from 'lucide-vue-next'

const props = defineProps<{
  disabled: boolean
}>()

const emit = defineEmits<{
  (e: 'send', message: string): void
  (e: 'stop'): void
}>()

const message = ref('')
const textareaRef = ref<HTMLTextAreaElement>()
const showSkillsMenu = ref(false)

const canSend = computed(() => message.value.trim().length > 0)

const skills = [
  { id: 'explain', name: 'Explain Code', description: 'Explain what code does', icon: BookOpen },
  { id: 'refactor', name: 'Refactor', description: 'Improve code structure', icon: Wand2 },
  { id: 'debug', name: 'Debug', description: 'Find and fix bugs', icon: Bug },
  { id: 'test', name: 'Write Tests', description: 'Generate unit tests', icon: FileText },
  { id: 'search', name: 'Code Search', description: 'Search code patterns', icon: Search },
  { id: 'terminal', name: 'Terminal', description: 'Execute commands', icon: Terminal },
  { id: 'snippet', name: 'Code Snippet', description: 'Generate code snippets', icon: FileCode },
]

const autoResize = () => {
  const textarea = textareaRef.value
  if (!textarea) return
  
  textarea.style.height = 'auto'
  const maxHeight = 200
  const newHeight = Math.min(textarea.scrollHeight, maxHeight)
  textarea.style.height = newHeight + 'px'
}

const handleKeydown = (e: KeyboardEvent) => {
  if (e.key === 'Enter' && !e.shiftKey) {
    e.preventDefault()
    if (canSend.value && !props.disabled) {
      sendMessage()
    }
  }
}

const sendMessage = () => {
  if (!canSend.value || props.disabled) return
  
  emit('send', message.value.trim())
  message.value = ''
  
  nextTick(() => {
    if (textareaRef.value) {
      textareaRef.value.style.height = 'auto'
    }
  })
}

const applySkill = (skill: typeof skills[0]) => {
  const skillPrompts: Record<string, string> = {
    explain: 'Please explain this code:\n\n```\n\n```',
    refactor: 'Please refactor this code to improve its structure and readability:\n\n```\n\n```',
    debug: 'Please help me debug this code. It has the following error:\n\n',
    test: 'Please write unit tests for this code:\n\n```\n\n```',
    search: 'Search for: ',
    terminal: 'Please run this command and explain the output:\n\n```bash\n\n```',
    snippet: 'Generate a code snippet for: ',
  }
  
  message.value = skillPrompts[skill.id] || ''
  showSkillsMenu.value = false
  nextTick(() => {
    textareaRef.value?.focus()
    autoResize()
  })
}

const attachFile = () => {
  // TODO: Implement file attachment
  console.log('Attach file')
}

onMounted(() => {
  textareaRef.value?.focus()
})
</script>

<style scoped>
.chat-input {
  padding: 16px;
  background: var(--cp-bg-secondary);
  border-top: 1px solid var(--cp-border);
  position: relative;
}

.input-container {
  display: flex;
  flex-direction: column;
  gap: 8px;
  background: var(--cp-bg-tertiary);
  border: 1px solid var(--cp-border);
  border-radius: 12px;
  padding: 12px;
  transition: border-color 0.2s;
}

.input-container:focus-within {
  border-color: var(--cp-primary);
}

.input-toolbar {
  display: flex;
  gap: 8px;
}

.toolbar-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border-radius: 6px;
  border: none;
  background: transparent;
  color: var(--cp-text-secondary);
  cursor: pointer;
  transition: all 0.2s;
}

.toolbar-btn:hover {
  background: var(--cp-bg-hover);
  color: var(--cp-text-primary);
}

.toolbar-btn.active {
  background: var(--cp-primary);
  color: white;
}

.textarea-wrapper {
  display: flex;
}

textarea {
  flex: 1;
  background: transparent;
  border: none;
  color: var(--cp-text-primary);
  font-size: 14px;
  line-height: 1.5;
  resize: none;
  min-height: 24px;
  max-height: 200px;
  font-family: inherit;
}

textarea:focus {
  outline: none;
}

textarea::placeholder {
  color: var(--cp-text-muted);
}

textarea:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.input-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}

.send-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  border-radius: 8px;
  border: none;
  background: var(--cp-primary);
  color: white;
  cursor: pointer;
  transition: all 0.2s;
}

.send-btn:hover:not(:disabled) {
  background: var(--cp-primary-dark);
}

.send-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.stop-btn {
  background: var(--cp-error);
}

.stop-btn:hover {
  background: #dc2626;
}

/* Skills Menu */
.skills-menu {
  position: absolute;
  bottom: 100%;
  left: 16px;
  right: 16px;
  margin-bottom: 8px;
  background: var(--cp-bg-secondary);
  border: 1px solid var(--cp-border);
  border-radius: 12px;
  padding: 16px;
  box-shadow: 0 -4px 20px rgba(0, 0, 0, 0.3);
  z-index: 10;
}

.skills-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 12px;
}

.skills-header span {
  font-size: 14px;
  font-weight: 600;
  color: var(--cp-text-primary);
}

.close-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  border-radius: 4px;
  border: none;
  background: transparent;
  color: var(--cp-text-secondary);
  cursor: pointer;
}

.close-btn:hover {
  background: var(--cp-bg-tertiary);
  color: var(--cp-text-primary);
}

.skills-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
  gap: 8px;
}

.skill-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px;
  border-radius: 8px;
  border: 1px solid var(--cp-border);
  background: var(--cp-bg-tertiary);
  color: var(--cp-text-primary);
  cursor: pointer;
  transition: all 0.2s;
  text-align: left;
}

.skill-item:hover {
  background: var(--cp-bg-hover);
  border-color: var(--cp-primary);
}

.skill-info {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.skill-name {
  font-size: 13px;
  font-weight: 500;
}

.skill-desc {
  font-size: 11px;
  color: var(--cp-text-muted);
}

/* Slide animation */
.slide-up-enter-active,
.slide-up-leave-active {
  transition: all 0.2s ease;
}

.slide-up-enter-from,
.slide-up-leave-to {
  opacity: 0;
  transform: translateY(10px);
}
</style>
