# CodePilotX Frontend

Vue 3 + TypeScript + Tauri frontend for CodePilotX - AI Coding Assistant.

## Features

- **Chat Interface**: Real-time streaming chat with markdown support
- **File Explorer**: Browse and manage workspace files
- **MCP Manager**: Manage Model Context Protocol servers
- **Skills**: Quick commands for common coding tasks
- **Settings**: Configure AI models, appearance, and behavior

## Tech Stack

- Vue 3 (Composition API)
- TypeScript
- Pinia (State Management)
- Tauri (Desktop Framework)
- Tailwind CSS
- Marked (Markdown rendering)
- Highlight.js (Code syntax highlighting)
- Lucide Vue (Icons)

## Development

```bash
# Install dependencies
npm install

# Run dev server
npm run dev

# Run with Tauri
npm run tauri:dev

# Build for production
npm run tauri:build
```

## Project Structure

```
src/
├── components/          # UI Components
│   ├── Sidebar.vue
│   ├── NavItem.vue
│   ├── ChatHeader.vue
│   ├── ChatInput.vue
│   ├── MessageList.vue
│   ├── MessageItem.vue
│   └── FileTreeNode.vue
├── views/               # Page Views
│   ├── ChatView.vue
│   ├── FileExplorer.vue
│   ├── McpManagerView.vue
│   ├── SkillsView.vue
│   └── SettingsView.vue
├── stores/              # Pinia Stores
│   ├── chat.ts
│   ├── settings.ts
│   ├── workspace.ts
│   └── index.ts
├── services/            # API Services
│   └── tauri.ts
├── App.vue
├── main.ts
├── style.css
└── vite-env.d.ts
```

## License

MIT
