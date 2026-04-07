// Custom SW additions — merged by vite-plugin-pwa via importScripts or injectManifest
// Handle notification clicks — focus the PWA tab
self.addEventListener('notificationclick', (event) => {
  event.notification.close()
  event.waitUntil(
    clients.matchAll({ type: 'window', includeUncontrolled: true }).then((list) => {
      for (const client of list) {
        if ('focus' in client) return client.focus()
      }
      if (clients.openWindow) return clients.openWindow('/')
    })
  )
})

// Listen for messages from the page to show notifications via SW
self.addEventListener('message', (event) => {
  if (event.data?.type === 'SHOW_NOTIFICATION') {
    const { title, body, tag } = event.data
    event.waitUntil(
      self.registration.showNotification(title, {
        body,
        tag: tag || 'offload-queue',
        renotify: true,
        icon: '/icon-192.png',
        badge: '/icon-192.png',
        vibrate: [400, 100, 400, 100, 400],
      })
    )
  }
})
