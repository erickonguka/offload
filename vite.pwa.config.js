import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import { VitePWA } from 'vite-plugin-pwa'
import { resolve } from 'path'

// This builds the user-facing PWA into src-tauri/src/pwa-dist
// so Rust can include_str! the index.html
export default defineConfig({
  root: resolve(__dirname, 'pwa'),
  plugins: [
    vue(),
    VitePWA({
      registerType: 'autoUpdate',
      manifest: {
        name: 'Offload Queue',
        short_name: 'Offload',
        theme_color: '#6366f1',
        background_color: '#0f172a',
        display: 'standalone',
        icons: [
          { src: '/icon-192.png', sizes: '192x192', type: 'image/png' },
          { src: '/icon-512.png', sizes: '512x512', type: 'image/png' },
        ],
      },
    }),
  ],
  build: {
    outDir: resolve(__dirname, 'pwa/dist'),
    emptyOutDir: true,
  },
})
