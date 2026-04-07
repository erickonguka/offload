<template>
  <div class="page">

    <!-- Brand panel -->
    <div class="brand-panel">
      <div class="brand-inner">
        <div class="logo">
          <span class="logo-mark">Q</span>
          <span class="logo-text">OFFLOAD</span>
        </div>
        <p class="brand-tagline">Offline queue system.<br>Works on any WiFi.<br>No internet required.</p>

        <div v-if="store.savedQueues.length" class="saved-section">
          <p class="saved-title">SAVED QUEUES</p>
          <div v-for="q in store.savedQueues" :key="q.id" class="saved-row">
            <button class="saved-load" @click="loadSaved(q)">
              <span class="saved-name">{{ q.name }}</span>
              <span class="saved-meta">{{ q.services.length }} services</span>
            </button>
            <button class="saved-del" @click="store.deleteQueue(q.id)">&#x2715;</button>
          </div>
        </div>
      </div>
    </div>

    <!-- Setup form -->
    <div class="form-panel">
      <div class="form-inner">

        <div class="form-header">
          <h1>Set Up Queue</h1>
          <p>Name your queue, add services, then start</p>
        </div>

        <!-- Queue name -->
        <div class="field">
          <label>QUEUE NAME</label>
          <input v-model="queueName" placeholder="e.g. City Clinic, DMV Office, Counter A" maxlength="60" />
        </div>

        <!-- Services as chips -->
        <div class="field">
          <label>SERVICES</label>
          <div class="chip-input-wrap">
            <div class="chips">
              <span v-for="(svc, i) in services" :key="i" class="chip" @click="editService(i)">
                {{ svc }}
                <button class="chip-x" @click.stop="removeService(i)">&#x2715;</button>
              </span>
              <input
                ref="svcInput"
                v-model="svcDraft"
                class="chip-input"
                placeholder="Type service name, press Enter"
                @keydown.enter.prevent="addService"
                @keydown.backspace="onBackspace"
              />
            </div>
          </div>
          <p class="field-note">Press Enter or comma to add. Click a service to add custom fields.</p>
        </div>

        <!-- Fields for selected service -->
        <div v-if="activeService" class="fields-panel">
          <div class="fields-panel-head">
            <span>FIELDS FOR <strong>{{ activeService }}</strong></span>
            <button class="fp-close" @click="activeService = null">&#x2715;</button>
          </div>
          <div class="fields-list">
            <div v-for="(f, fi) in getFields(activeService)" :key="fi" class="field-row">
              <select v-model="f.kind" class="field-kind">
                <option value="text">Text</option>
                <option value="image">Image</option>
                <option value="file">File</option>
                <option value="link">Link</option>
              </select>
              <input v-model="f.label" class="field-label" placeholder="Field label" />
              <label class="field-req"><input type="checkbox" v-model="f.required" /> Req</label>
              <button class="field-del" @click="removeField(activeService, fi)">&#x2715;</button>
            </div>
            <button class="add-field-btn" @click="addField(activeService)">+ Add Field</button>
          </div>
        </div>

        <!-- Terminals -->
        <div class="field">
          <label>TERMINALS / CASHIERS</label>
          <div class="chip-input-wrap">
            <div class="chips">
              <span v-for="(t, i) in terminals" :key="i" class="chip chip-green">
                {{ t }}
                <button class="chip-x" @click.stop="removeTerminal(i)">&#x2715;</button>
              </span>
              <input
                v-model="termDraft"
                class="chip-input"
                placeholder="e.g. Counter 1, Window A"
                @keydown.enter.prevent="addTerminal"
              />
            </div>
          </div>
          <p class="field-note">Each terminal can independently call the next ticket.</p>
        </div>

        <!-- Advanced toggle -->
        <button class="toggle-adv" @click="showAdv = !showAdv">
          {{ showAdv ? '▲ Advanced' : '▼ Advanced' }}
        </button>
        <div v-if="showAdv" class="adv-box">
          <div class="field">
            <label>PHONE NUMBER FIELD</label>
            <div class="toggle-row">
              <label class="toggle-label">
                <input type="checkbox" v-model="phoneEnabled" /> Show phone number field on join screen
              </label>
              <label class="toggle-label" v-if="phoneEnabled">
                <input type="checkbox" v-model="phoneRequired" /> Required
              </label>
            </div>
          </div>
          <div class="field">
            <label>ADMIN PIN (OPTIONAL)</label>
            <input v-model="adminPassword" type="password" placeholder="PIN for remote staff access" />
          </div>









          <div class="field">
            <label>LARAVEL CLOUD URL (OPTIONAL)</label>
            <input v-model="cloudUrl" placeholder="https://your-api.com" />
          </div>
          <div class="field">
            <label>BEARER TOKEN</label>
            <input v-model="cloudToken" type="password" placeholder="JWT token" />
          </div>
        </div>

        <p v-if="error" class="error-msg"><span class="err-icon">!</span>{{ error }}</p>

        <div class="action-row">
          <button class="save-btn" @click="saveQueue" :disabled="!queueName || !services.length">SAVE</button>
          <button class="start-btn" @click="start" :disabled="loading || !queueName || !services.length">
            <span v-if="loading" class="spinner" />

            {{ loading ? 'STARTING...' : 'START QUEUE' }}
          </button>
        </div>

      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, reactive, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { useQueueStore } from '../stores/queue'

const isTauri = () => typeof window !== 'undefined' && !!window.__TAURI_INTERNALS__
const store  = useQueueStore()
const router = useRouter()

const queueName    = ref('')
const adminPassword = ref('')
const services     = ref(['General', 'Billing', 'Support'])
const terminals    = ref(['Counter 1', 'Counter 2'])
const fieldMap     = reactive({})

const cloudUrl     = ref('')
const cloudToken   = ref('')
const phoneEnabled  = ref(true)
const phoneRequired = ref(false)
const showAdv      = ref(false)
const loading      = ref(false)
const error        = ref('')
const svcDraft     = ref('')
const termDraft    = ref('')
const activeService = ref(null)
const svcInput     = ref(null)

function getFields(svc) {
  if (!fieldMap[svc]) fieldMap[svc] = []
  return fieldMap[svc]
}

function addService() {
  const v = svcDraft.value.replace(/,/g, '').trim()
  if (v && !services.value.includes(v)) services.value.push(v)
  svcDraft.value = ''
}

function onBackspace() {
  if (!svcDraft.value && services.value.length) removeService(services.value.length - 1)
}

function removeService(i) {
  const name = services.value[i]
  services.value.splice(i, 1)
  delete fieldMap[name]
  if (activeService.value === name) activeService.value = null
}

function editService(i) {
  activeService.value = services.value[i]
}

function addTerminal() {
  const v = termDraft.value.trim()
  if (v && !terminals.value.includes(v)) terminals.value.push(v)
  termDraft.value = ''
}

function removeTerminal(i) { terminals.value.splice(i, 1) }

function addField(svc) {
  getFields(svc).push({ name: crypto.randomUUID(), label: '', kind: 'text', required: false })
}
function removeField(svc, fi) { getFields(svc).splice(fi, 1) }

function buildFields() {
  const out = {}
  for (const svc of services.value) {
    if (svc.trim()) out[svc] = (fieldMap[svc] || []).filter(f => f.label.trim())
  }
  return out
}



function loadSaved(q) {
  queueName.value  = q.name
  services.value   = [...q.services]
  terminals.value  = q.terminals ? [...q.terminals] : terminals.value
  Object.keys(fieldMap).forEach(k => delete fieldMap[k])
  if (q.fields) Object.assign(fieldMap, q.fields)
}

async function saveQueue() {
  if (!queueName.value.trim() || !services.value.filter(Boolean).length) return
  await store.saveQueue(queueName.value.trim(), services.value.filter(Boolean), buildFields(), terminals.value)
}

async function start() {
  const svcs = services.value.map(s => s.trim()).filter(Boolean)
  if (!queueName.value.trim()) { error.value = 'Queue name is required'; return }
  if (!svcs.length)            { error.value = 'Add at least one service'; return }

  store.setGender('female')
  loading.value = true
  error.value   = ''
  const err = await store.startServer(
    queueName.value.trim(), svcs, buildFields(), terminals.value,
    { phone_enabled: phoneEnabled.value, phone_required: phoneRequired.value },
    cloudUrl.value, cloudToken.value, adminPassword.value
  )
  loading.value = false
  if (err) { error.value = err; return }
  router.push('/dashboard')
}

onMounted(async () => {
  store.loadQueues()
  // Tauri host: already has serverInfo persisted
  if (store.serverInfo) { router.replace('/dashboard'); return }
  // Web admin: check if server is already running
  if (!isTauri()) {
    try {
      const res = await fetch('/api/services')
      if (res.ok) { router.replace('/dashboard'); return }
    } catch (_) {}
  }
})
</script>

<style scoped>
.page { display: grid; grid-template-columns: 320px 1fr; min-height: 100dvh; }

.brand-panel { background: var(--blue-dark); padding: 2.5rem 2rem; display: flex; align-items: flex-start; overflow-y: auto; }
.brand-inner { display: flex; flex-direction: column; gap: 2rem; width: 100%; }
.logo { display: flex; align-items: center; gap: .6rem; }
.logo-mark { width: 44px; height: 44px; background: var(--white); color: var(--blue-dark); font-size: 1.4rem; font-weight: 900; display: flex; align-items: center; justify-content: center; }
.logo-text { font-size: 1.5rem; font-weight: 900; letter-spacing: .15em; color: var(--white); }
.brand-tagline { font-size: 1.1rem; font-weight: 700; color: var(--white); line-height: 1.6; border-left: 3px solid #3B82F6; padding-left: 1rem; }

.saved-section { display: flex; flex-direction: column; gap: .5rem; }
.saved-title { font-size: .65rem; font-weight: 700; letter-spacing: .12em; color: #93C5FD; }
.saved-row { display: flex; gap: 2px; }
.saved-load { flex: 1; background: rgba(255,255,255,.08); border: 1px solid rgba(255,255,255,.15); color: var(--white); padding: .5rem .75rem; text-align: left; cursor: pointer; display: flex; align-items: center; justify-content: space-between; }
.saved-load:hover { background: rgba(255,255,255,.15); }
.saved-name { font-size: .88rem; font-weight: 600; }
.saved-meta { font-size: .72rem; color: #93C5FD; }
.saved-del { background: rgba(255,255,255,.08); border: 1px solid rgba(255,255,255,.15); color: #FCA5A5; padding: .5rem .65rem; cursor: pointer; font-size: .8rem; }
.saved-del:hover { background: rgba(220,38,38,.3); }

.form-panel { background: var(--white); overflow-y: auto; display: flex; align-items: flex-start; justify-content: center; padding: 2.5rem 2rem; }
.form-inner { width: 100%; max-width: 560px; display: flex; flex-direction: column; gap: 1.25rem; }
.form-header h1 { font-size: 1.8rem; font-weight: 900; letter-spacing: -.02em; }
.form-header p  { color: var(--text-3); font-size: .9rem; margin-top: .3rem; }

.field { display: flex; flex-direction: column; gap: .4rem; }
label { font-size: .65rem; font-weight: 700; letter-spacing: .12em; color: var(--text-3); }
input, select { background: var(--white); border: 1.5px solid var(--border); color: var(--text); padding: .65rem .85rem; font-size: .92rem; outline: none; font-family: inherit; width: 100%; }
input:focus, select:focus { border-color: var(--blue); }
input::placeholder { color: var(--text-4); }
.field-note { font-size: .72rem; color: var(--text-3); }

/* Chip input */
.chip-input-wrap { border: 1.5px solid var(--border); background: var(--white); padding: .4rem; min-height: 44px; cursor: text; }
.chip-input-wrap:focus-within { border-color: var(--blue); }
.chips { display: flex; flex-wrap: wrap; gap: 4px; align-items: center; }
.chip { display: flex; align-items: center; gap: .3rem; background: var(--blue-light); color: var(--blue-dark); font-size: .82rem; font-weight: 600; padding: .25rem .6rem; cursor: pointer; border: 1.5px solid var(--blue); }
.chip:hover { background: var(--blue); color: var(--white); }
.chip-green { background: #DCFCE7; color: #166534; border-color: #86EFAC; }
.chip-green:hover { background: #16A34A; color: var(--white); }
.chip-x { background: none; border: none; font-size: .7rem; cursor: pointer; opacity: .6; padding: 0; line-height: 1; color: inherit; }
.chip-x:hover { opacity: 1; }
.chip-input { border: none; outline: none; font-size: .88rem; padding: .25rem .4rem; min-width: 160px; flex: 1; font-family: inherit; color: var(--text); background: transparent; }

/* Fields panel */
.fields-panel { border: 1.5px solid var(--blue); background: var(--blue-light); }
.fields-panel-head { display: flex; align-items: center; justify-content: space-between; padding: .5rem .75rem; font-size: .72rem; font-weight: 700; color: var(--blue-dark); border-bottom: 1.5px solid var(--blue); background: rgba(255,255,255,.5); }
.fp-close { background: none; border: none; cursor: pointer; color: var(--blue-dark); font-size: .85rem; }
.fields-list { padding: .6rem; display: flex; flex-direction: column; gap: .4rem; }
.field-row { display: flex; gap: 4px; align-items: center; }
.field-kind { width: 90px; flex-shrink: 0; padding: .45rem .5rem; font-size: .82rem; }
.field-label { flex: 1; padding: .45rem .6rem; font-size: .82rem; }
.field-req { display: flex; align-items: center; gap: .3rem; font-size: .72rem; color: var(--text-3); white-space: nowrap; font-weight: 600; cursor: pointer; }
.field-req input { width: auto; padding: 0; border: none; }
.field-del { background: none; border: 1.5px solid var(--border); color: var(--text-4); padding: .3rem .5rem; cursor: pointer; font-size: .75rem; }
.field-del:hover { border-color: var(--danger); color: var(--danger); }
.add-field-btn { background: none; border: 1.5px dashed var(--border); color: var(--text-3); padding: .4rem; font-size: .78rem; font-weight: 600; cursor: pointer; width: 100%; }
.add-field-btn:hover { border-color: var(--blue); color: var(--blue); }

/* Advanced */
.toggle-adv { background: none; border: 1.5px solid var(--border); color: var(--text-3); padding: .5rem 1rem; font-size: .78rem; font-weight: 600; cursor: pointer; text-align: left; }
.toggle-adv:hover { border-color: var(--blue); color: var(--blue); }
.adv-box { border: 1.5px solid var(--border); border-top: none; padding: 1rem; display: flex; flex-direction: column; gap: 1rem; background: var(--off-white); }
.toggle-row { display: flex; flex-direction: column; gap: .4rem; }
.toggle-label { display: flex; align-items: center; gap: .5rem; font-size: .82rem; font-weight: 500; color: var(--text-2); cursor: pointer; letter-spacing: 0; text-transform: none; }
.toggle-label input[type=checkbox] { width: auto; padding: 0; border: none; accent-color: var(--blue); }







.action-row { display: flex; gap: 4px; }
.save-btn { background: var(--white); border: 1.5px solid var(--border); color: var(--text-2); padding: .85rem 1.5rem; font-size: .78rem; font-weight: 700; letter-spacing: .1em; cursor: pointer; }
.save-btn:hover:not(:disabled) { border-color: var(--blue); color: var(--blue); }
.save-btn:disabled { opacity: .4; cursor: not-allowed; }
.start-btn { flex: 1; background: var(--blue); color: var(--white); border: none; padding: .85rem; font-size: .82rem; font-weight: 700; letter-spacing: .12em; cursor: pointer; display: flex; align-items: center; justify-content: center; gap: .5rem; }
.start-btn:hover:not(:disabled) { background: var(--blue-dark); }
.start-btn:disabled { opacity: .5; cursor: not-allowed; }

.error-msg { display: flex; align-items: center; gap: .5rem; background: #FEF2F2; border: 1.5px solid #FECACA; color: var(--danger); padding: .6rem .85rem; font-size: .85rem; font-weight: 500; }
.err-icon { width: 18px; height: 18px; background: var(--danger); color: #fff; font-weight: 900; font-size: .7rem; display: flex; align-items: center; justify-content: center; flex-shrink: 0; }
.spinner { width: 14px; height: 14px; border: 2px solid rgba(255,255,255,.3); border-top-color: #fff; border-radius: 50%; animation: spin .6s linear infinite; display: inline-block; }
@keyframes spin { to { transform: rotate(360deg); } }

@media (max-width: 800px) {
  .page { grid-template-columns: 1fr; }
  .brand-panel { padding: 1.5rem; }
}
</style>
