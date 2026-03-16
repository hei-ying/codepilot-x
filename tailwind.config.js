module.exports = {
  content: [
    "./index.html",
    "./src/**/*.{vue,js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        'cp': {
          'primary': '#6366f1',
          'primary-dark': '#4f46e5',
          'primary-light': '#818cf8',
          'bg': {
            'primary': '#0f0f0f',
            'secondary': '#1a1a1a',
            'tertiary': '#252525',
          },
          'text': {
            'primary': '#ffffff',
            'secondary': '#a0a0a0',
            'muted': '#6b6b6b',
          },
          'border': '#333333',
          'border-light': '#404040',
          'accent': {
            'blue': '#0ea5e9',
            'purple': '#8b5cf6',
            'green': '#10b981',
          }
        }
      },
      fontFamily: {
        'mono': ['JetBrains Mono', 'Fira Code', 'Consolas', 'monospace'],
      },
    },
  },
  plugins: [],
}
