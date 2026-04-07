import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

const tauriHost = process.env.TAURI_DEV_HOST

export default defineConfig({
  plugins: [vue()],
  base: './', // Use relative paths so it works at /admin or anywhere
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: tauriHost || '0.0.0.0',
    hmr: tauriHost ? { protocol: 'ws', host: tauriHost, port: 1421 } : true,
    watch: { ignored: ['**/src-tauri/**'] },
    proxy: {
      '/api': { target: 'http://127.0.0.1:3030', changeOrigin: true },
      '/ws':  { target: 'ws://127.0.0.1:3030', ws: true },
    },
  },
  build: {
    rollupOptions: {
      external: (id) =>
        id.startsWith('@tauri-apps/') && !process.env.TAURI_ENV_TARGET_TRIPLE,
    },
  },
})
