<template>
  <div class="dashboard">

    <!-- LOGIN OVERLAY -->
    <div v-if="!store.isAdmin || !store.terminalName" class="login-overlay">
      <div class="login-card">
        <div class="logo-large">
          <span class="lm-lg">Q</span>
          <span class="lt-lg">OFFLOAD</span>
        </div>
        <h2>Select Your Terminal</h2>
        <p>Choose which counter you are operating</p>

        <!-- Terminal picker -->
        <div v-if="store.terminals.length" class="terminal-picker">
          <button
            v-for="t in store.terminals" :key="t"
            class="term-pick-btn"
            :class="{ active: terminalInput === t }"
            @click="terminalInput = t"
          >{{ t }}</button>
        </div>
        <div v-else class="field">
          <label>TERMINAL NAME</label>
          <input v-model="terminalInput" placeholder="e.g. Counter 1, Window A" />
        </div>

        <div v-if="needsPin" class="field">
          <label>ADMIN PIN</label>
          <input v-model="pass" type="password" placeholder="PIN" @keyup.enter="doLogin" />
        </div>

        <p v-if="loginError" class="login-err">{{ loginError }}</p>
        <button class="login-btn" @click="doLogin" :disabled="loggingIn || !terminalInput">
          {{ loggingIn ? 'CONNECTING...' : 'START' }}
        </button>
      </div>
    </div>

    <!-- -- Top Bar -- -->
    <header class="topbar">
      <div class="tb-left">
        <div class="logo-sm">
          <span class="logo-mark-sm">Q</span>
          <span class="logo-text-sm">OFFLOAD</span>
        </div>
        <div class="divider-v" />
        <div class="queue-title">
          <span class="queue-label">ACTIVE QUEUE</span>
          <span class="queue-name">{{ store.queueName || 'Queue Session' }}</span>
        </div>
        <div class="divider-v" />
        <div class="terminal-tag">
          <span class="tt-lbl">{{ isTauri() ? 'HOST TERMINAL' : 'LOGGED IN AS' }}</span>
          <span class="tt-val">{{ store.terminalName || '-' }}</span>
        </div>
      </div>

      <div class="tb-stats">
        <div class="stat-block">
          <span class="stat-num">{{ store.queue.length }}</span>
          <span class="stat-lbl">WAITING</span>
        </div>
        <div class="stat-block accent">
          <span class="stat-num">{{ store.totalServed }}</span>
          <span class="stat-lbl">SERVED</span>
        </div>
        <div class="stat-block">
          <span class="stat-num">{{ store.allTickets.length }}</span>
          <span class="stat-lbl">TOTAL</span>
        </div>
      </div>

      <div class="tb-right">
        <div class="tb-clock">{{ clock }}</div>
        <div class="server-status" :class="store.started || !isTauri() ? 'on' : 'off'">
          <span class="status-dot" />
          <span class="status-txt">{{ (store.started || !isTauri()) ? 'ONLINE' : 'OFFLINE' }}</span>
        </div>
        <button class="tb-btn" @click="showVoice = true"><svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" style="margin-right:4px;vertical-align:middle"><path d="M12 1a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V4a3 3 0 0 0-3-3z"/><path d="M19 10v2a7 7 0 0 1-14 0v-2"/><line x1="12" y1="19" x2="12" y2="23"/><line x1="8" y1="23" x2="16" y2="23"/></svg>VOICE</button>
        <button class="tb-btn" @click="openQueueSettings">QUEUE</button>
        <button class="tb-btn" @click="showSettings = true">SYNC</button>
        <button v-if="isTauri()" class="tb-btn danger" @click="confirmStop = true">STOP</button>
        <button v-else class="tb-btn ghost" @click="doLogout">LOGOUT</button>
      </div>
    </header>

    <!-- -- Body -- -->
    <div v-if="store.wsDown" class="ws-down-banner">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg>
      Server connection lost. Other devices may be disconnected.
      <button class="ws-down-retry" @click="retryWs">Reconnect</button>
    </div>
    <div class="body" :class="'mobile-' + mobileTab">

      <!-- Left: Connect panel -->
      <aside class="sidebar" :class="{ 'mobile-visible': mobileTab === 'info' }">

        <div v-if="isTauri()" class="panel">
          <div class="panel-head">JOIN LINK (FOR USERS)</div>
          <div class="panel-body connect-body">
            <div class="qr-wrap">
              <img v-if="store.serverInfo?.qr" :src="`data:image/png;base64,${store.serverInfo.qr}`" class="qr-img" alt="QR" />
              <div v-else class="qr-placeholder qr-waiting">
                <svg class="qr-ph-icon" width="40" height="40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5"><rect x="3" y="3" width="7" height="7"/><rect x="14" y="3" width="7" height="7"/><rect x="3" y="14" width="7" height="7"/><rect x="5" y="5" width="3" height="3" fill="currentColor" stroke="none"/><rect x="16" y="5" width="3" height="3" fill="currentColor" stroke="none"/><rect x="5" y="16" width="3" height="3" fill="currentColor" stroke="none"/></svg>
                <span class="qr-ph-text">Start queue to generate QR</span>
              </div>
              <button v-if="store.serverInfo?.qr" class="qr-print-btn" @click="printQR" title="Print A4 QR">
                <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="6 9 6 2 18 2 18 9"/><path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"/><rect x="6" y="14" width="12" height="8"/></svg>
                PRINT
              </button>
            </div>
            <div class="url-row">
              <span class="url-val">{{ store.serverInfo?.url ?? currentUrl }}</span>
              <button class="copy-btn" @click="copy(store.serverInfo?.url ?? currentUrl)">       
                <svg v-if="copied === 'join'" width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3"><polyline points="20 6 9 17 4 12"/></svg><span v-else>COPY</span>
              </button>
            </div>
          </div>
        </div>

        <div v-if="isTauri()" class="panel">
          <div class="panel-head">ADMIN LINK (FOR STAFF)</div>
          <div class="panel-body">
             <div class="url-row">
               <span class="url-val">{{ currentUrl }}/admin</span>
               <button class="copy-btn" @click="copy(`${currentUrl}/admin`, 'admin')">       
                 <svg v-if="copied === 'admin'" width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3"><polyline points="20 6 9 17 4 12"/></svg><span v-else>COPY</span>
               </button>
             </div>
             <p class="connect-note">Share this with other counters on the same WiFi.</p>
          </div>
        </div>

        <div class="panel">
          <div class="panel-head">TERMINALS</div>
          <div class="panel-body">
            <div v-if="!store.terminals.length" class="empty-note">No terminals configured</div>
            <div v-for="(t, i) in store.terminals" :key="i" class="terminal-row" :class="{ active: t === store.terminalName }">
              <span v-if="editingTerminal !== i" class="term-name">{{ t }}<span v-if="t === store.terminalName" class="term-you">YOU</span></span>
              <input v-else v-model="termEditVal" class="term-edit-input" @keydown.enter="saveTerminal(i)" @keydown.escape="editingTerminal = null" @blur="saveTerminal(i)" />
              <div class="term-actions">
                <button class="term-btn" @click="startEditTerminal(i, t)" title="Rename"><svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"/><path d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z"/></svg></button>
                <button class="term-btn danger" @click="store.removeTerminal(t)" title="Remove">&#x2715;</button>
              </div>
            </div>
            <div class="add-terminal-row">
              <input v-model="newTerminal" class="term-add-input" placeholder="Add terminal..." @keydown.enter="addTerminal" />
              <button class="term-add-btn" @click="addTerminal">+</button>
            </div>
          </div>
        </div>

        <div class="panel">
          <div class="panel-head">SERVICES</div>
          <div class="panel-body">
            <div v-for="s in store.services" :key="s" class="service-row">
              <div class="svc-info">
                <span class="service-name">{{ s }}</span>
                <span v-if="store.serviceTerminals?.[s]?.length" class="svc-terminals">
                  {{ store.serviceTerminals[s].join(', ') }}
                </span>
              </div>
              <span class="service-badge">{{ queueCountFor(s) }}</span>
            </div>
          </div>
        </div>

      </aside>

      <!-- Center: Now serving -->
      <main class="main" :class="{ 'mobile-visible': mobileTab === 'serve' }">
        <div class="serving-wrap">

          <div class="serving-label-row">
            <span class="serving-label">NOW SERVING</span>
            <span v-if="store.lastCalled" class="last-called">
              PREV: #{{ store.lastCalled.number }}
            </span>
          </div>

          <div class="serving-number" :class="{ flash: justCalled }" @click="showDetails(store.currentTicket)">
            {{ store.currentTicket?.number ?? '-' }}
          </div>

          <div v-if="store.currentTicket" class="serving-detail" @click="showDetails(store.currentTicket)">
            <div class="serving-main-info">
              <span class="service-tag">{{ store.currentTicket.service }}</span>
              <span class="serving-person">{{ store.currentTicket.name }} <span v-if="store.currentTicket.phone" class="serving-phone">{{ store.currentTicket.phone }}</span></span>
            </div>
            <div v-if="store.currentTicket.terminal_name" class="serving-loc">
               AT <strong>{{ store.currentTicket.terminal_name }}</strong>
            </div>
            <button class="details-link">Details &#x203A;</button>
          </div>
          <div v-else class="serving-empty">No ticket called yet</div>

          <button
            class="call-btn"
            @click="callNext"
            :disabled="!store.queue.length"
          >
            <span v-if="!store.queue.length">QUEUE EMPTY</span>
            <span v-else>CALL NEXT &#x203A;</span>
          </button>

          <div v-if="store.error" class="call-error" @click="store.error = null">
            ! {{ store.error }}
          </div>

        </div>
      </main>

      <!-- Right: Queue list -->
      <section class="queue-panel" :class="{ 'mobile-visible': mobileTab === 'queue' }">

        <div class="panel-head queue-panel-head">
          <div class="tabs">
            <button :class="['tab', { active: tab === 'waiting' }]" @click="tab = 'waiting'">
              WAITING <span class="tab-n">{{ store.queue.length }}</span>
            </button>
            <button :class="['tab', { active: tab === 'all' }]" @click="tab = 'all'">
              ALL <span class="tab-n">{{ store.allTickets.length }}</span>
            </button>
            <button :class="['tab', { active: tab === 'analytics' }]" @click="tab = 'analytics'">
              STATS
            </button>
          </div>
          <button v-if="store.allTickets.length" class="clear-btn" @click="confirmClear = true">
            CLEAR
          </button>
        </div>

        <ul v-if="tab !== 'analytics'" class="ticket-list">
          <li
            v-for="t in displayedTickets"
            :key="t.id"
            class="ticket-row"
            :class="[t.status, { priority: t.priority }]"
            @click="showDetails(t)"
            @contextmenu.prevent="openPriorityMenu(t, $event)"
            @touchstart="onTouchStart(t, $event)"
            @touchend="onTouchEnd"
          >
            <span class="t-num">#{{ t.number }}</span>
            <div class="t-info">
              <span class="t-service">{{ t.service }}</span>
              <span class="t-name">{{ t.name }}
                <span v-if="t.priority" class="t-vip">VIP</span>
              </span>
              <span v-if="t.terminal_name" class="t-loc">@ {{ t.terminal_name }}</span>
            </div>
            <span class="t-status" :class="t.status">{{ t.status.toUpperCase() }}</span>
            <span v-if="t.rating" class="t-rating">{{ '★'.repeat(t.rating) }}</span>
          </li>
          <li v-if="!displayedTickets.length" class="empty-row">
            No tickets yet
          </li>
        </ul>

        <!-- Priority context menu -->
        <div v-if="priorityMenu.show" class="ctx-menu" :style="{ top: priorityMenu.y + 'px', left: priorityMenu.x + 'px' }" @click.stop>
          <div class="ctx-head">#{{ priorityMenu.ticket?.number }} {{ priorityMenu.ticket?.name }}</div>
          <button class="ctx-item" @click="moveToFront">
            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><polyline points="17 11 12 6 7 11"/><polyline points="17 18 12 13 7 18"/></svg>
            Move to Front
          </button>
          <button class="ctx-item" @click="moveToPosition(2)" :disabled="store.queue.length < 2">
            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><polyline points="17 15 12 10 7 15"/></svg>
            Move to 2nd
          </button>
          <div class="ctx-divider" />
          <button class="ctx-item ctx-cancel" @click="priorityMenu.show = false">Cancel</button>
        </div>
        <div v-if="priorityMenu.show" class="ctx-backdrop" @click="priorityMenu.show = false" />

        <!-- Analytics panel -->
        <div v-if="tab === 'analytics'" class="analytics-panel">
          <div class="an-stat-grid">
            <div class="an-stat">
              <span class="an-num">{{ store.totalServed }}</span>
              <span class="an-lbl">SERVED</span>
            </div>
            <div class="an-stat">
              <span class="an-num">{{ store.queue.length }}</span>
              <span class="an-lbl">WAITING</span>
            </div>
            <div class="an-stat">
              <span class="an-num">{{ store.allTickets.length }}</span>
              <span class="an-lbl">TOTAL</span>
            </div>
            <div class="an-stat">
              <span class="an-num">{{ avgWaitDisplay }}</span>
              <span class="an-lbl">AVG WAIT</span>
            </div>
          </div>

          <div class="an-section-head">BY SERVICE</div>
          <div v-for="s in store.services" :key="s" class="an-svc-row">
            <span class="an-svc-name">{{ s }}</span>
            <div class="an-svc-bar-wrap">
              <div class="an-svc-bar" :style="{ width: svcPct(s) + '%' }" />
            </div>
            <span class="an-svc-count">{{ svcCount(s) }}</span>
          </div>

          <div class="an-section-head">BY TERMINAL</div>
          <div v-for="t in store.terminals" :key="t" class="an-svc-row">
            <span class="an-svc-name">{{ t }}</span>
            <div class="an-svc-bar-wrap">
              <div class="an-svc-bar an-bar-green" :style="{ width: termPct(t) + '%' }" />
            </div>
            <span class="an-svc-count">{{ termCount(t) }}</span>
          </div>

          <div class="an-section-head">RATINGS BY SERVICE</div>
          <div v-for="s in store.services" :key="'r'+s" class="an-svc-row">
            <span class="an-svc-name">{{ s }}</span>
            <span class="an-rating-stars">
              <span v-for="n in 5" :key="n" :class="['an-star', { filled: n <= Math.round(svcAvgRating(s)) }]">&#9733;</span>
            </span>
            <span class="an-svc-count">{{ svcAvgRating(s) > 0 ? svcAvgRating(s).toFixed(1) : '--' }}</span>
          </div>
        </div>

      </section>
    </div>

    <!-- -- Ticket Details Modal -- -->
    <div v-if="selectedTicket" class="overlay" @click.self="selectedTicket = null">
      <div class="modal">
        <div class="modal-head">
          <span>TICKET #{{ selectedTicket.number }} DETAILS</span>
          <button class="modal-close" @click="selectedTicket = null">&#x2715;</button>
        </div>
        <div class="modal-body ticket-details">
          <div class="detail-grid">
            <div class="dg-item">
              <label>NAME</label>
              <div class="dg-val">{{ selectedTicket.name }}</div>
            </div>
            <div class="dg-item">
              <label>SERVICE</label>
              <div class="dg-val">{{ selectedTicket.service }}</div>
            </div>
            <div class="dg-item">
              <label>STATUS</label>
              <div class="dg-val"><span class="t-status" :class="selectedTicket.status">{{ selectedTicket.status.toUpperCase() }}</span></div>
            </div>
            <div class="dg-item">
              <label>TERMINAL</label>
              <div class="dg-val">{{ selectedTicket.terminal_name || 'Not assigned' }}</div>
            </div>
            <div class="dg-item">
              <label>RATING</label>
              <div class="dg-val">{{ selectedTicket.rating ? '★'.repeat(selectedTicket.rating) + ' (' + selectedTicket.rating + '/5)' : 'Not rated' }}</div>
            </div>
          </div>
          
          <div class="fields-section">
            <label>CUSTOM FIELDS</label>
            <div v-if="Object.keys(selectedTicket.fields || {}).length === 0" class="no-fields">No additional information provided</div>
            <div v-else class="fields-grid">
              <div v-for="(val, key) in selectedTicket.fields" :key="key" class="field-item">
                <span class="field-key">{{ getFieldLabel(selectedTicket.service, key) }}</span>
                <div v-if="isImage(val)" class="field-img-wrap">
                   <img :src="val" alt="field" class="field-img" />
                </div>
                <div v-else-if="isFile(val)" class="field-file">
                   <a :href="val" target="_blank" class="file-link"><svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" style="margin-right:4px;vertical-align:middle"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>Download File</a>
                </div>
                <div v-else class="field-val">{{ val }}</div>
              </div>
            </div>
          </div>
        </div>
        <div class="modal-foot">
          <button class="modal-btn ghost" @click="selectedTicket = null">CLOSE</button>
        </div>
      </div>
    </div>

    <!-- ... Other Modals ... -->
    <div v-if="showVoice" class="overlay" @click.self="showVoice = false">
      <div class="modal modal-wide">
        <div class="modal-head"><span>VOICE SETTINGS</span><button class="modal-close" @click="showVoice = false">&#x2715;</button></div>
        <div class="modal-body">

          <div class="field">
            <label>ENGINE</label>
            <div class="engine-row">
              <button
                v-for="e in engines" :key="e.id"
                class="engine-btn" :class="{ active: store.ttsEngine === e.id }"
                @click="store.ttsEngine = e.id; localStorage.setItem('offload_tts_engine', e.id)"
              >
                <span class="engine-name">{{ e.name }}</span>
                <span class="engine-desc">{{ e.desc }}</span>
              </button>
            </div>
          </div>

          <div class="field">
            <label>LANGUAGE</label>
            <select v-model="selectedLang" @change="onLangChange" class="lang-select">
              <optgroup v-for="group in langGroups" :key="group.label" :label="group.label">
                <option v-for="l in group.langs" :key="l.code" :value="l.code">{{ l.name }}</option>
              </optgroup>
            </select>
          </div>

          <div v-if="store.ttsEngine === 'browser'" class="field">
            <label>VOICE <span class="voice-count">({{ voicesForLang.length }} available)</span></label>
            <div v-if="!voicesForLang.length" class="voice-none">
              No voices installed for this language.
              <a :href="osVoiceGuide" target="_blank" class="install-link">How to install voices &#x2197;</a>
            </div>
            <div v-else class="voice-list">
              <button
                v-for="v in voicesForLang" :key="v.voiceURI"
                class="voice-item" :class="{ active: store.ttsVoiceURI === v.voiceURI }"
                @click="store.setVoice(v.voiceURI, v.lang, 'browser')"
              >
                <div class="vi-name">{{ v.name }}</div>
                <div class="vi-meta">
                  <span class="vi-lang">{{ v.lang }}</span>
                  <span v-if="v.localService" class="vi-local">LOCAL</span>
                  <span v-else class="vi-remote">ONLINE</span>
                </div>
              </button>
            </div>
          </div>

          <div v-if="store.ttsEngine === 'google'" class="field">
            <div class="info-box">
              Uses Google Translate TTS &mdash; free, no API key, requires internet.<br>
              Supports Kiswahili (<code>sw</code>), Arabic, Hindi, and 60+ languages.
            </div>
          </div>

          <div class="field">
            <label>TEST</label>
            <button class="test-btn" @click="testVoice">&#x25B6; Speak Test</button>
          </div>
        </div>
        <div class="modal-foot">
          <button class="modal-btn ghost" @click="showVoice = false">CLOSE</button>
        </div>
      </div>
    </div>

    <!-- Queue Settings Modal -->
    <div v-if="showQueueSettings" class="overlay" @click.self="showQueueSettings = false">
      <div class="modal modal-wide">
        <div class="modal-head"><span>QUEUE SETTINGS</span><button class="modal-close" @click="showQueueSettings = false">&#x2715;</button></div>
        <div class="modal-body">
          <div class="field">
            <label>QUEUE NAME</label>
            <input v-model="qs.queueName" placeholder="Queue name" />
          </div>
          <div class="field">
            <label>SERVICES</label>
            <div class="chip-input-wrap">
              <div class="chips">
                <span v-for="(s, i) in qs.services" :key="i" class="chip">
                  {{ s }}
                  <button class="chip-x" @click.stop="qs.services.splice(i,1)">&#x2715;</button>
                </span>
                <input v-model="qsSvcDraft" class="chip-input" placeholder="Add service, Enter" @keydown.enter.prevent="addQsSvc" />
              </div>
            </div>
          </div>
          <div class="field">
            <label>TERMINALS</label>
            <div class="chip-input-wrap">
              <div class="chips">
                <span v-for="(t, i) in qs.terminals" :key="i" class="chip chip-green">
                  {{ t }}
                  <button class="chip-x" @click.stop="qs.terminals.splice(i,1)">&#x2715;</button>
                </span>
                <input v-model="qsTermDraft" class="chip-input" placeholder="Add terminal, Enter" @keydown.enter.prevent="addQsTerm" />
              </div>
            </div>
          </div>
          <div class="field">
            <label>PHONE NUMBER FIELD</label>
            <div class="toggle-row">
              <label class="toggle-label"><input type="checkbox" v-model="qs.queueConfig.phone_enabled" /> Show phone field on join screen</label>
              <label class="toggle-label" v-if="qs.queueConfig.phone_enabled"><input type="checkbox" v-model="qs.queueConfig.phone_required" /> Required</label>
            </div>
          </div>

          <div class="field">
            <label>SERVICE &rarr; TERMINAL ASSIGNMENT</label>
            <p class="field-note" style="margin-bottom:.5rem">Assign which terminals handle each service. Unassigned services go to any terminal.</p>
            <div class="svc-term-grid">
              <div v-for="svc in qs.services" :key="svc" class="svc-term-row">
                <span class="svc-term-name">{{ svc }}</span>
                <div class="svc-term-chips">
                  <button
                    v-for="t in qs.terminals" :key="t"
                    class="svc-term-chip"
                    :class="{ active: (qs.serviceTerminals[svc] || []).includes(t) }"
                    type="button"
                    @click="toggleServiceTerminal(svc, t)"
                  >{{ t }}</button>
                </div>
              </div>
            </div>
          </div>
        </div>
        <div class="modal-foot">
          <button class="modal-btn ghost" @click="showQueueSettings = false">CANCEL</button>
          <button class="modal-btn primary" @click="saveQueueSettings">SAVE</button>
        </div>
      </div>
    </div>

    <!-- Cloud Sync Modal -->
    <div v-if="showSettings" class="overlay" @click.self="showSettings = false">
      <div class="modal">
        <div class="modal-head"><span>CLOUD SYNC</span><button class="modal-close" @click="showSettings = false">&#x2715;</button></div>
        <div class="modal-body">
          <div class="field"><label>LARAVEL API URL</label><input v-model="cloudUrl" placeholder="https://your-api.com" /></div>
          <div class="field"><label>BEARER TOKEN</label><input v-model="cloudToken" type="password" placeholder="JWT token" /></div>
          <p v-if="syncMsg" class="sync-msg" :class="syncOk ? 'ok' : 'fail'">{{ syncMsg }}</p>
        </div>
        <div class="modal-foot">
          <button class="modal-btn ghost" @click="showSettings = false">CANCEL</button>
          <button class="modal-btn primary" @click="sync" :disabled="store.syncing">SYNC NOW</button>
        </div>
      </div>
    </div>

    <div v-if="confirmStop" class="overlay" @click.self="confirmStop = false">
      <div class="modal">
        <div class="modal-head"><span>STOP QUEUE?</span><button class="modal-close" @click="confirmStop = false">&#x2715;</button></div>
        <div class="modal-body"><p class="modal-note">This stops the local server. All connected users will be disconnected.</p></div>
        <div class="modal-foot">
          <button class="modal-btn ghost" @click="confirmStop = false">CANCEL</button>
          <button class="modal-btn danger" @click="stopQueue">STOP QUEUE</button>
        </div>
      </div>
    </div>

    <div v-if="confirmClear" class="overlay" @click.self="confirmClear = false">
      <div class="modal">
        <div class="modal-head"><span>CLEAR ALL TICKETS?</span><button class="modal-close" @click="confirmClear = false">&#x2715;</button></div>
        <div class="modal-body"><p class="modal-note">This will permanently delete all tickets. This cannot be undone.</p></div>
        <div class="modal-foot">
          <button class="modal-btn ghost" @click="confirmClear = false">CANCEL</button>
          <button class="modal-btn danger" @click="clearAll">CLEAR ALL</button>
        </div>
      </div>
    </div>

    <!-- Mobile bottom nav -->
    <nav class="mobile-nav">
      <button :class="['mnav-btn', { active: mobileTab === 'serve' }]" @click="mobileTab = 'serve'">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg>
        <span>SERVE</span>
      </button>
      <button :class="['mnav-btn', { active: mobileTab === 'queue' }]" @click="mobileTab = 'queue'">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="8" y1="6" x2="21" y2="6"/><line x1="8" y1="12" x2="21" y2="12"/><line x1="8" y1="18" x2="21" y2="18"/><line x1="3" y1="6" x2="3.01" y2="6"/><line x1="3" y1="12" x2="3.01" y2="12"/><line x1="3" y1="18" x2="3.01" y2="18"/></svg>
        <span>QUEUE <span v-if="store.queue.length" class="mnav-badge">{{ store.queue.length }}</span></span>
      </button>
      <button :class="['mnav-btn', { active: mobileTab === 'info' }]" @click="mobileTab = 'info'">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg>
        <span>INFO</span>
      </button>
    </nav>


  </div>
</template>

<script setup>
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { useRouter } from 'vue-router'
import { useQueueStore } from '../stores/queue'

const store = useQueueStore()
const router = useRouter()

const tab            = ref('waiting')
const showSettings   = ref(false)
const showVoice      = ref(false)
const showQueueSettings = ref(false)
const confirmStop    = ref(false)
const confirmClear   = ref(false)
const selectedTicket = ref(null)
const justCalled     = ref(false)
const copied         = ref(null)
const cloudUrl       = ref('')
const cloudToken     = ref('')
const syncMsg        = ref('')
const syncOk         = ref(false)

const terminalInput  = ref('')
const pass           = ref('')
const loggingIn      = ref(false)
const loginError     = ref('')
const needsPin       = ref(false)

const clock = ref('')
let clockTimer = null
function updateClock() {
  const now = new Date()
  clock.value = now.toLocaleDateString([], { weekday: 'short', month: 'short', day: 'numeric' })
    + '  ' + now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' })
}

const mobileTab      = ref('serve')
const showSidebar    = ref(false)
const newTerminal     = ref('')
const editingTerminal = ref(null)
const termEditVal     = ref('')

// Queue settings modal state
const qs = ref({ queueName: '', services: [], terminals: [], queueConfig: { phone_enabled: true, phone_required: false }, serviceTerminals: {} })
const qsSvcDraft  = ref('')
const qsTermDraft = ref('')

function openQueueSettings() {
  qs.value = {
    queueName:        store.queueName,
    services:         [...store.services],
    terminals:        [...store.terminals],
    queueConfig:      { ...store.queueConfig },
    serviceTerminals: JSON.parse(JSON.stringify(store.serviceTerminals || {})),
  }
  showQueueSettings.value = true
}
function toggleServiceTerminal(svc, terminal) {
  const map = qs.value.serviceTerminals
  if (!map[svc]) map[svc] = []
  const idx = map[svc].indexOf(terminal)
  if (idx === -1) map[svc].push(terminal)
  else map[svc].splice(idx, 1)
}
function addQsSvc()  { const v = qsSvcDraft.value.trim();  if (v && !qs.value.services.includes(v))  { qs.value.services.push(v);  qsSvcDraft.value = '' } }
function addQsTerm() { const v = qsTermDraft.value.trim(); if (v && !qs.value.terminals.includes(v)) { qs.value.terminals.push(v); qsTermDraft.value = '' } }
function saveQueueSettings() {
  store.updateSettings(qs.value)
  showQueueSettings.value = false
}

// Analytics
const svcCount  = (s) => store.allTickets.filter(t => t.service === s).length
const termCount = (t) => store.allTickets.filter(tk => tk.terminal_name === t).length
const svcPct    = (s) => { const max = Math.max(1, ...store.services.map(svcCount)); return Math.round(svcCount(s) / max * 100) }
const termPct   = (t) => { const max = Math.max(1, ...store.terminals.map(termCount)); return Math.round(termCount(t) / max * 100) }
const svcAvgRating = (s) => {
  const rated = store.allTickets.filter(t => t.service === s && t.rating)
  if (!rated.length) return 0
  return rated.reduce((sum, t) => sum + t.rating, 0) / rated.length
}
const avgWaitDisplay = computed(() => {
  const served = store.allTickets.filter(t => t.status === 'called' && t.created_at && t.called_at)
  if (!served.length) return '--'
  const avg = served.reduce((sum, t) => sum + (new Date(t.called_at) - new Date(t.created_at)), 0) / served.length
  return Math.round(avg / 60000) + 'm'
})

function saveTerminal(i) {
  const newName = termEditVal.value.trim()
  if (newName) store.renameTerminal(store.terminals[i], newName)
  editingTerminal.value = null
}
function addTerminal() {
  const v = newTerminal.value.trim()
  if (v) { store.addTerminal(v); newTerminal.value = '' }
}

const isTauri = () => typeof window !== 'undefined' && !!window.__TAURI_INTERNALS__
const currentUrl = computed(() => `http://${window.location.host}`)
const { localStorage } = window

const displayedTickets = computed(() =>
  tab.value === 'waiting' ? store.queue : store.allTickets
)

const activeTerminals = computed(() => {
  const t = new Set(store.allTickets.map(t => t.terminal_name).filter(Boolean))
  return Array.from(t)
})

function queueCountFor(s) {
  return store.queue.filter(t => t.service === s).length
}

async function doLogin() {
  if (!terminalInput.value) return
  loggingIn.value  = true
  loginError.value = ''
  if (isTauri()) {
    // Tauri host: just set terminal name and restore session
    store.terminalName = terminalInput.value
    localStorage.setItem('offload_terminal_name', terminalInput.value)
    await store.restoreSession()
    store._connectWs()
    store.isAdmin = true
    loggingIn.value = false
    return
  }
  // Web admin: authenticate with server
  const ok = await store.login(pass.value, terminalInput.value)
  loggingIn.value = false
  if (!ok) {
    if (store.error?.includes('already in use')) {
      loginError.value = store.error
      store.error = null
    } else if (!pass.value) {
      needsPin.value = true
      loginError.value = 'PIN required'
    } else {
      loginError.value = 'Invalid PIN'
    }
  }
}

function printQR() {
  const qr   = store.serverInfo?.qr
  const url  = store.serverInfo?.url ?? currentUrl.value
  const name = store.queueName || 'Offload Queue'
  // Build a hidden iframe for printing — works on mobile where window.open is blocked
  const existing = document.getElementById('offload-print-frame')
  if (existing) existing.remove()
  const iframe = document.createElement('iframe')
  iframe.id = 'offload-print-frame'
  iframe.style.cssText = 'position:fixed;top:-9999px;left:-9999px;width:0;height:0;border:none;'
  document.body.appendChild(iframe)
  const doc = iframe.contentDocument || iframe.contentWindow.document
  doc.open()
  doc.write(`<!DOCTYPE html><html><head><title>${name} QR</title><style>
    *{margin:0;padding:0;box-sizing:border-box}
    body{font-family:system-ui,sans-serif;display:flex;flex-direction:column;align-items:center;justify-content:center;min-height:100vh;padding:2cm;background:#fff}
    h1{font-size:2rem;font-weight:900;letter-spacing:-.02em;margin-bottom:.5rem;text-align:center}
    p{font-size:1rem;color:#64748B;margin-bottom:2rem;text-align:center}
    img{width:18cm;height:18cm;display:block}
    .url{margin-top:1.5rem;font-size:.9rem;color:#1D4ED8;font-weight:600;word-break:break-all;text-align:center}
    @media print{@page{size:A4;margin:1cm}}
  </style></head><body>
    <h1>${name}</h1>
    <p>Scan to join the queue</p>
    <img src="data:image/png;base64,${qr}" />
    <div class="url">${url}</div>
  </body></html>`)
  doc.close()
  iframe.onload = () => {
    iframe.contentWindow.focus()
    iframe.contentWindow.print()
    setTimeout(() => iframe.remove(), 2000)
  }
}

// Priority / VIP
const priorityMenu = ref({ show: false, ticket: null, x: 0, y: 0 })
let touchTimer = null

function openPriorityMenu(ticket, event) {
  if (ticket.status !== 'waiting') return
  const rect = event.currentTarget?.getBoundingClientRect?.() ?? { left: event.clientX, top: event.clientY }
  priorityMenu.value = {
    show: true, ticket,
    x: Math.min(event.clientX, window.innerWidth - 180),
    y: Math.min(event.clientY, window.innerHeight - 140),
  }
}

function onTouchStart(ticket, event) {
  if (ticket.status !== 'waiting') return
  touchTimer = setTimeout(() => {
    const t = event.touches[0]
    openPriorityMenu(ticket, { clientX: t.clientX, clientY: t.clientY })
    if ('vibrate' in navigator) navigator.vibrate(40)
  }, 600)
}

function onTouchEnd() { clearTimeout(touchTimer) }

async function moveToFront() {
  await store.reorderTicket(priorityMenu.value.ticket.id, 1)
  priorityMenu.value.show = false
}

async function moveToPosition(pos) {
  await store.reorderTicket(priorityMenu.value.ticket.id, pos)
  priorityMenu.value.show = false
}

function retryWs() {
  store.wsDown = false
  store._connectWs()
}

function doLogout() {
  store.logout()
  pass.value          = ''
  terminalInput.value = ''
  needsPin.value      = false
}

async function callNext() {
  await store.callNext()
  justCalled.value = true
  setTimeout(() => justCalled.value = false, 400)
}

async function sync() {
  syncMsg.value = ''
  const msg = await store.syncCloud(cloudUrl.value, cloudToken.value)
  syncOk.value = !msg?.toLowerCase().includes('fail') && !msg?.toLowerCase().includes('error')
  syncMsg.value = msg
}

function stopQueue() {
  if (isTauri()) {
    import('@tauri-apps/api/core').then(({ invoke }) => invoke('stop_server').catch(() => {}))
  }
  store.stop()
  confirmStop.value = false
  router.push('/')
}

async function clearAll() {
  await store.clearQueue()
  confirmClear.value = false
}

function copy(text, type = 'join') {
  if (!text) return
  navigator.clipboard.writeText(text)
  copied.value = type
  setTimeout(() => copied.value = null, 1500)
}

function showDetails(t) {
  if (!t) return
  selectedTicket.value = t
}

function formatDate(iso) {
  if (!iso) return ''
  return new Date(iso).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
}

function getFieldLabel(svcName, fieldName) {
  const svcFields = store.fields[svcName] || []
  const field = svcFields.find(f => f.name === fieldName)
  return field ? field.label : fieldName
}

function isImage(val) { return typeof val === 'string' && val.startsWith('data:image/') }
function isFile(val) { return typeof val === 'string' && val.startsWith('data:') && !val.startsWith('data:image/') }

// -- Voice --
const selectedLang = ref(store.ttsLang || 'en')

const engines = [
  { id: 'browser', name: 'System Voices',  desc: 'Uses OS installed voices' },
  { id: 'google',  name: 'Google TTS',     desc: 'Free, needs internet, 60+ languages' },
]

const langGroups = [
  { label: 'Common', langs: [
    { code: 'en',    name: 'English' },
    { code: 'sw',    name: 'Kiswahili' },
    { code: 'fr',    name: 'French' },
    { code: 'ar',    name: 'Arabic' },
    { code: 'es',    name: 'Spanish' },
    { code: 'pt',    name: 'Portuguese' },
    { code: 'hi',    name: 'Hindi' },
    { code: 'zh',    name: 'Chinese' },
    { code: 'de',    name: 'German' },
    { code: 'ru',    name: 'Russian' },
  ]},
  { label: 'African', langs: [
    { code: 'sw',    name: 'Kiswahili' },
    { code: 'yo',    name: 'Yoruba' },
    { code: 'ha',    name: 'Hausa' },
    { code: 'ig',    name: 'Igbo' },
    { code: 'am',    name: 'Amharic' },
    { code: 'so',    name: 'Somali' },
    { code: 'zu',    name: 'Zulu' },
    { code: 'af',    name: 'Afrikaans' },
  ]},
]

const voicesForLang = computed(() =>
  store.availableVoices.filter(v =>
    v.lang.toLowerCase().startsWith(selectedLang.value.toLowerCase())
  )
)

const osVoiceGuide = computed(() => {
  const ua = navigator.userAgent
  if (/Windows/i.test(ua)) return 'https://support.microsoft.com/en-us/windows/download-language-pack-for-speech-in-windows-10-d5a6b612-b3ae-423f-afa5-4f6caf1ec5d3'
  if (/Mac/i.test(ua))     return 'https://support.apple.com/guide/mac-help/change-the-voice-your-mac-uses-to-speak-text-mchlp2290/mac'
  return 'https://www.google.com/search?q=install+tts+voices+' + navigator.platform
})

function onLangChange() {
  store.ttsLang = selectedLang.value
  localStorage.setItem('offload_tts_lang', selectedLang.value)
  // Auto-select first available voice for this language
  const first = voicesForLang.value[0]
  if (first) store.setVoice(first.voiceURI, first.lang, 'browser')
  else store.ttsVoiceURI = ''
}

function testVoice() {
  store._speak('42', store.terminalName || 'Counter 1')
}

onMounted(async () => {
  updateClock()
  clockTimer = setInterval(updateClock, 1000)
  const meta = localStorage.getItem('offload_queue_meta')
  if (meta) {
    const { queueName, services, fields, terminals, queueConfig, serviceTerminals } = JSON.parse(meta)
    if (queueName)  store.queueName  = queueName
    if (services?.length)             store.services   = services
    if (fields && Object.keys(fields).length) store.fields = fields
    if (terminals?.length)            store.terminals  = terminals
    if (queueConfig)                  store.queueConfig = queueConfig
    if (serviceTerminals)             store.serviceTerminals = serviceTerminals
  }

  if (store.serverInfo && !store.started) {
    store.started = true
  }

  // Always clear terminal selection so user picks on every launch
  store.terminalName = ''
  store.loadVoices()

  if (isTauri()) {
    store._connectWs()
  } else {
    try {
      const [sRes, fRes, tRes] = await Promise.all([
        fetch('/api/services'),
        fetch('/api/fields'),
        fetch('/api/terminals'),
      ])
      if (sRes.ok) store.services  = await sRes.json()
      if (fRes.ok) store.fields    = await fRes.json()
      if (tRes.ok) store.terminals = await tRes.json()
    } catch (_) {}

    // Try to resume existing terminal session for this device
    const resumedTerminal = await store.resumeTerminal()
    if (resumedTerminal) {
      // Device still owns this terminal - restore silently
      store.terminalName = resumedTerminal
      terminalInput.value = resumedTerminal
      store.isAdmin = true
      await store.restoreSession()
      store._connectWs()
    } else {
      // No active session - show terminal picker
      store.isAdmin = false
    }
  }


})
onUnmounted(() => clearInterval(clockTimer))

</script>

<style scoped>
.dashboard { display: flex; flex-direction: column; height: 100dvh; overflow: hidden; background: var(--off-white); position: relative; }

/* Thin scrollbars */
* { scrollbar-width: thin; scrollbar-color: var(--border) transparent; }
*::-webkit-scrollbar { width: 4px; height: 4px; }
*::-webkit-scrollbar-track { background: transparent; }
*::-webkit-scrollbar-thumb { background: var(--border); }
*::-webkit-scrollbar-thumb:hover { background: var(--text-4); }

/* Login Overlay */
.login-overlay { position: absolute; inset: 0; z-index: 1000; background: var(--blue-dark); display: flex; align-items: center; justify-content: center; padding: 1rem; }
.login-card { background: var(--white); padding: 2.5rem; width: 100%; max-width: 440px; display: flex; flex-direction: column; gap: 1.25rem; border: 4px solid var(--text); }
.logo-large { display: flex; align-items: center; gap: .75rem; justify-content: center; margin-bottom: 1rem; }
.lm-lg { width: 48px; height: 48px; background: var(--blue-dark); color: #fff; display: flex; align-items: center; justify-content: center; font-size: 1.5rem; font-weight: 900; }
.lt-lg { font-size: 1.5rem; font-weight: 900; letter-spacing: .15em; }
.login-card h2 { text-align: center; font-weight: 800; font-size: 1.4rem; }
.login-card p { text-align: center; font-size: .9rem; color: var(--text-3); margin-top: -.5rem; }
.login-err { color: var(--danger); font-size: .85rem; font-weight: 600; text-align: center; background: #FEF2F2; padding: .5rem; }
.login-btn { background: var(--blue); color: #fff; padding: 1.1rem; border: none; font-weight: 700; letter-spacing: .1em; cursor: pointer; }
.login-btn:disabled { opacity: .5; }
.terminal-picker { display: grid; grid-template-columns: repeat(auto-fill, minmax(140px, 1fr)); gap: 6px; }
.term-pick-btn { background: var(--white); border: 2px solid var(--border); color: var(--text-2); padding: .85rem .5rem; font-size: .9rem; font-weight: 600; cursor: pointer; text-align: center; transition: all .1s; }
.term-pick-btn:hover { border-color: var(--blue); color: var(--blue); }
.term-pick-btn.active { background: var(--blue); border-color: var(--blue); color: var(--white); font-weight: 700; }

/* Topbar */
.topbar { display: flex; align-items: center; background: var(--white); border-bottom: 2px solid var(--text); padding: 0 1rem; padding-top: env(safe-area-inset-top); min-height: calc(56px + env(safe-area-inset-top)); gap: .75rem; flex-shrink: 0; flex-wrap: wrap; }
.tb-left { display: flex; align-items: center; gap: .6rem; flex: 1; min-width: 0; }
.logo-sm { display: flex; align-items: center; gap: .4rem; flex-shrink: 0; }
.logo-mark-sm { width: 30px; height: 30px; background: var(--blue-dark); color: var(--white); font-size: .9rem; font-weight: 900; display: flex; align-items: center; justify-content: center; }
.logo-text-sm { font-size: .8rem; font-weight: 900; letter-spacing: .15em; color: var(--text); }
.divider-v { width: 1px; height: 24px; background: var(--border); flex-shrink: 0; }
.queue-title { display: flex; flex-direction: column; min-width: 0; }
.queue-label { font-size: .6rem; font-weight: 700; letter-spacing: .12em; color: var(--text-3); display: block; }
.queue-name { font-size: .88rem; font-weight: 700; color: var(--text); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 180px; }
.terminal-tag { display: flex; flex-direction: column; flex-shrink: 0; }
.tt-lbl { font-size: .55rem; font-weight: 700; color: var(--text-3); }
.tt-val { font-size: .82rem; font-weight: 800; color: var(--blue); white-space: nowrap; }

.tb-stats { display: flex; gap: 1px; flex-shrink: 0; }
.stat-block { display: flex; flex-direction: column; align-items: center; padding: 0 .85rem; border-left: 1px solid var(--border); }
.stat-block.accent .stat-num { color: var(--blue); }
.stat-num { font-size: 1.1rem; font-weight: 900; line-height: 1.1; }
.stat-lbl { font-size: .55rem; font-weight: 700; letter-spacing: .1em; color: var(--text-3); }

.tb-right { display: flex; align-items: center; gap: .35rem; flex-shrink: 0; }
.server-status { display: flex; align-items: center; gap: .35rem; font-size: .62rem; font-weight: 700; letter-spacing: .08em; padding: .25rem .6rem; border: 1.5px solid; white-space: nowrap; }
.server-status.on { border-color: var(--success); color: var(--success); }
.server-status.off { border-color: var(--border); color: var(--text-3); }
.status-dot { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0; }
.server-status.on .status-dot { background: var(--success); }
.server-status.off .status-dot { background: var(--text-4); }

.tb-btn { background: var(--white); border: 1.5px solid var(--border); color: var(--text-2); padding: .28rem .7rem; font-size: .68rem; font-weight: 700; letter-spacing: .06em; transition: border-color .15s, color .15s; white-space: nowrap; flex-shrink: 0; }
.tb-btn:hover { border-color: var(--blue); color: var(--blue); }
.tb-btn.danger:hover { border-color: var(--danger); color: var(--danger); }
.tb-btn.ghost { background: var(--off-white); }
.tb-clock { font-size: .68rem; font-weight: 700; color: var(--text-3); letter-spacing: .03em; white-space: nowrap; font-family: 'JetBrains Mono', monospace; flex-shrink: 0; }
.voice-select { background: var(--white); border: 1.5px solid var(--border); color: var(--text-2); padding: .3rem .6rem; font-size: .72rem; font-weight: 600; outline: none; cursor: pointer; }

/* WS down banner */
.ws-down-banner { display: flex; align-items: center; gap: .6rem; background: #FEF3C7; border-bottom: 2px solid #F59E0B; color: #92400E; padding: .5rem 1rem; font-size: .78rem; font-weight: 600; flex-shrink: 0; }
.ws-down-banner svg { flex-shrink: 0; stroke: #D97706; }
.ws-down-retry { margin-left: auto; background: #F59E0B; color: var(--white); border: none; padding: .3rem .85rem; font-size: .7rem; font-weight: 700; cursor: pointer; }

/* Body */
.body { display: grid; grid-template-columns: 260px 1fr 300px; flex: 1; overflow: hidden; }

/* Sidebar */
.sidebar { background: var(--white); border-right: 2px solid var(--text); display: flex; flex-direction: column; overflow-y: auto; }
.panel { border-bottom: 1.5px solid var(--border); }
.panel-head { font-size: .65rem; font-weight: 700; letter-spacing: .12em; color: var(--text-3); padding: .6rem 1rem; background: var(--off-white); border-bottom: 1.5px solid var(--border); }
.panel-body { padding: 1rem; }
.empty-note { font-size: .75rem; color: var(--text-4); font-style: italic; }

.terminal-row { display: flex; align-items: center; justify-content: space-between; padding: .4rem 0; border-bottom: 1px solid var(--off-white); gap: .5rem; }
.terminal-row.active { background: var(--blue-light); margin: 0 -.75rem; padding: .4rem .75rem; }
.term-name { font-size: .85rem; font-weight: 600; color: var(--text-2); flex: 1; display: flex; align-items: center; gap: .4rem; }
.term-you { background: var(--blue); color: var(--white); font-size: .55rem; font-weight: 700; padding: .1rem .35rem; letter-spacing: .05em; }
.term-edit-input { flex: 1; border: 1.5px solid var(--blue); padding: .25rem .5rem; font-size: .85rem; outline: none; font-family: inherit; }
.term-actions { display: flex; gap: 2px; }
.term-btn { background: none; border: 1.5px solid var(--border); color: var(--text-3); padding: .2rem .45rem; font-size: .72rem; cursor: pointer; }
.term-btn:hover { border-color: var(--blue); color: var(--blue); }
.term-btn.danger:hover { border-color: var(--danger); color: var(--danger); }
.add-terminal-row { display: flex; gap: 2px; margin-top: .5rem; }
.term-add-input { flex: 1; border: 1.5px solid var(--border); padding: .4rem .6rem; font-size: .82rem; outline: none; font-family: inherit; }
.term-add-input:focus { border-color: var(--blue); }
.term-add-btn { background: var(--blue); color: var(--white); border: none; padding: .4rem .75rem; font-size: .9rem; font-weight: 700; cursor: pointer; }

.connect-body { display: flex; flex-direction: column; gap: .75rem; }
.qr-wrap { position: relative; }
.qr-print-btn { position: absolute; top: .4rem; right: .4rem; background: var(--text); color: var(--white); border: none; padding: .25rem .55rem; font-size: .6rem; font-weight: 700; display: flex; align-items: center; gap: .3rem; cursor: pointer; opacity: .85; }
.qr-print-btn:hover { opacity: 1; }
.qr-img { width: 100%; border: 1.5px solid var(--border); display: block; }
.qr-placeholder { width: 100%; aspect-ratio: 1; border: 1.5px dashed var(--border); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: .5rem; background: var(--off-white); }
.qr-ph-icon { color: var(--border); }
.qr-ph-text { font-size: .72rem; color: var(--text-4); text-align: center; }
.url-row { display: flex; align-items: center; gap: .5rem; border: 1.5px solid var(--border); padding: .4rem .6rem; }
.url-val { font-size: .75rem; color: var(--blue); font-weight: 600; flex: 1; word-break: break-all; }
.copy-btn { background: var(--blue); color: var(--white); border: none; padding: .25rem .6rem; font-size: .65rem; font-weight: 700; }
.connect-note { font-size: .75rem; color: var(--text-3); line-height: 1.4; margin-top: .5rem; }

.service-row { display: flex; align-items: center; justify-content: space-between; padding: .5rem 0; border-bottom: 1px solid var(--border); font-size: .88rem; }
.svc-info { display: flex; flex-direction: column; gap: .1rem; }
.svc-terminals { font-size: .62rem; color: var(--text-4); font-weight: 600; }
.service-badge { background: var(--blue-light); color: var(--blue); font-size: .7rem; font-weight: 700; padding: .15rem .5rem; min-width: 24px; text-align: center; }

/* Main */
.main { display: flex; align-items: center; justify-content: center; padding: 2rem; background: var(--off-white); }
.serving-wrap { display: flex; flex-direction: column; align-items: center; gap: 1.25rem; width: 100%; max-width: 380px; }
.serving-label-row { display: flex; align-items: center; justify-content: space-between; width: 100%; }
.serving-label { font-size: .65rem; font-weight: 700; letter-spacing: .2em; color: var(--text-3); }
.last-called { font-size: .65rem; font-weight: 700; color: var(--text-4); }

.serving-number { font-family: 'JetBrains Mono', monospace; font-size: clamp(5rem, 18vw, 9rem); font-weight: 700; color: var(--blue-dark); line-height: 1; border: 3px solid var(--text); padding: 1rem 2.5rem; background: var(--white); width: 100%; text-align: center; cursor: pointer; }
.serving-number.flash { background: var(--blue); color: var(--white); border-color: var(--blue); }

.serving-detail { display: flex; flex-direction: column; gap: .5rem; width: 100%; cursor: pointer; }
.serving-main-info { display: flex; align-items: center; gap: .75rem; }
.service-tag { background: var(--blue-dark); color: var(--white); font-size: .7rem; font-weight: 700; padding: .3rem .75rem; }
.serving-person { font-size: 1.1rem; font-weight: 600; color: var(--text-2); flex: 1; }
.serving-phone { font-size: 0.9rem; color: var(--text-3); font-weight: 500; margin-left: 0.5rem; }
.serving-loc { font-size: .85rem; color: var(--text-3); border-left: 2px solid var(--blue); padding-left: .75rem; }
.details-link { background: none; border: none; color: var(--blue); font-size: .8rem; font-weight: 700; text-align: left; padding: 0; }
.serving-empty { font-size: .9rem; color: var(--text-4); }

.call-btn { background: var(--blue); color: var(--white); border: none; padding: 1.1rem; font-size: .9rem; font-weight: 700; letter-spacing: .12em; width: 100%; cursor: pointer; }
.call-btn:disabled { background: var(--border); color: var(--text-4); }
.call-error { background: #FEF2F2; border: 1.5px solid #FECACA; color: var(--danger); padding: .5rem .75rem; font-size: .8rem; font-weight: 600; width: 100%; text-align: center; cursor: pointer; }

/* Queue Panel */
.queue-panel { background: var(--white); border-left: 2px solid var(--text); display: flex; flex-direction: column; overflow: hidden; }
.queue-panel-head { display: flex; align-items: center; justify-content: space-between; padding: .5rem 1rem; background: var(--off-white); border-bottom: 1.5px solid var(--border); }
.tabs { display: flex; gap: 2px; }
.tab { background: none; border: 1.5px solid var(--border); color: var(--text-3); padding: .3rem .75rem; font-size: .65rem; font-weight: 700; display: flex; align-items: center; gap: .4rem; cursor: pointer; }
.tab.active { background: var(--blue); border-color: var(--blue); color: var(--white); }
.tab-n { background: rgba(0,0,0,.15); padding: 0 .35rem; font-size: .6rem; }
.clear-btn { background: none; border: 1.5px solid var(--border); color: var(--text-3); padding: .3rem .6rem; font-size: .65rem; font-weight: 700; cursor: pointer; }

.ticket-list { list-style: none; overflow-y: auto; flex: 1; padding: .5rem; display: flex; flex-direction: column; gap: 2px; }
.ticket-row { display: flex; align-items: center; gap: .6rem; padding: .6rem .75rem; border: 1.5px solid var(--border); background: var(--white); border-left: 3px solid var(--border); cursor: pointer; }
.ticket-row.waiting { border-left-color: var(--blue); }
.ticket-row.called { border-left-color: var(--success); background: #F0FDF4; }
.ticket-row.priority { border-left-color: #D97706; background: #FFFBEB; }
.t-vip { background: #D97706; color: #fff; font-size: .5rem; font-weight: 800; padding: .05rem .3rem; letter-spacing: .06em; vertical-align: middle; margin-left: .3rem; }

/* Context menu */
.ctx-backdrop { position: fixed; inset: 0; z-index: 199; }
.ctx-menu { position: fixed; z-index: 200; background: var(--white); border: 2px solid var(--text); min-width: 170px; box-shadow: 0 4px 16px rgba(0,0,0,.15); }
.ctx-head { font-size: .65rem; font-weight: 700; letter-spacing: .08em; color: var(--text-3); padding: .5rem .75rem; background: var(--off-white); border-bottom: 1.5px solid var(--border); }
.ctx-item { display: flex; align-items: center; gap: .5rem; width: 100%; background: none; border: none; padding: .6rem .75rem; font-size: .78rem; font-weight: 600; color: var(--text-2); cursor: pointer; text-align: left; }
.ctx-item:hover:not(:disabled) { background: var(--blue-light); color: var(--blue); }
.ctx-item:disabled { opacity: .35; cursor: not-allowed; }
.ctx-divider { height: 1px; background: var(--border); }
.ctx-cancel { color: var(--text-3); font-weight: 500; }
.t-num { font-family: 'JetBrains Mono', monospace; font-size: 1.1rem; font-weight: 700; color: var(--blue); min-width: 3rem; }
.t-info { display: flex; flex-direction: column; flex: 1; min-width: 0; }
.t-service { font-size: .72rem; color: var(--text-3); font-weight: 500; }
.t-name { font-size: .88rem; font-weight: 600; color: var(--text); }
.t-loc { font-size: .65rem; font-weight: 700; color: var(--success); }
.t-status { font-size: .6rem; font-weight: 700; padding: .2rem .45rem; }
.t-status.waiting { background: var(--blue-light); color: var(--blue); }
.t-status.called { background: #DCFCE7; color: var(--success); }
.t-rating { font-size: .65rem; color: #F59E0B; letter-spacing: -.05em; }

/* Rating analytics */
.an-rating-stars { display: flex; gap: 1px; flex: 1; }
.an-star { font-size: .75rem; color: var(--border); }
.an-star.filled { color: #F59E0B; }

/* Modals */
.overlay { position: fixed; inset: 0; background: rgba(15,23,42,.5); display: flex; align-items: center; justify-content: center; z-index: 100; padding: 1rem; }
.modal { background: var(--white); border: 2px solid var(--text); width: 100%; max-width: 440px; display: flex; flex-direction: column; }
.modal-head { display: flex; align-items: center; justify-content: space-between; padding: .75rem 1.25rem; background: var(--text); color: var(--white); font-size: .75rem; font-weight: 700; }
.modal-close { background: none; border: none; color: var(--white); font-size: 1rem; cursor: pointer; }
.modal-body { padding: 1.5rem 1.25rem; display: flex; flex-direction: column; gap: 1rem; overflow-y: auto; max-height: 70vh; }
.detail-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 1rem; }
.dg-item { display: flex; flex-direction: column; gap: .25rem; }
.dg-val { font-size: 1rem; font-weight: 700; }
.fields-section { display: flex; flex-direction: column; gap: .75rem; border-top: 1.5px solid var(--border); padding-top: 1.25rem; }
.field-item { display: flex; flex-direction: column; gap: .35rem; }
.field-key { font-size: .65rem; font-weight: 800; color: var(--text-3); }
.field-val { font-size: .95rem; font-weight: 500; background: var(--off-white); padding: .5rem .75rem; border-left: 3px solid var(--blue); }
.field-img { width: 100%; border: 1.5px solid var(--border); }

.field { display: flex; flex-direction: column; gap: .35rem; }
label { font-size: .65rem; font-weight: 700; color: var(--text-3); }
input { border: 1.5px solid var(--border); background: var(--white); padding: .65rem .85rem; font-size: .9rem; outline: none; width: 100%; }
input:focus { border-color: var(--blue); }
.modal-foot { display: flex; gap: 2px; padding: 0 1.25rem 1.25rem; justify-content: flex-end; }
.modal-btn { padding: .6rem 1.25rem; font-size: .75rem; font-weight: 700; border: none; cursor: pointer; }
.modal-btn.ghost { background: var(--off-white); border: 1.5px solid var(--border); }
.modal-btn.primary { background: var(--blue); color: var(--white); }
.modal-btn.danger { background: var(--danger); color: var(--white); }

/* Voice modal */
.modal-wide { max-width: 580px; }
.engine-row { display: flex; gap: 6px; }
.engine-btn { flex: 1; background: var(--white); border: 2px solid var(--border); padding: .65rem .75rem; cursor: pointer; text-align: left; display: flex; flex-direction: column; gap: .2rem; }
.engine-btn.active { border-color: var(--blue); background: var(--blue-light); }
.engine-name { font-size: .82rem; font-weight: 700; color: var(--text); }
.engine-desc { font-size: .7rem; color: var(--text-3); }
.lang-select { border: 1.5px solid var(--border); background: var(--white); padding: .6rem .75rem; font-size: .9rem; outline: none; width: 100%; font-family: inherit; }
.lang-select:focus { border-color: var(--blue); }
.voice-count { font-weight: 400; color: var(--text-4); text-transform: none; letter-spacing: 0; }
.voice-none { font-size: .85rem; color: var(--text-3); padding: .75rem; background: var(--off-white); border: 1.5px dashed var(--border); }
.install-link { color: var(--blue); font-weight: 600; display: block; margin-top: .35rem; }
.voice-list { display: flex; flex-direction: column; gap: 3px; max-height: 260px; overflow-y: auto; }
.voice-item { background: var(--white); border: 1.5px solid var(--border); padding: .55rem .75rem; cursor: pointer; text-align: left; display: flex; align-items: center; justify-content: space-between; gap: .75rem; }
.voice-item:hover { border-color: var(--blue); }
.voice-item.active { border-color: var(--blue); background: var(--blue-light); }
.vi-name { font-size: .88rem; font-weight: 600; color: var(--text); }
.vi-meta { display: flex; align-items: center; gap: .4rem; flex-shrink: 0; }
.vi-lang { font-size: .65rem; color: var(--text-3); background: var(--off-white); padding: .1rem .35rem; }
.vi-local { font-size: .6rem; font-weight: 700; color: var(--success); background: #DCFCE7; padding: .1rem .35rem; }
.vi-remote { font-size: .6rem; font-weight: 700; color: var(--blue); background: var(--blue-light); padding: .1rem .35rem; }
.info-box { background: var(--blue-light); border: 1.5px solid var(--blue); padding: .75rem 1rem; font-size: .85rem; color: var(--blue-dark); line-height: 1.6; }
.info-box code { background: rgba(0,0,0,.08); padding: .1rem .3rem; font-size: .8rem; }
.test-btn { background: var(--blue); color: var(--white); border: none; padding: .6rem 1.5rem; font-size: .82rem; font-weight: 700; cursor: pointer; }

/* Analytics */
.analytics-panel { overflow-y: auto; flex: 1; padding: .75rem; display: flex; flex-direction: column; gap: .5rem; }
.an-stat-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 4px; margin-bottom: .25rem; }
.an-stat { background: var(--off-white); border: 1.5px solid var(--border); padding: .6rem .75rem; display: flex; flex-direction: column; gap: .15rem; }
.an-num { font-family: 'JetBrains Mono', monospace; font-size: 1.4rem; font-weight: 700; color: var(--blue-dark); line-height: 1; }
.an-lbl { font-size: .55rem; font-weight: 700; letter-spacing: .1em; color: var(--text-3); }
.an-section-head { font-size: .6rem; font-weight: 700; letter-spacing: .12em; color: var(--text-3); padding: .5rem 0 .25rem; border-top: 1.5px solid var(--border); margin-top: .25rem; }
.an-svc-row { display: flex; align-items: center; gap: .5rem; padding: .3rem 0; }
.an-svc-name { font-size: .75rem; font-weight: 600; color: var(--text-2); min-width: 70px; max-width: 70px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.an-svc-bar-wrap { flex: 1; height: 6px; background: var(--border); }
.an-svc-bar { height: 100%; background: var(--blue); transition: width .4s; min-width: 2px; }
.an-bar-green { background: var(--success); }
.an-svc-count { font-size: .72rem; font-weight: 700; color: var(--text-3); min-width: 20px; text-align: right; }

/* Queue settings chips */
.chip-input-wrap { border: 1.5px solid var(--border); background: var(--white); padding: .4rem; min-height: 40px; }
.chip-input-wrap:focus-within { border-color: var(--blue); }
.chips { display: flex; flex-wrap: wrap; gap: 4px; align-items: center; }
.chip { display: flex; align-items: center; gap: .3rem; background: var(--blue-light); color: var(--blue-dark); font-size: .78rem; font-weight: 600; padding: .2rem .5rem; border: 1.5px solid var(--blue); }
.chip-green { background: #DCFCE7; color: #166534; border-color: #86EFAC; }
.chip-x { background: none; border: none; font-size: .65rem; cursor: pointer; opacity: .6; padding: 0; line-height: 1; color: inherit; }
.chip-x:hover { opacity: 1; }
.chip-input { border: none; outline: none; font-size: .82rem; padding: .2rem .35rem; min-width: 120px; flex: 1; font-family: inherit; color: var(--text); background: transparent; }
.svc-term-grid { display: flex; flex-direction: column; gap: 2px; }
.svc-term-row { display: flex; align-items: center; gap: .75rem; padding: .5rem .75rem; background: var(--off-white); border: 1.5px solid var(--border); }
.svc-term-name { font-size: .78rem; font-weight: 700; color: var(--text-2); min-width: 90px; }
.svc-term-chips { display: flex; flex-wrap: wrap; gap: 4px; flex: 1; }
.svc-term-chip { background: var(--white); border: 1.5px solid var(--border); color: var(--text-3); padding: .2rem .6rem; font-size: .72rem; font-weight: 600; cursor: pointer; }
.svc-term-chip.active { background: var(--blue); border-color: var(--blue); color: var(--white); }
.toggle-row { display: flex; flex-direction: column; gap: .4rem; }
.toggle-label { display: flex; align-items: center; gap: .5rem; font-size: .82rem; font-weight: 500; color: var(--text-2); cursor: pointer; letter-spacing: 0; text-transform: none; }
.toggle-label input[type=checkbox] { width: auto; padding: 0; border: none; accent-color: var(--blue); }
.modal-note { font-size: .88rem; color: var(--text-2); line-height: 1.5; }

/* Mobile nav */
.mobile-nav { display: none; }

/* ── Tablet: 600–1023px ── */
@media (max-width: 1023px) {
  .body { grid-template-columns: 1fr 280px; }
  .sidebar { display: none; }
  .queue-panel { border-left: 2px solid var(--text); }
  /* Topbar wraps: left row = logo+queue+terminal, right row = stats+actions */
  .topbar { padding: .4rem .75rem; gap: .5rem; }
  .tb-left { flex-basis: 100%; order: 1; border-bottom: 1px solid var(--border); padding-bottom: .4rem; }
  .tb-stats { order: 2; }
  .tb-right { order: 3; margin-left: auto; }
  .queue-name { max-width: 220px; }
}

/* ── Narrow tablet: 768–899px ── */
@media (max-width: 899px) {
  .queue-name { max-width: 140px; }
  .tb-stats .stat-block { padding: 0 .55rem; }
  .stat-num { font-size: .95rem; }
}

/* ── Mobile: <600px ── */
@media (max-width: 599px) {
  /* Topbar: 3-row stack on mobile */
  .topbar { padding: .35rem .75rem; gap: .35rem; }
  .tb-left { flex-basis: 100%; order: 1; border-bottom: 1px solid var(--border); padding-bottom: .35rem; gap: .4rem; }
  .tb-stats { order: 2; flex: 1; justify-content: space-around; }
  .tb-stats .stat-block { border-left: none; padding: 0 .4rem; }
  .tb-right { order: 3; gap: .3rem; }
  .tb-clock { font-size: .6rem; }
  .server-status { padding: .2rem .45rem; font-size: .58rem; }
  .tb-btn { padding: .22rem .5rem; font-size: .62rem; }
  .queue-name { max-width: 120px; }
  .tt-val { font-size: .75rem; }

  /* Body: single column, sections shown/hidden by mobileTab class */
  .body { grid-template-columns: 1fr; grid-template-rows: 1fr; overflow: hidden; }

  .sidebar, .main, .queue-panel { display: none; }
  .sidebar.mobile-visible, .main.mobile-visible, .queue-panel.mobile-visible { display: flex; }

  .sidebar { flex-direction: column; border: none; overflow-y: auto; }
  .main { border: none; padding: 1rem; overflow-y: auto; align-items: flex-start; }
  .queue-panel { border: none; flex-direction: column; overflow: hidden; }

  /* Serving number smaller on mobile */
  .serving-number { font-size: clamp(4rem, 22vw, 6rem); padding: .75rem 1.5rem; }
  .serving-wrap { gap: 1rem; }
  .call-btn { padding: 1.1rem; font-size: 1rem; min-height: 56px; }

  /* Bottom nav visible */
  .mobile-nav { display: flex; flex-shrink: 0; background: var(--white); border-top: 2px solid var(--text); }
  .mnav-btn { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: .2rem; padding: .6rem .25rem; background: none; border: none; color: var(--text-3); font-size: .55rem; font-weight: 700; letter-spacing: .08em; cursor: pointer; position: relative; touch-action: manipulation; }
  .mnav-btn.active { color: var(--blue); }
  .mnav-btn.active svg { stroke: var(--blue); }
  .mnav-badge { background: var(--danger); color: var(--white); font-size: .5rem; font-weight: 700; padding: .05rem .3rem; margin-left: .2rem; vertical-align: middle; }

  /* Modal full-screen on mobile */
  .overlay { padding: 0; align-items: flex-end; }
  .modal { max-width: 100%; border-bottom: none; border-left: none; border-right: none; }
  .modal-body { max-height: 75dvh; }

  /* Dashboard height accounts for bottom nav — topbar is auto height */
  .dashboard { height: 100dvh; }
  .body { height: calc(100dvh - 56px - env(safe-area-inset-top) - 56px - env(safe-area-inset-bottom)); min-height: 0; }
  /* Bottom nav also needs safe area padding */
  .mobile-nav { padding-bottom: env(safe-area-inset-bottom); }
}
</style>



