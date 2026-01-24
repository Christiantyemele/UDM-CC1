// Minimal Vite config to serve the static index.html and proxy API calls to the backend during dev
import { defineConfig } from 'vite'

export default defineConfig({
  server: {
    port: 5173,
    strictPort: true,
    proxy: {
      '/api': 'http://localhost:8787',
      '/health': 'http://localhost:8787'
    }
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true
  }
})
