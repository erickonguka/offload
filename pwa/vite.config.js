import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import { VitePWA } from 'vite-plugin-pwa'

export default defineConfig({
  plugins: [
    vue(),
    VitePWA({
      registerType: 'autoUpdate',
      workbox: {
        skipWaiting: true,
        clientsClaim: true,
        runtimeCaching: [],
        importScripts: ['/sw-custom.js'],
      },
      manifest: {
        name: 'Offload Queue',
        short_name: 'Offload',
        theme_color: '#1D4ED8',
        background_color: '#0f172a',
        display: 'standalone',
        icons: [
          { src: '/icon-192.png', sizes: '192x192', type: 'image/png' },
          { src: '/icon-512.png', sizes: '512x512', type: 'image/png' },
        ],
      },
      strategies: 'generateSW',
      injectManifest: { injectionPoint: undefined },
    }),
  ],
  server: {
    proxy: {
      '/api':  { target: 'http://localhost:3030', changeOrigin: true },
      '/ws':   { target: 'ws://localhost:3030',   ws: true },
      '/admin':{ target: 'http://localhost:3030', changeOrigin: true },
    },
  },
  build: { outDir: 'dist' },
})
