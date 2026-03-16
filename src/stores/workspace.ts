import { defineStore } from 'pinia'
import { ref, computed } from 'vue'

export interface FileNode {
  id: string
  name: string
  type: 'file' | 'directory'
  path: string
  children?: FileNode[]
  size?: number
  modifiedAt?: number
  isOpen?: boolean
  isSelected?: boolean
}

export interface Workspace {
  id: string
  name: string
  path: string
  rootNodes: FileNode[]
}

export const useWorkspaceStore = defineStore('workspace', () => {
  // State
  const workspaces = ref<Workspace[]>([])
  const currentWorkspace = ref<Workspace | null>(null)
  const selectedFiles = ref<Set<string>>(new Set())
  const openFiles = ref<FileNode[]>([])
  const activeFile = ref<FileNode | null>(null)
  const isLoading = ref(false)

  // Getters
  const rootNodes = computed(() => {
    return currentWorkspace.value?.rootNodes || []
  })

  const selectedCount = computed(() => {
    return selectedFiles.value.size
  })

  const hasWorkspace = computed(() => {
    return currentWorkspace.value !== null
  })

  // Actions
  const loadWorkspaces = async () => {
    // TODO: Load from Tauri backend
    const saved = localStorage.getItem('workspaces')
    if (saved) {
      workspaces.value = JSON.parse(saved)
    }
  }

  const saveWorkspaces = () => {
    localStorage.setItem('workspaces', JSON.stringify(workspaces.value))
  }

  const openWorkspace = async (path: string) => {
    isLoading.value = true
    try {
      // TODO: Call Tauri backend to load workspace
      const newWorkspace: Workspace = {
        id: Date.now().toString(),
        name: path.split('/').pop() || 'Workspace',
        path,
        rootNodes: [],
      }
      
      // Simulate loading files
      await new Promise(resolve => setTimeout(resolve, 500))
      
      newWorkspace.rootNodes = [
        {
          id: '1',
          name: 'src',
          type: 'directory',
          path: `${path}/src`,
          isOpen: false,
          children: [
            {
              id: '2',
              name: 'main.ts',
              type: 'file',
              path: `${path}/src/main.ts`,
              size: 1024,
              modifiedAt: Date.now(),
            },
            {
              id: '3',
              name: 'App.vue',
              type: 'file',
              path: `${path}/src/App.vue`,
              size: 2048,
              modifiedAt: Date.now(),
            },
          ],
        },
        {
          id: '4',
          name: 'package.json',
          type: 'file',
          path: `${path}/package.json`,
          size: 512,
          modifiedAt: Date.now(),
        },
        {
          id: '5',
          name: 'README.md',
          type: 'file',
          path: `${path}/README.md`,
          size: 256,
          modifiedAt: Date.now(),
        },
      ]
      
      workspaces.value.push(newWorkspace)
      currentWorkspace.value = newWorkspace
      saveWorkspaces()
    } finally {
      isLoading.value = false
    }
  }

  const closeWorkspace = (id: string) => {
    const index = workspaces.value.findIndex(w => w.id === id)
    if (index > -1) {
      workspaces.value.splice(index, 1)
      if (currentWorkspace.value?.id === id) {
        currentWorkspace.value = workspaces.value[0] || null
      }
      saveWorkspaces()
    }
  }

  const switchWorkspace = (id: string) => {
    const workspace = workspaces.value.find(w => w.id === id)
    if (workspace) {
      currentWorkspace.value = workspace
    }
  }

  const toggleNode = (node: FileNode) => {
    if (node.type === 'directory') {
      node.isOpen = !node.isOpen
      // TODO: Load children if not loaded
    }
  }

  const selectNode = (node: FileNode) => {
    if (node.type === 'file') {
      selectedFiles.value.clear()
      selectedFiles.value.add(node.path)
    }
  }

  const openFile = (node: FileNode) => {
    if (node.type !== 'file') return
    
    if (!openFiles.value.find(f => f.path === node.path)) {
      openFiles.value.push(node)
    }
    activeFile.value = node
  }

  const closeFile = (node: FileNode) => {
    const index = openFiles.value.findIndex(f => f.path === node.path)
    if (index > -1) {
      openFiles.value.splice(index, 1)
      if (activeFile.value?.path === node.path) {
        activeFile.value = openFiles.value[Math.min(index, openFiles.value.length - 1)] || null
      }
    }
  }

  const setActiveFile = (node: FileNode) => {
    activeFile.value = node
  }

  const refreshWorkspace = async () => {
    if (!currentWorkspace.value) return
    
    isLoading.value = true
    try {
      // TODO: Reload workspace from Tauri backend
      await new Promise(resolve => setTimeout(resolve, 500))
    } finally {
      isLoading.value = false
    }
  }

  const searchFiles = async (query: string): Promise<FileNode[]> => {
    // TODO: Implement file search via Tauri
    const results: FileNode[] = []
    
    const searchNode = (node: FileNode) => {
      if (node.name.toLowerCase().includes(query.toLowerCase())) {
        results.push(node)
      }
      if (node.children) {
        node.children.forEach(searchNode)
      }
    }
    
    rootNodes.value.forEach(searchNode)
    return results
  }

  return {
    workspaces,
    currentWorkspace,
    selectedFiles,
    openFiles,
    activeFile,
    isLoading,
    rootNodes,
    selectedCount,
    hasWorkspace,
    loadWorkspaces,
    openWorkspace,
    closeWorkspace,
    switchWorkspace,
    toggleNode,
    selectNode,
    openFile,
    closeFile,
    setActiveFile,
    refreshWorkspace,
    searchFiles,
  }
})
