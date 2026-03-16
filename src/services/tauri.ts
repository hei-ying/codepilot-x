import { invoke } from '@tauri-apps/api/tauri'

// Chat Commands
export async function sendChatMessage(
  message: string,
  conversationId: string,
  model?: string
): Promise<AsyncGenerator<string, void, unknown>> {
  // TODO: Implement streaming response
  const response = await invoke<string>('send_chat_message', {
    message,
    conversationId,
    model,
  })
  
  // Return a mock async generator for now
  async function* streamResponse(): AsyncGenerator<string, void, unknown> {
    const chunks = response.split(' ')
    for (const chunk of chunks) {
      yield chunk + ' '
      await new Promise(resolve => setTimeout(resolve, 50))
    }
  }
  
  return streamResponse()
}

export async function stopChatGeneration(conversationId: string): Promise<void> {
  await invoke('stop_chat_generation', { conversationId })
}

// MCP Commands
export interface McpServer {
  id: string
  name: string
  command: string
  args: string[]
  env: Record<string, string>
  enabled: boolean
  status: 'connected' | 'disconnected' | 'error'
  tools?: McpTool[]
}

export interface McpTool {
  name: string
  description: string
  parameters: Record<string, unknown>
}

export async function listMcpServers(): Promise<McpServer[]> {
  return await invoke<McpServer[]>('list_mcp_servers')
}

export async function addMcpServer(server: Omit<McpServer, 'id' | 'status'>): Promise<McpServer> {
  return await invoke<McpServer>('add_mcp_server', { server })
}

export async function updateMcpServer(id: string, updates: Partial<McpServer>): Promise<McpServer> {
  return await invoke<McpServer>('update_mcp_server', { id, updates })
}

export async function deleteMcpServer(id: string): Promise<void> {
  await invoke('delete_mcp_server', { id })
}

export async function testMcpServer(id: string): Promise<{ success: boolean; error?: string }> {
  return await invoke<{ success: boolean; error?: string }>('test_mcp_server', { id })
}

export async function callMcpTool(
  serverId: string,
  toolName: string,
  params: Record<string, unknown>
): Promise<unknown> {
  return await invoke('call_mcp_tool', {
    serverId,
    toolName,
    params,
  })
}

// Skills Commands
export interface Skill {
  id: string
  name: string
  description: string
  icon?: string
  command: string
  enabled: boolean
}

export async function listSkills(): Promise<Skill[]> {
  return await invoke<Skill[]>('list_skills')
}

export async function executeSkill(skillId: string, params: Record<string, unknown>): Promise<unknown> {
  return await invoke('execute_skill', { skillId, params })
}

// Workspace Commands
export async function openWorkspace(path: string): Promise<void> {
  await invoke('open_workspace', { path })
}

export async function readFile(path: string): Promise<string> {
  return await invoke<string>('read_file', { path })
}

export async function writeFile(path: string, content: string): Promise<void> {
  await invoke('write_file', { path, content })
}

export async function listDirectory(path: string): Promise<Array<{
  name: string
  type: 'file' | 'directory'
  size?: number
  modifiedAt?: number
}>> {
  return await invoke('list_directory', { path })
}

export async function searchFiles(path: string, query: string): Promise<string[]> {
  return await invoke<string[]>('search_files', { path, query })
}

// Settings Commands
export async function getSettings(): Promise<Record<string, unknown>> {
  return await invoke<Record<string, unknown>>('get_settings')
}

export async function updateSettings(settings: Record<string, unknown>): Promise<void> {
  await invoke('update_settings', { settings })
}

// Model Commands
export interface ModelProvider {
  id: string
  name: string
  enabled: boolean
  apiKey?: string
  baseUrl?: string
  models: string[]
}

export async function listModelProviders(): Promise<ModelProvider[]> {
  return await invoke<ModelProvider[]>('list_model_providers')
}

export async function updateModelProvider(
  id: string,
  updates: Partial<ModelProvider>
): Promise<void> {
  await invoke('update_model_provider', { id, updates })
}

// Events
export function setupEventListeners(callbacks: {
  onStreamChunk?: (chunk: string) => void
  onStreamEnd?: () => void
  onStreamError?: (error: string) => void
  onMcpStatusChange?: (serverId: string, status: string) => void
}) {
  // TODO: Setup Tauri event listeners
  // import { listen } from '@tauri-apps/api/event'
  // listen('chat:stream_chunk', (event) => callbacks.onStreamChunk?.(event.payload))
  // listen('chat:stream_end', () => callbacks.onStreamEnd?.())
  // listen('chat:stream_error', (event) => callbacks.onStreamError?.(event.payload))
  // listen('mcp:status_change', (event) => callbacks.onMcpStatusChange?.(event.payload.serverId, event.payload.status))
}
