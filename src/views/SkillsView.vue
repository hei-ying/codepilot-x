<template>
  <div class="skills-view">
    <div class="skills-header">
      <h1>Skills</h1>
    </div>

    <div class="skills-content">
      <div class="skills-categories">
        <button
          v-for="cat in categories"
          :key="cat.id"
          class="category-btn"
          :class="{ active: activeCategory === cat.id }"
          @click="activeCategory = cat.id"
        >
          {{ cat.name }}
        </button>
      </div>

      <div class="skills-grid">
        <div
          v-for="skill in filteredSkills"
          :key="skill.id"
          class="skill-card"
          :class="{ enabled: skill.enabled }"
          @click="executeSkill(skill)"
        >
          <div class="skill-icon">
            <component :is="getIcon(skill.icon)" :size="24" />
          </div>
          
          <div class="skill-content">
            <div class="skill-header">
              <span class="skill-name">{{ skill.name }}</span>
              <span v-if="skill.enabled" class="badge badge-enabled">Enabled</span>
            </div>
            
            <p class="skill-description">{{ skill.description }}</p>
          </div>
          
          <ChevronRight class="skill-arrow" :size="18" />
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import {
  ChevronRight,
  FileCode,
  Terminal,
  Search,
  Wand2,
  Bug,
  BookOpen,
  FileText,
  GitBranch,
  Database,
  Globe,
  Shield,
  Zap,
  MessageSquare,
  type LucideIcon,
} from 'lucide-vue-next'

interface Skill {
  id: string
  name: string
  description: string
  category: string
  icon: string
  enabled: boolean
  command: string
}

const categories = [
  { id: 'all', name: 'All' },
  { id: 'code', name: 'Code' },
  { id: 'debug', name: 'Debug' },
  { id: 'docs', name: 'Docs' },
  { id: 'git', name: 'Git' },
  { id: 'system', name: 'System' },
]

const activeCategory = ref('all')

const skills = ref<Skill[]>([
  {
    id: 'explain',
    name: 'Explain Code',
    description: 'Get detailed explanations of code snippets or entire files',
    category: 'code',
    icon: 'BookOpen',
    enabled: true,
    command: '/explain',
  },
  {
    id: 'refactor',
    name: 'Refactor',
    description: 'Improve code structure, naming, and best practices',
    category: 'code',
    icon: 'Wand2',
    enabled: true,
    command: '/refactor',
  },
  {
    id: 'generate-tests',
    name: 'Generate Tests',
    description: 'Create unit tests for your functions and classes',
    category: 'code',
    icon: 'FileText',
    enabled: true,
    command: '/test',
  },
  {
    id: 'debug',
    name: 'Debug',
    description: 'Analyze errors and suggest fixes',
    category: 'debug',
    icon: 'Bug',
    enabled: true,
    command: '/debug',
  },
  {
    id: 'code-review',
    name: 'Code Review',
    description: 'Get AI-powered code review feedback',
    category: 'code',
    icon: 'FileCode',
    enabled: false,
    command: '/review',
  },
  {
    id: 'terminal',
    name: 'Terminal Assistant',
    description: 'Get help with shell commands and terminal operations',
    category: 'system',
    icon: 'Terminal',
    enabled: true,
    command: '/terminal',
  },
  {
    id: 'search',
    name: 'Code Search',
    description: 'Search for patterns across your codebase',
    category: 'code',
    icon: 'Search',
    enabled: true,
    command: '/search',
  },
  {
    id: 'git-commit',
    name: 'Git Commit',
    description: 'Generate meaningful commit messages',
    category: 'git',
    icon: 'GitBranch',
    enabled: true,
    command: '/commit',
  },
  {
    id: 'git-pr',
    name: 'Pull Request',
    description: 'Generate PR descriptions from changes',
    category: 'git',
    icon: 'GitBranch',
    enabled: false,
    command: '/pr',
  },
  {
    id: 'docs',
    name: 'Documentation',
    description: 'Generate documentation for your code',
    category: 'docs',
    icon: 'BookOpen',
    enabled: true,
    command: '/docs',
  },
  {
    id: 'sql',
    name: 'SQL Assistant',
    description: 'Get help with database queries and schema',
    category: 'system',
    icon: 'Database',
    enabled: false,
    command: '/sql',
  },
  {
    id: 'api',
    name: 'API Tester',
    description: 'Test and explore APIs',
    category: 'system',
    icon: 'Globe',
    enabled: false,
    command: '/api',
  },
  {
    id: 'security',
    name: 'Security Check',
    description: 'Scan code for security vulnerabilities',
    category: 'code',
    icon: 'Shield',
    enabled: false,
    command: '/security',
  },
  {
    id: 'snippet',
    name: 'Code Snippets',
    description: 'Generate code snippets for common patterns',
    category: 'code',
    icon: 'Zap',
    enabled: true,
    command: '/snippet',
  },
  {
    id: 'chat',
    name: 'Free Chat',
    description: 'General conversation and questions',
    category: 'docs',
    icon: 'MessageSquare',
    enabled: true,
    command: '/chat',
  },
])

const filteredSkills = computed(() => {
  if (activeCategory.value === 'all') {
    return skills.value
  }
  return skills.value.filter(s => s.category === activeCategory.value)
})

const iconMap: Record<string, LucideIcon> = {
  FileCode,
  Terminal,
  Search,
  Wand2,
  Bug,
  BookOpen,
  FileText,
  GitBranch,
  Database,
  Globe,
  Shield,
  Zap,
  MessageSquare,
}

const getIcon = (iconName: string) => {
  return iconMap[iconName] || Zap
}

const executeSkill = (skill: Skill) => {
  // TODO: Call Tauri backend to execute skill
  console.log('Executing skill:', skill.command)
}
</script>

<style scoped>
.skills-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--cp-bg-primary);
}

.skills-header {
  padding: 16px 24px;
  border-bottom: 1px solid var(--cp-border);
}

.skills-header h1 {
  margin: 0;
  font-size: 24px;
  font-weight: 600;
}

.skills-content {
  flex: 1;
  overflow-y: auto;
  padding: 24px;
}

.skills-categories {
  display: flex;
  gap: 8px;
  margin-bottom: 24px;
  flex-wrap: wrap;
}

.category-btn {
  padding: 6px 16px;
  border-radius: 20px;
  border: 1px solid var(--cp-border);
  background: var(--cp-bg-secondary);
  color: var(--cp-text-secondary);
  font-size: 13px;
  cursor: pointer;
  transition: all 0.2s;
}

.category-btn:hover {
  background: var(--cp-bg-tertiary);
  color: var(--cp-text-primary);
}

.category-btn.active {
  background: var(--cp-primary);
  border-color: var(--cp-primary);
  color: white;
}

.skills-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
  gap: 16px;
}

.skill-card {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 16px;
  background: var(--cp-bg-secondary);
  border: 1px solid var(--cp-border);
  border-radius: 10px;
  cursor: pointer;
  transition: all 0.2s;
}

.skill-card:hover {
  border-color: var(--cp-primary);
  background: var(--cp-bg-tertiary);
  transform: translateY(-2px);
}

.skill-card.enabled {
  border-color: var(--cp-success);
}

.skill-icon {
  width: 44px;
  height: 44px;
  border-radius: 10px;
  background: var(--cp-bg-tertiary);
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--cp-primary);
  flex-shrink: 0;
}

.skill-card:hover .skill-icon {
  background: var(--cp-primary);
  color: white;
}

.skill-content {
  flex: 1;
  min-width: 0;
}

.skill-header {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 4px;
}

.skill-name {
  font-weight: 500;
  font-size: 14px;
}

.badge {
  font-size: 10px;
  padding: 2px 6px;
  border-radius: 4px;
  font-weight: 500;
}

.badge-enabled {
  background: rgba(34, 197, 94, 0.2);
  color: var(--cp-success);
}

.skill-description {
  margin: 0;
  font-size: 13px;
  color: var(--cp-text-muted);
  line-height: 1.4;
}

.skill-arrow {
  color: var(--cp-text-muted);
  opacity: 0;
  transition: all 0.2s;
}

.skill-card:hover .skill-arrow {
  opacity: 1;
  transform: translateX(4px);
}
</style>
