import { defineStore } from 'pinia'

const isTauri = () => typeof window !== 'undefined' && !!window.__TAURI_INTERNALS__

function getAdminDeviceId() {
  let id = localStorage.getItem('offload_admin_device_id')
  if (!id) {
    id = typeof crypto !== 'undefined' && crypto.randomUUID
      ? crypto.randomUUID()
      : Math.random().toString(36).slice(2)
    localStorage.setItem('offload_admin_device_id', id)
  }
  return id
}

async function call(cmd, args = {}) {
  if (isTauri()) {
    const { invoke } = await import('@tauri-apps/api/core')
    return invoke(cmd, args)
  }
  
  const map = {
    'call_next':        { path: '/api/admin/call-next',       method: 'POST', body: args },
    'clear_queue':      { path: '/api/admin/clear-queue',      method: 'POST' },
    'load_queues':      { path: '/api/admin/queues',           method: 'GET' },
    'save_queue':       { path: '/api/admin/save-queue',       method: 'POST', body: args.req },
    'delete_queue':     { path: `/api/admin/queue/${args.id}`, method: 'DELETE' },
    'update_settings':  { path: '/api/admin/update-settings',  method: 'POST', body: args },
    'reorder_ticket':   { path: '/api/admin/reorder',           method: 'POST', body: args },
  }

  const cfg = map[cmd]
  if (!cfg) return MOCKS[cmd]?.(args) ?? Promise.reject(`Unknown command: ${cmd}`)

  const res = await fetch(cfg.path, {
    method: cfg.method,
    headers: { 'Content-Type': 'application/json' },
    body: cfg.body ? JSON.stringify(cfg.body) : undefined
  })
  
  if (!res.ok) {
    const err = await res.json().catch(() => ({ error: res.statusText }))
    throw new Error(err.error || 'Request failed')
  }
  
  const text = await res.text()
  return text
}

// ── Mocks ──
const MOCK_QUEUES = []
const MOCKS = {
  start_server: ({ queueName, services, terminals }) => JSON.stringify({
    ip: window.location.hostname,
    url: `http://${window.location.hostname}:3030`,
    qr: '',
    queue_name: queueName,
    services,
    terminals: terminals || [],
  }),
  call_next:    () => { throw new Error('No waiting tickets') },
  clear_queue:  () => undefined,
  save_queue:   ({ req }) => { const id = crypto.randomUUID(); MOCK_QUEUES.push({ id, ...req, created_at: new Date().toISOString() }); return id },
  load_queues:  () => JSON.stringify(MOCK_QUEUES),
  delete_queue: ({ id }) => { const i = MOCK_QUEUES.findIndex(q => q.id === id); if (i > -1) MOCK_QUEUES.splice(i, 1) },
}

export const useQueueStore = defineStore('queue', {
  state: () => ({
    started:       false,
    queueName:     '',
    terminalName:  localStorage.getItem('offload_terminal_name') || '',
    services:      [],
    terminals:     JSON.parse(localStorage.getItem('offload_terminals') || '[]'),
    fields:        {},
    serviceTerminals: JSON.parse(localStorage.getItem('offload_service_terminals') || '{}'),
    queueConfig:   JSON.parse(localStorage.getItem('offload_queue_meta') || '{}')?.queueConfig || { phone_enabled: true, phone_required: false },
    serverInfo:    JSON.parse(localStorage.getItem('offload_server_info') || 'null'),
    queue:         [],
    allTickets:    [],
    currentTicket: null,
    lastCalled:    null,
    totalServed:   0,
    savedQueues:   [],
    error:         null,
    syncing:       false,
    wsDown:        false,
    // Voice
    ttsVoiceURI:   localStorage.getItem('offload_tts_voice') || '',
    ttsLang:       localStorage.getItem('offload_tts_lang')  || 'en',
    ttsEngine:     localStorage.getItem('offload_tts_engine') || 'browser', // 'browser' | 'mymemory'
    availableVoices: [],
    isAdmin:       isTauri(),
  }),

  actions: {
    async startServer(queueName, services, fields, terminals = [], queueConfig = {}, cloudUrl = '', token = '', password = '') {
      try {
        const raw = await call('start_server', { queueName, services, fields, terminals, queueConfig, cloudUrl, token, password })
        this.serverInfo  = JSON.parse(raw)
        this.queueName   = queueName
        this.services    = services
        this.terminals   = terminals
        this.fields      = fields
        this.queueConfig = queueConfig
        this.started     = true
        this.error       = null
        this.isAdmin     = true
        localStorage.setItem('offload_server_info',  JSON.stringify(this.serverInfo))
        localStorage.setItem('offload_terminals',    JSON.stringify(terminals))
        localStorage.setItem('offload_queue_meta',   JSON.stringify({ queueName, services, fields, terminals, queueConfig }))
        if (isTauri()) this._connectWs()
        return null
      } catch (e) { return String(e) }
    },

    _persistSettings() {
      localStorage.setItem('offload_terminals', JSON.stringify(this.terminals))
      const meta = JSON.parse(localStorage.getItem('offload_queue_meta') || '{}')
      meta.terminals        = this.terminals
      meta.services         = this.services
      meta.queueName        = this.queueName
      meta.fields           = this.fields
      meta.queueConfig      = this.queueConfig
      meta.serviceTerminals = this.serviceTerminals
      localStorage.setItem('offload_queue_meta', JSON.stringify(meta))
      localStorage.setItem('offload_service_terminals', JSON.stringify(this.serviceTerminals))
      if (!isTauri()) {
        call('update_settings', { terminals: this.terminals, services: this.services, queue_name: this.queueName, fields: this.fields, queue_config: this.queueConfig, service_terminals: this.serviceTerminals }).catch(() => {})
      }
    },

    addTerminal(name) {
      if (!name || this.terminals.includes(name)) return
      this.terminals.push(name)
      this._persistSettings()
    },

    removeTerminal(name) {
      this.terminals = this.terminals.filter(t => t !== name)
      this._persistSettings()
    },

    renameTerminal(oldName, newName) {
      if (!newName || this.terminals.includes(newName)) return
      const i = this.terminals.indexOf(oldName)
      if (i > -1) this.terminals[i] = newName
      this._persistSettings()
    },

    updateSettings({ queueName, services, fields, terminals, queueConfig, serviceTerminals }) {
      if (queueName        !== undefined) this.queueName        = queueName
      if (services         !== undefined) this.services         = services
      if (fields           !== undefined) this.fields           = fields
      if (terminals        !== undefined) this.terminals        = terminals
      if (queueConfig      !== undefined) this.queueConfig      = queueConfig
      if (serviceTerminals !== undefined) this.serviceTerminals = serviceTerminals
      this._persistSettings()
    },

    async login(password, terminalName, silent = false) {
      try {
        const res = await fetch('/api/admin/login', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ password, terminal_name: terminalName, device_id: getAdminDeviceId() })
        })
        if (res.status === 409) {
          const err = await res.json()
          if (!silent) this.error = err.error
          return false
        }
        if (!res.ok) throw new Error('Invalid PIN')
        this.isAdmin = true
        this.terminalName = terminalName
        localStorage.setItem('offload_terminal_name', terminalName)
        await this.restoreSession()
        this._connectWs()
        return true
      } catch (e) {
        if (!silent) this.error = String(e)
        return false
      }
    },

    async resumeTerminal() {
      // Called on refresh — checks if this device still owns its terminal on the server
      try {
        const res = await fetch('/api/admin/resume', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ password: '', device_id: getAdminDeviceId() })
        })
        if (!res.ok) return null
        const data = await res.json()
        return data.terminal ?? null
      } catch (_) { return null }
    },

    async logout() {
      try {
        await fetch('/api/admin/logout', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ password: '', device_id: getAdminDeviceId() })
        })
      } catch (_) {}
      this.isAdmin = false
      this.terminalName = ''
      localStorage.removeItem('offload_terminal_name')
    },

    async restoreSession() {
      try {
        const res = await fetch('/api/admin/state')
        if (!res.ok) return
        const data = await res.json()
        this.queue        = data.queue        ?? []
        this.allTickets   = data.all          ?? []
        this.totalServed  = data.served       ?? 0
        this.currentTicket = data.current     ?? null
        if (data.services?.length)  this.services  = data.services
        if (data.terminals?.length) this.terminals = data.terminals
        if (data.service_terminals) this.serviceTerminals = data.service_terminals
      } catch (_) {}
    },

    async reorderTicket(ticketId, position) {
      try {
        await call('reorder_ticket', { ticket_id: ticketId, position })
      } catch (e) { this.error = String(e) }
    },


    async callNext() {
      try {
        const raw = await call('call_next', { terminalName: this.terminalName })
        const ticket = JSON.parse(raw)
        this.lastCalled    = this.currentTicket
        this.currentTicket = ticket
        this.totalServed++
        this._announceRepeat(ticket.number, ticket.terminal_name)
      } catch (e) { this.error = String(e) }
    },

    // Announce 3 times: beep -> speak -> 2s pause -> repeat
    _announceRepeat(number, terminal, times = 3) {
      const num = String(number)
      const text = terminal
        ? `Ticket number ${num}, please proceed to ${terminal}`
        : `Ticket number ${num}, please proceed`
      let i = 0
      const next = () => {
        if (i >= times) return
        i++
        this._playBeep()
        setTimeout(() => {
          if (this.ttsEngine === 'google') {
            this._speakMyMemory(text, this.ttsLang).then(() => setTimeout(next, 2000))
          } else {
            this._speakBrowserOnce(text, () => setTimeout(next, 2000))
          }
        }, 300)
      }
      next()
    },

    async clearQueue() {
      try {
        await call('clear_queue')
        this.queue = []; this.allTickets = []
        this.currentTicket = null; this.lastCalled = null; this.totalServed = 0
      } catch (e) { this.error = String(e) }
    },

    stop() {
      this.started = false; this.serverInfo = null
      this.queue = []; this.allTickets = []
      this.currentTicket = null; this.lastCalled = null; this.totalServed = 0
      localStorage.removeItem('offload_server_info')
      localStorage.removeItem('offload_queue_meta')
      localStorage.removeItem('offload_terminals')
      this.terminals = []
    },

    async saveQueue(name, services, fields, terminals = []) {
      try {
        await call('save_queue', { req: { name, services, fields, terminals } })
        await this.loadQueues()
      } catch (e) { this.error = String(e) }
    },
    async loadQueues() {
      try {
        const raw = await call('load_queues')
        this.savedQueues = JSON.parse(raw)
      } catch (e) { this.error = String(e) }
    },

    async deleteQueue(id) {
      try {
        await call('delete_queue', { id })
        this.savedQueues = this.savedQueues.filter(q => q.id !== id)
      } catch (e) { this.error = String(e) }
    },

    async syncCloud(cloudUrl, token) {
      this.syncing = true
      try { return await call('sync_to_cloud', { cloudUrl, token }) }
      catch (e) { return String(e) }
      finally { this.syncing = false }
    },

    loadVoices() {
      const load = () => {
        this.availableVoices = speechSynthesis.getVoices()
      }
      load()
      speechSynthesis.onvoiceschanged = load
    },

    setVoice(uri, lang, engine) {
      this.ttsVoiceURI = uri
      this.ttsLang     = lang
      this.ttsEngine   = engine
      localStorage.setItem('offload_tts_voice',  uri)
      localStorage.setItem('offload_tts_lang',   lang)
      localStorage.setItem('offload_tts_engine', engine)
    },

    // Kept for backward compat with LoginView voice test
    setGender(gender) {
      const match = this.availableVoices.find(v =>
        gender === 'female'
          ? /female|woman|zira|samantha|victoria|karen|moira/i.test(v.name)
          : /male|man|david|daniel|alex|fred/i.test(v.name)
      ) ?? this.availableVoices[0]
      if (match) this.setVoice(match.voiceURI, match.lang, 'browser')
    },

    // Announce 3 times: beep → speak → 1s pause → repeat




















    _speakBrowserOnce(text, onDone) {
      try {
        speechSynthesis.cancel()
        const u = new SpeechSynthesisUtterance(text)
        if (this.ttsVoiceURI) {
          const v = this.availableVoices.find(v => v.voiceURI === this.ttsVoiceURI)
          if (v) u.voice = v
        }
        u.lang   = this.ttsLang || 'en'
        u.rate   = 0.9
        u.volume = 1
        u.onend  = () => onDone?.()
        u.onerror = () => onDone?.()
        speechSynthesis.speak(u)
      } catch (_) { onDone?.() }
    },

    _speak(number, terminal) {
      const text = terminal
        ? `Ticket number ${number}, please proceed to ${terminal}`
        : `Ticket number ${number}, please proceed`

      if (this.ttsEngine === 'mymemory') {
        this._speakMyMemory(text, this.ttsLang)
      } else {
        this._speakBrowser(text)
      }
    },

    _speakBrowser(text) {
      try {
        speechSynthesis.cancel()
        const u = new SpeechSynthesisUtterance(text)
        if (this.ttsVoiceURI) {
          const v = this.availableVoices.find(v => v.voiceURI === this.ttsVoiceURI)
          if (v) u.voice = v
        }
        u.lang   = this.ttsLang || 'en'
        u.rate   = 0.9
        u.volume = 1
        speechSynthesis.speak(u)
      } catch (_) {}
    },

    async _speakMyMemory(text, lang) {
      try {
        const ttsUrl = `https://translate.google.com/translate_tts?ie=UTF-8&q=${encodeURIComponent(text)}&tl=${lang}&client=tw-ob`
        const audio = new Audio(ttsUrl)
        audio.volume = 1
        await new Promise((res, rej) => { audio.onended = res; audio.onerror = rej; audio.play().catch(rej) })
      } catch (_) {
        await new Promise(res => {
          try {
            speechSynthesis.cancel()
            const u = new SpeechSynthesisUtterance(text)
            u.lang = lang; u.rate = 0.9
            u.onend = res; u.onerror = res
            speechSynthesis.speak(u)
          } catch (_) { res() }
        })
      }
    },

    _connectWs() {
      const host = this.serverInfo ? `${this.serverInfo.ip}:3030` : window.location.host
      let failCount = 0
      let stopped   = false
      const connect = () => {
        if (stopped) return
        const ws = new WebSocket(`ws://${host}/ws`)
        ws.onopen  = () => { failCount = 0; this.wsDown = false }
        ws.onmessage = (e) => {
          const data = JSON.parse(e.data)
          if (data.event === 'server_stopped') { this.wsDown = true; stopped = true; return }
          if (data.queue !== undefined) this.queue      = data.queue
          if (data.all   !== undefined) this.allTickets = data.all
          if (data.event === 'called' && data.ticket) {
            this.lastCalled    = this.currentTicket
            this.currentTicket = data.ticket
            this.totalServed   = data.served ?? this.totalServed
            this._announceRepeat(data.ticket.number, data.ticket.terminal_name)
          }
          if (data.event === 'cleared') {
            this.queue = []; this.allTickets = []
            this.currentTicket = null; this.lastCalled = null; this.totalServed = 0
          }
        }
        ws.onclose = () => {
          if (stopped) return
          failCount++
          if (failCount >= 8) { this.wsDown = true; return }
          setTimeout(connect, 2000)
        }
      }
      connect()
    },

    _playBeep() {
      try {
        const ctx  = new (window.AudioContext || window.webkitAudioContext)()
        const osc  = ctx.createOscillator()
        const gain = ctx.createGain()
        osc.connect(gain); gain.connect(ctx.destination)
        osc.frequency.value = 880
        gain.gain.setValueAtTime(0.3, ctx.currentTime)
        gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.5)
        osc.start(); osc.stop(ctx.currentTime + 0.5)
      } catch (_) {}
    },
  },
})
