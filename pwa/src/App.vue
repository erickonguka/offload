<template>
  <div class="app">

    <!-- JOIN SCREEN -->
    <div v-if="view === 'join'" class="screen">
      <header class="pwa-header">
        <div class="logo"><span class="lm">Q</span><span class="lt">OFFLOAD</span></div>
        <div class="hdr-right">
          <span class="hdr-clock">{{ clock }}</span>
          <span class="live-dot" :class="{ on: wsConnected }" />
          <span class="live-lbl">{{ wsConnected ? 'LIVE' : 'CONNECTING…' }}</span>
        </div>
      </header>

      <div class="content">
        <div class="page-title">
          <h1>Join the Queue</h1>
          <p>Select a service and fill in your details</p>
        </div>

        <div v-if="queue.length" class="status-bar">
          <span><strong>{{ queue.length }}</strong> waiting</span>
          <span v-if="currentServing">Now serving <strong>#{{ currentServing }}</strong></span>
        </div>

        <form @submit.prevent="join" class="join-form">
          <div class="field">
            <label>SELECT SERVICE</label>
            <div class="svc-grid">
              <button
                v-for="s in services" :key="s" type="button"
                class="svc-chip" :class="{ active: service === s }"
                @click="selectService(s)"
              >{{ s }}</button>
            </div>
          </div>

          <div class="field">
            <label>YOUR NAME <span class="req">*</span></label>
            <input v-model="name" placeholder="Enter your full name" required autocomplete="name" />
          </div>

          <div v-if="config.phone_enabled" class="field">
            <label>PHONE NUMBER <span v-if="config.phone_required" class="req">*</span></label>
            <input v-model="phone" type="tel" placeholder="e.g. 0712345678" :required="config.phone_required" autocomplete="tel" />
          </div>

          <template v-if="service && serviceFields.length">
            <div v-for="f in serviceFields" :key="f.name" class="field">
              <label>{{ f.label.toUpperCase() }} <span v-if="f.required" class="req">*</span></label>
              <input v-if="f.kind === 'text'" v-model="fieldValues[f.name]" :placeholder="f.label" :required="f.required" />
              <input v-else-if="f.kind === 'link'" v-model="fieldValues[f.name]" type="url" placeholder="https://…" :required="f.required" />
              <div v-else-if="f.kind === 'image'" class="file-input-wrap">
                <label class="file-label" :for="`field-${f.name}`">
                  <svg class="file-icon" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18" rx="1"/><circle cx="8.5" cy="8.5" r="1.5"/><polyline points="21 15 16 10 5 21"/></svg>
                  {{ fieldValues[f.name]?.name ?? 'Choose image…' }}
                </label>
                <input :id="`field-${f.name}`" type="file" accept="image/*" class="file-hidden" @change="handleFile(f.name, $event)" :required="f.required" />
              </div>
              <div v-else-if="f.kind === 'file'" class="file-input-wrap">
                <label class="file-label" :for="`field-${f.name}`">
                  <svg class="file-icon" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21.44 11.05l-9.19 9.19a6 6 0 0 1-8.49-8.49l9.19-9.19a4 4 0 0 1 5.66 5.66l-9.2 9.19a2 2 0 0 1-2.83-2.83l8.49-8.48"/></svg>
                  {{ fieldValues[f.name]?.name ?? 'Choose file…' }}
                </label>
                <input :id="`field-${f.name}`" type="file" class="file-hidden" @change="handleFile(f.name, $event)" :required="f.required" />
              </div>
            </div>
          </template>

          <p v-if="error" class="error-bar"><span class="ei">!</span>{{ error }}</p>

          <button type="submit" class="join-btn" :disabled="loading || !service || !name.trim()">
            <span v-if="loading" class="spinner" />
            {{ loading ? 'JOINING…' : 'GET MY TICKET' }}
          </button>
        </form>
      </div>
    </div>

    <!-- TICKET SCREEN -->
    <div v-else-if="view === 'ticket' && ticket" class="screen">
      <header class="pwa-header">
        <div class="logo"><span class="lm">Q</span><span class="lt">OFFLOAD</span></div>
        <div class="hdr-right">
          <span class="hdr-clock">{{ clock }}</span>
          <span class="live-dot" :class="{ on: wsConnected }" />
          <span class="live-lbl">{{ wsConnected ? 'LIVE' : 'RECONNECTING…' }}</span>
        </div>
      </header>

      <!-- Alert banners -->
      <div v-if="ticket.status === 'called'" class="alert-banner called">
        <svg class="alert-icon" width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9"/><path d="M13.73 21a2 2 0 0 1-3.46 0"/></svg>
        <div class="alert-body">
          <strong>IT'S YOUR TURN, {{ firstName }}!</strong>
          <span>Please proceed to <strong>{{ ticket.terminal_name || 'the counter' }}</strong> now</span>
        </div>
      </div>
      <div v-else-if="position === 1" class="alert-banner next">
        <svg class="alert-icon" width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>
        <div class="alert-body">
          <strong>YOU'RE ALMOST UP, {{ firstName }}!</strong>
          <span>One person ahead — get ready</span>
        </div>
      </div>

      <div class="content">
        <!-- Ticket card -->
        <div class="ticket-card" :class="ticket.status">
          <div class="tc-header">
            <div class="tc-meta">
              <span class="tc-label">TICKET</span>
              <span class="tc-svc-tag">{{ ticket.service }}</span>
            </div>
            <div class="tc-num">{{ ticket.number }}</div>
          </div>

          <div class="tc-person">
            <span class="tc-person-name">{{ ticket.name }}</span>
          </div>

          <div class="tc-status-row" :class="ticket.status">
            <span class="ts-dot" />
            <span class="ts-text">
              <template v-if="ticket.status === 'waiting'">
                <template v-if="position === 0">You're next!</template>
                <template v-else><strong>{{ position }}</strong> {{ position === 1 ? 'person' : 'people' }} ahead of you</template>
              </template>
              <template v-else-if="ticket.status === 'called'">
                Proceed to <strong>{{ ticket.terminal_name }}</strong>
              </template>
              <template v-else>Done — thank you, {{ firstName }}!</template>
            </span>
          </div>

          <div v-if="currentServing && ticket.status === 'waiting'" class="ns-row">
            <span class="ns-lbl">NOW SERVING</span>
            <span class="ns-num">#{{ currentServing }}</span>
          </div>
        </div>

        <!-- Queue flow -->
        <div v-if="ticket.status === 'waiting'" class="queue-flow">
          <div class="qf-head">
            <span class="qf-label">YOUR POSITION</span>
            <span class="qf-pos">{{ position === 0 ? 'NEXT' : position + ' ahead' }}</span>
          </div>

          <!-- Progress bar -->
          <div class="qf-bar-wrap">
            <div class="qf-bar-track">
              <div class="qf-bar-fill" :style="{ width: qfProgress + '%' }" />
            </div>
            <div class="qf-bar-labels">
              <span>Joined</span>
              <span>Next</span>
              <span>Served</span>
            </div>
          </div>

          <!-- Est. wait -->
          <div v-if="position > 0" class="qf-wait">
            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg>
            Est. wait: <strong>~{{ estWait }} min</strong>
          </div>

          <!-- Compact ahead list -->
          <div v-if="position > 0" class="qf-ahead">
            <div v-for="(t, i) in queueAhead.slice(0, 4)" :key="t.id" class="qf-row" :class="{ 'qf-row-first': i === 0 }">
              <span class="qf-row-num">#{{ t.number }}</span>
              <span class="qf-row-svc">{{ t.service }}</span>
              <span v-if="i === 0" class="qf-row-tag">UP NEXT</span>
            </div>
            <div v-if="queueAhead.length > 4" class="qf-more">+{{ queueAhead.length - 4 }} more waiting</div>
          </div>

          <!-- You're next -->
          <div v-if="position === 0" class="qf-next-up">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>
            <span>You're next, <strong>{{ firstName }}</strong>! Stay close.</span>
          </div>
        </div>

        <button class="leave-btn" @click="reset">Leave Queue</button>

        <!-- Rating -->
        <div v-if="ticket.status === 'called' || ticket.status === 'done'" class="rating-card">
          <div v-if="!rated">
            <p class="rating-title">How was your experience?</p>
            <div class="stars">
              <button v-for="n in 5" :key="n" class="star" :class="{ active: hoverRating >= n || (!hoverRating && pendingRating >= n) }" @mouseenter="hoverRating = n" @mouseleave="hoverRating = 0" @click="submitRating(n)">
                <svg width="28" height="28" viewBox="0 0 24 24" fill="currentColor"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
              </button>
            </div>
          </div>
          <div v-else class="rating-thanks">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><polyline points="20 6 9 17 4 12"/></svg>
            Thanks for your feedback!
          </div>
        </div>
      </div>
    </div>

    <!-- Server down overlay -->
    <div v-if="serverDown" class="server-down-overlay">
      <div class="sd-card">
        <svg width="40" height="40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5"><circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg>
        <h2>Queue Offline</h2>
        <p>The queue server has stopped or is unreachable. Please wait for the host to restart it.</p>
        <button class="sd-btn" @click="reconnect">Try Reconnect</button>
      </div>
    </div>

    <!-- Notification permission prompt -->
    <div v-if="showNotifPrompt" class="notif-prompt">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9"/><path d="M13.73 21a2 2 0 0 1-3.46 0"/></svg>
      <span>Enable notifications to be alerted when it's your turn</span>
      <button @click="requestNotifPermission">ENABLE</button>
      <button class="notif-dismiss" @click="showNotifPrompt = false">&#x2715;</button>
    </div>

    <!-- Reconnecting toast -->
    <div v-if="!wsConnected && view === 'ticket'" class="toast">! Reconnecting…</div>
  </div>
</template>

<script setup>
import { ref, computed, onMounted, onUnmounted, watch } from 'vue'

const view           = ref('join')
const name           = ref('')
const phone          = ref('')
const config         = ref({ phone_enabled: true, phone_required: false })
const service        = ref('')
const services       = ref([])
const allFields      = ref({})
const fieldValues    = ref({})
const queue          = ref([])
const ticket         = ref(null)
const currentServing = ref(null)
const error          = ref('')
const loading        = ref(false)
const wsConnected    = ref(false)
const showNotifPrompt = ref(false)
const serverDown     = ref(false)
let wsFailCount      = 0
const clock          = ref('')
let clockTimer       = null
function updateClock() {
  const now = new Date()
  clock.value = now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
}
let ws = null
let prevPosition     = null

const apiHost = computed(() => location.host)

function generateUUID() {
  if (typeof crypto !== 'undefined' && crypto.randomUUID) return crypto.randomUUID()
  return ([1e7]+-1e3+-4e3+-8e3+-1e11).replace(/[018]/g, c =>
    (c ^ crypto.getRandomValues(new Uint8Array(1))[0] & 15 >> c / 4).toString(16)
  )
}

const getDeviceId = () => {
  let id = localStorage.getItem('offload_device_id')
  if (!id) { id = generateUUID(); localStorage.setItem('offload_device_id', id) }
  return id
}

const serviceFields = computed(() =>
  service.value && allFields.value[service.value] ? allFields.value[service.value] : []
)

const firstName = computed(() => {
  if (!ticket.value?.name) return ''
  return ticket.value.name.split(' ')[0]
})

const position = computed(() => {
  if (!ticket.value || ticket.value.status !== 'waiting') return 0
  return queue.value.filter(t => t.number < ticket.value.number && t.status === 'waiting').length
})

const queueAhead = computed(() => {
  if (!ticket.value) return []
  return queue.value.filter(t => t.number < ticket.value.number && t.status === 'waiting')
    .sort((a, b) => a.number - b.number)
})

const estWait = computed(() => Math.max(1, position.value * 3))

const qfProgress = computed(() => {
  if (!ticket.value) return 0
  const total = queue.value.filter(t => t.status === 'waiting').length
  if (!total) return 95
  return Math.round(Math.max(5, Math.min(92, (1 - (position.value / total)) * 100)))
})

const rating        = ref(0)
const hoverRating   = ref(0)
const pendingRating = ref(0)
const rated         = ref(false)

async function submitRating(n) {
  pendingRating.value = n
  try {
    await fetch(`${location.protocol}//${apiHost.value}/api/rate/${ticket.value.id}`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ rating: n }),
    })
    rated.value = true
  } catch (_) { rated.value = true }
}

function fireNotification(title, body, tag = 'offload-queue') {
  // Try SW notification first — works even when tab is backgrounded/phone locked
  if ('serviceWorker' in navigator && navigator.serviceWorker.controller) {
    navigator.serviceWorker.controller.postMessage({ type: 'SHOW_NOTIFICATION', title, body, tag })
    return
  }
  // Fallback: direct Notification API (only works when tab is visible)
  if (Notification?.permission !== 'granted') return
  try { new Notification(title, { body, icon: '/icon-192.png', tag, renotify: true }) } catch (_) {}
}

async function requestNotifPermission() {
  showNotifPrompt.value = false
  const result = await Notification.requestPermission()
  if (result === 'granted') localStorage.setItem('offload_notif', '1')
}

// Watch position changes to trigger alerts
watch(position, (newPos, oldPos) => {
  if (!ticket.value || ticket.value.status !== 'waiting') return
  if (newPos === 1 && oldPos > 1) {
    playBeep('warn')
    if ('vibrate' in navigator) navigator.vibrate([200, 100, 200])
    fireNotification('Almost your turn!', 'One person ahead of you — get ready.', 'offload-warn')
  }
  if (newPos === 0 && oldPos > 0) {
    playBeep('alert')
    if ('vibrate' in navigator) navigator.vibrate([300, 100, 300, 100, 300])
    fireNotification('You are next!', 'Stay close — you are up next in the queue.', 'offload-next')
  }
})

// Persist ticket + view on every change
watch(ticket, (t) => {
  if (t) localStorage.setItem('offload_ticket', JSON.stringify(t))
  else localStorage.removeItem('offload_ticket')
}, { deep: true })

watch(view, (v) => localStorage.setItem('offload_view', v))

function selectService(s) { service.value = s; fieldValues.value = {} }
function handleFile(fName, e) { fieldValues.value[fName] = e.target.files[0] ?? null }

function connectWs() {
  if (ws) ws.close()
  const protocol = location.protocol === 'https:' ? 'wss:' : 'ws:'
  ws = new WebSocket(`${protocol}//${apiHost.value}/ws`)
  ws.onopen = () => { wsConnected.value = true; wsFailCount = 0; serverDown.value = false }
  ws.onerror = () => { wsFailCount++ }
  ws.onmessage = (e) => {
    const data = JSON.parse(e.data)
    if (data.event === 'server_stopped') {
      serverDown.value = true
      wsConnected.value = false
      return
    }
    if (data.queue !== undefined) queue.value = data.queue
    if (data.event === 'called' && data.ticket) {
      currentServing.value = data.ticket.number
      if (ticket.value?.id === data.ticket.id) {
        ticket.value = { ...data.ticket }
        localStorage.setItem('offload_ticket', JSON.stringify(ticket.value))
        playBeep('called')
        fireNotification("It's your turn!", `Proceed to ${data.ticket.terminal_name || 'the counter'} now.`, 'offload-called')
        fireNotification("It's your turn!", `Proceed to ${data.ticket.terminal_name || 'the counter'} now.`)
        // Mark as pending alert so visibility handler can replay
        localStorage.setItem('offload_pending_alert', '1')
      }
    }
    if (data.event === 'cleared') {
      queue.value = []
      if (ticket.value) {
        ticket.value = { ...ticket.value, status: 'done' }
        localStorage.setItem('offload_ticket', JSON.stringify(ticket.value))
      }
    }
  }
  ws.onclose = () => {
    wsConnected.value = false
    if (serverDown.value) return // server explicitly stopped, don't retry
    wsFailCount++
    if (wsFailCount >= 5) {
      // 5 consecutive failures — assume server is gone
      serverDown.value = true
      return
    }
    setTimeout(connectWs, 2000)
  }
}

async function join() {
  if (!service.value || !name.value.trim()) return
  loading.value = true; error.value = ''
  try {
    const fields = {}
    for (const f of serviceFields.value) {
      const val = fieldValues.value[f.name]
      if (!val) continue
      fields[f.name] = (f.kind === 'image' || f.kind === 'file') ? await toBase64(val) : val
    }
    const res = await fetch(`${location.protocol}//${apiHost.value}/api/join`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ name: name.value.trim(), phone: phone.value.trim() || null, service: service.value, device_id: getDeviceId(), fields }),
    })
    if (!res.ok) throw new Error('Could not join.')
    ticket.value = await res.json()
    rated.value = false
    localStorage.setItem('offload_ticket', JSON.stringify(ticket.value))
    localStorage.setItem('offload_view', 'ticket')
    view.value = 'ticket'
    // Request notification permission right after join (inside user gesture)
    if ('Notification' in window && Notification.permission === 'default') {
      Notification.requestPermission().then(r => { if (r === 'granted') localStorage.setItem('offload_notif', '1') })
    }
  } catch (e) { error.value = `Error: ${e.message}` } finally { loading.value = false }
}

async function resumeSession() {
  try {
    const res = await fetch(`${location.protocol}//${apiHost.value}/api/resume/${getDeviceId()}`)
    if (res.ok) {
      const fresh = await res.json()
      ticket.value = fresh
      if (view.value !== 'ticket') view.value = 'ticket'
    }
  } catch (_) {}
}

function reset() {
  if (confirm('Leave queue?')) {
    view.value = 'join'; ticket.value = null
    name.value = ''; service.value = ''
    localStorage.removeItem('offload_ticket')
    localStorage.setItem('offload_view', 'join')
  }
}

function reconnect() {
  serverDown.value = false
  wsFailCount = 0
  // Clear stale ticket — server restarted so old ticket IDs are gone
  ticket.value = null
  view.value = 'join'
  localStorage.removeItem('offload_ticket')
  localStorage.setItem('offload_view', 'join')
  connectWs()
}

function toBase64(f) {
  return new Promise((res, rej) => {
    const r = new FileReader(); r.onload = () => res(r.result); r.onerror = rej; r.readAsDataURL(f)
  })
}

function playBeep(type = 'called') {
  try {
    const ctx = new (window.AudioContext || window.webkitAudioContext)()
    const patterns = {
      called: [[660, 0], [880, 0.18], [1100, 0.36]],
      alert:  [[880, 0], [880, 0.2]],
      warn:   [[660, 0]],
    }
    ;(patterns[type] || patterns.called).forEach(([freq, delay]) => {
      const osc = ctx.createOscillator(), gain = ctx.createGain()
      osc.connect(gain); gain.connect(ctx.destination)
      osc.frequency.value = freq
      const t = ctx.currentTime + delay
      gain.gain.setValueAtTime(0.35, t)
      gain.gain.exponentialRampToValueAtTime(0.001, t + 0.3)
      osc.start(t); osc.stop(t + 0.3)
    })
  } catch (_) {}
}

onMounted(async () => {
  const savedTicket = localStorage.getItem('offload_ticket')
  const savedView   = localStorage.getItem('offload_view')

  if (savedTicket) {
    ticket.value = JSON.parse(savedTicket)
    view.value   = savedView === 'ticket' ? 'ticket' : 'join'
  }

  connectWs()
  updateClock()
  clockTimer = setInterval(updateClock, 1000)

  // Re-fetch ticket status + replay alert when user returns to tab
  document.addEventListener('visibilitychange', async () => {
    if (document.visibilityState !== 'visible') return
    if (ticket.value && ticket.value.status === 'waiting') {
      try {
        const res = await fetch(`${location.protocol}//${apiHost.value}/api/resume/${getDeviceId()}`)
        if (res.ok) {
          const fresh = await res.json()
          if (fresh.status !== ticket.value.status) {
            ticket.value = fresh
            localStorage.setItem('offload_ticket', JSON.stringify(fresh))
            if (fresh.status === 'called') {
              playBeep('called')
              if ('vibrate' in navigator) navigator.vibrate([400, 100, 400, 100, 400])
              fireNotification("It's your turn!", `Proceed to ${fresh.terminal_name || 'the counter'} now.`, 'offload-called')
            }
          }
        }
      } catch (_) {}
    }
    if (localStorage.getItem('offload_pending_alert')) {
      localStorage.removeItem('offload_pending_alert')
      if (ticket.value?.status === 'called') {
        playBeep('called')
        if ('vibrate' in navigator) navigator.vibrate([400, 100, 400, 100, 400])
        fireNotification("It's your turn!", `Proceed to ${ticket.value.terminal_name || 'the counter'} now.`, 'offload-called')
      }
    }
  })

  if ('Notification' in window && Notification.permission === 'default' && !localStorage.getItem('offload_notif')) {
    setTimeout(() => { showNotifPrompt.value = true }, 1500)
  }

  const fetches = [
    fetch(`${location.protocol}//${apiHost.value}/api/services`),
    fetch(`${location.protocol}//${apiHost.value}/api/fields`),
    fetch(`${location.protocol}//${apiHost.value}/api/config`),
  ]
  if (!savedTicket) fetches.unshift(resumeSession())

  const results = await Promise.allSettled(fetches)
  const offset  = savedTicket ? 0 : 1
  const [sRes, fRes, cRes] = results.slice(offset)
  if (sRes?.status === 'fulfilled' && sRes.value?.ok) services.value  = await sRes.value.json()
  if (fRes?.status === 'fulfilled' && fRes.value?.ok) allFields.value = await fRes.value.json()
  if (cRes?.status === 'fulfilled' && cRes.value?.ok) config.value    = await cRes.value.json()
  if (!services.value.length) services.value = ['General', 'Billing', 'Support', 'Returns']
})

onUnmounted(() => { ws?.close(); clearInterval(clockTimer) })
</script>

<style>
@import url('https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800;900&family=JetBrains+Mono:wght@700&display=swap');
:root {
  --blue:#1D4ED8; --blue-dark:#1E3A8A; --blue-light:#DBEAFE;
  --white:#FFFFFF; --off-white:#F8FAFC; --border:#CBD5E1;
  --text:#0F172A; --text-2:#334155; --text-3:#64748B; --text-4:#94A3B8;
  --success:#16A34A; --warn:#D97706; --danger:#DC2626;
}
*,*::before,*::after { box-sizing: border-box; margin: 0; padding: 0; }
body { font-family: 'Inter', system-ui, sans-serif; background: var(--off-white); color: var(--text); -webkit-font-smoothing: antialiased; }
#app { min-height: 100dvh; }
/* Safe area support for notch/punch-hole phones */
#app { padding-top: env(safe-area-inset-top); padding-bottom: env(safe-area-inset-bottom); }
</style>

<style scoped>
.app { min-height: 100dvh; display: flex; flex-direction: column; }
.screen { display: flex; flex-direction: column; min-height: 100dvh; }

/* Header */
.pwa-header { display: flex; align-items: center; justify-content: space-between; background: var(--white); border-bottom: 2px solid var(--text); padding: .75rem 1.25rem; padding-top: max(.75rem, env(safe-area-inset-top)); flex-shrink: 0; }
.logo { display: flex; align-items: center; gap: .5rem; }
.lm { width: 32px; height: 32px; background: var(--blue-dark); color: var(--white); font-size: 1rem; font-weight: 900; display: flex; align-items: center; justify-content: center; }
.lt { font-size: .85rem; font-weight: 900; letter-spacing: .15em; }
.hdr-right { display: flex; align-items: center; gap: .4rem; }
.live-dot { width: 7px; height: 7px; border-radius: 50%; background: var(--text-4); }
.live-dot.on { background: var(--success); }
.live-lbl { font-size: .65rem; font-weight: 700; letter-spacing: .1em; color: var(--text-3); }
.hdr-clock { font-size: .7rem; font-weight: 700; color: var(--text-2); font-family: 'JetBrains Mono', monospace; margin-right: .5rem; }

/* Alert banners */
.alert-banner { display: flex; align-items: center; gap: 1rem; padding: 1rem 1.25rem; flex-shrink: 0; }
.alert-banner.called { background: var(--success); color: var(--white); animation: pulse 1.5s ease-in-out infinite; }
.alert-banner.next { background: #FEF3C7; color: #92400E; border-bottom: 2px solid #F59E0B; }
.alert-icon { flex-shrink: 0; }
.alert-body { display: flex; flex-direction: column; gap: .15rem; }
.alert-body strong { font-size: .95rem; font-weight: 800; }
.alert-body span { font-size: .82rem; opacity: .9; }

/* Content */
.content { flex: 1; padding: 1.25rem 1rem 2rem; display: flex; flex-direction: column; gap: 1.1rem; max-width: 520px; width: 100%; margin: 0 auto; }
.page-title h1 { font-size: clamp(1.4rem, 5vw, 1.8rem); font-weight: 900; letter-spacing: -.02em; }
.page-title p { color: var(--text-3); font-size: .9rem; margin-top: .25rem; }

/* Status bar */
.status-bar { display: flex; align-items: center; justify-content: space-between; background: var(--blue-light); border: 1.5px solid var(--blue); padding: .6rem 1rem; font-size: .85rem; color: var(--blue-dark); flex-wrap: wrap; gap: .5rem; }

/* Form */
.join-form { display: flex; flex-direction: column; gap: 1rem; }
.field { display: flex; flex-direction: column; gap: .4rem; }
label { font-size: .65rem; font-weight: 700; letter-spacing: .12em; color: var(--text-3); }
.req { color: var(--danger); }
input[type=text], input[type=url], input[type=tel], input:not([type]) { background: var(--white); border: 1.5px solid var(--border); color: var(--text); padding: .75rem .9rem; font-size: .95rem; outline: none; width: 100%; font-family: inherit; border-radius: 0; -webkit-appearance: none; }
input:focus { border-color: var(--blue); }
.svc-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(110px, 1fr)); gap: 4px; }
.svc-chip { background: var(--white); border: 1.5px solid var(--border); color: var(--text-2); padding: .75rem .5rem; font-size: .88rem; font-weight: 500; text-align: center; cursor: pointer; touch-action: manipulation; }
.svc-chip.active { background: var(--blue); border-color: var(--blue); color: var(--white); font-weight: 700; }
.file-input-wrap { position: relative; }
.file-label { display: flex; align-items: center; gap: .5rem; background: var(--white); border: 1.5px solid var(--border); padding: .75rem .9rem; font-size: .88rem; color: var(--text-3); cursor: pointer; }
.file-hidden { position: absolute; inset: 0; opacity: 0; cursor: pointer; }
.error-bar { display: flex; align-items: center; gap: .5rem; background: #FEF2F2; border: 1.5px solid #FECACA; color: var(--danger); padding: .6rem .85rem; font-size: .85rem; font-weight: 500; }
.ei { width: 18px; height: 18px; background: var(--danger); color: #fff; font-weight: 900; font-size: .7rem; display: flex; align-items: center; justify-content: center; flex-shrink: 0; }
.join-btn { background: var(--blue); color: var(--white); border: none; padding: 1rem; font-size: .88rem; font-weight: 700; letter-spacing: .1em; width: 100%; display: flex; align-items: center; justify-content: center; gap: .5rem; touch-action: manipulation; min-height: 52px; }
.join-btn:disabled { opacity: .5; }

/* Ticket card */
.ticket-card { background: var(--white); border: 2px solid var(--text); padding: 1.25rem; display: flex; flex-direction: column; gap: .85rem; }
.ticket-card.called { border-color: var(--success); }
.tc-header { display: flex; align-items: flex-start; justify-content: space-between; gap: 1rem; }
.tc-meta { display: flex; flex-direction: column; gap: .3rem; }
.tc-label { font-size: .6rem; font-weight: 700; letter-spacing: .15em; color: var(--text-3); }
.tc-svc-tag { background: var(--blue-dark); color: var(--white); font-size: .72rem; font-weight: 700; padding: .25rem .65rem; display: inline-block; }
.tc-num { font-family: 'JetBrains Mono', monospace; font-size: clamp(3.5rem, 18vw, 6rem); font-weight: 700; color: var(--blue-dark); line-height: 1; }
.tc-person { border-top: 1.5px solid var(--border); padding-top: .75rem; }
.tc-person-name { font-size: 1.1rem; font-weight: 700; color: var(--text); }
.tc-status-row { display: flex; align-items: center; gap: .6rem; padding: .6rem .75rem; font-size: .88rem; }
.tc-status-row.waiting { background: var(--blue-light); color: var(--blue-dark); }
.tc-status-row.called { background: #DCFCE7; color: #166534; }
.tc-status-row.done { background: var(--off-white); color: var(--text-3); }
.ts-dot { width: 7px; height: 7px; border-radius: 50%; background: currentColor; flex-shrink: 0; }
.ns-row { display: flex; align-items: center; justify-content: space-between; padding-top: .5rem; border-top: 1.5px solid var(--border); }
.ns-lbl { font-size: .6rem; font-weight: 700; letter-spacing: .12em; color: var(--text-3); }
.ns-num { font-family: 'JetBrains Mono', monospace; font-size: 1.2rem; font-weight: 700; color: var(--blue); }

/* Queue flow */
.queue-flow { background: var(--white); border: 2px solid var(--border); display: flex; flex-direction: column; gap: .85rem; padding: 1rem; }
.qf-head { display: flex; align-items: center; justify-content: space-between; }
.qf-label { font-size: .6rem; font-weight: 700; letter-spacing: .12em; color: var(--text-3); }
.qf-pos { font-size: .75rem; font-weight: 800; color: var(--blue); background: var(--blue-light); padding: .2rem .6rem; }
.qf-bar-wrap { display: flex; flex-direction: column; gap: .35rem; }
.qf-bar-track { height: 6px; background: var(--border); width: 100%; }
.qf-bar-fill { height: 100%; background: var(--blue); transition: width .6s ease; }
.qf-bar-labels { display: flex; justify-content: space-between; font-size: .58rem; font-weight: 600; color: var(--text-4); letter-spacing: .06em; }
.qf-wait { display: flex; align-items: center; gap: .4rem; font-size: .78rem; color: var(--text-3); }
.qf-wait strong { color: var(--text); }
.qf-ahead { display: flex; flex-direction: column; border: 1.5px solid var(--border); }
.qf-row { display: flex; align-items: center; gap: .6rem; padding: .45rem .75rem; border-bottom: 1px solid var(--border); font-size: .82rem; }
.qf-row:last-child { border-bottom: none; }
.qf-row-first { background: var(--off-white); }
.qf-row-num { font-family: 'JetBrains Mono', monospace; font-weight: 700; color: var(--blue); min-width: 2.5rem; }
.qf-row-svc { color: var(--text-3); flex: 1; }
.qf-row-tag { font-size: .58rem; font-weight: 700; background: var(--blue-dark); color: var(--white); padding: .1rem .4rem; letter-spacing: .06em; }
.qf-more { font-size: .72rem; color: var(--text-4); padding: .4rem .75rem; font-style: italic; }
.qf-next-up { display: flex; align-items: center; gap: .6rem; background: #FEF3C7; border: 2px solid #F59E0B; padding: .75rem 1rem; font-size: .88rem; font-weight: 600; color: #92400E; }
.qf-next-up svg { flex-shrink: 0; stroke: #D97706; }

/* Notification prompt */
.notif-prompt { position: fixed; bottom: 1.25rem; left: 1rem; right: 1rem; max-width: 480px; margin: 0 auto; background: var(--text); color: var(--white); padding: .75rem 1rem; display: flex; align-items: center; gap: .6rem; font-size: .78rem; z-index: 99; }
.notif-prompt svg { flex-shrink: 0; }
.notif-prompt span { flex: 1; }
.notif-prompt button { background: var(--blue); color: var(--white); border: none; padding: .35rem .75rem; font-size: .7rem; font-weight: 700; cursor: pointer; white-space: nowrap; }
.notif-dismiss { background: none !important; padding: .35rem !important; opacity: .6; }

.leave-btn { background: var(--white); border: 1.5px solid var(--border); color: var(--text-3); padding: .75rem; font-size: .8rem; font-weight: 600; width: 100%; touch-action: manipulation; }

/* Server down overlay */
.server-down-overlay { position: fixed; inset: 0; background: rgba(15,23,42,.92); z-index: 200; display: flex; align-items: center; justify-content: center; padding: 1.5rem; }
.sd-card { background: var(--white); border: 3px solid var(--text); padding: 2rem 1.5rem; max-width: 360px; width: 100%; display: flex; flex-direction: column; align-items: center; gap: 1rem; text-align: center; }
.sd-card svg { stroke: var(--danger); }
.sd-card h2 { font-size: 1.3rem; font-weight: 900; letter-spacing: -.02em; }
.sd-card p { font-size: .88rem; color: var(--text-3); line-height: 1.5; }
.sd-btn { background: var(--blue); color: var(--white); border: none; padding: .85rem 2rem; font-size: .82rem; font-weight: 700; letter-spacing: .1em; width: 100%; cursor: pointer; touch-action: manipulation; }

/* Rating */
.rating-card { background: var(--white); border: 2px solid var(--border); padding: 1.25rem; display: flex; flex-direction: column; align-items: center; gap: .75rem; }
.rating-title { font-size: .78rem; font-weight: 700; letter-spacing: .08em; color: var(--text-3); }
.stars { display: flex; gap: .25rem; }
.star { background: none; border: none; cursor: pointer; color: var(--border); padding: .1rem; touch-action: manipulation; transition: color .1s; }
.star.active { color: #F59E0B; }
.rating-thanks { display: flex; align-items: center; gap: .5rem; font-size: .88rem; font-weight: 700; color: var(--success); }

/* Toast */
.toast { position: fixed; bottom: 1.25rem; left: 50%; transform: translateX(-50%); background: var(--text); color: var(--white); padding: .5rem 1.25rem; font-size: .78rem; z-index: 99; white-space: nowrap; }

/* Spinner */
.spinner { width: 14px; height: 14px; border: 2px solid rgba(255,255,255,.3); border-top-color: #fff; border-radius: 50%; animation: spin .6s linear infinite; display: inline-block; }
@keyframes spin { to { transform: rotate(360deg); } }
@keyframes pulse { 0%,100% { opacity: 1; } 50% { opacity: .85; } }

/* Responsive */
@media (min-width: 640px) {
  .content { padding: 2rem 1.5rem 3rem; }
  .ticket-card { padding: 1.75rem; }
  .tc-num { font-size: clamp(4rem, 12vw, 7rem); }
}
@media (max-width: 360px) {
  .svc-grid { grid-template-columns: repeat(2, 1fr); }
  .tc-num { font-size: 3rem; }
}
</style>





