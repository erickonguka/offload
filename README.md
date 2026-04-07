# Offload — Offline Queue System

100% local on any WiFi. Host runs the server, users join via browser.

## Features
- **Remote Admin** — Manage the queue from any device on the same network (e.g. tablet, phone).
- **Admin Password** — Protect remote management with a simple PIN.
- **Join via QR** — Users scan the QR to get a ticket instantly.
- **Custom Fields** — Collect notes, images, or links from users.
- **Live Updates** — Real-time queue status via WebSockets.
- **TTS Announcements** — Automatic ticket calling voice.
- **Cloud Sync** — Push data to Laravel when internet is available.

## Stack
- **Rust + Axum** — embedded local HTTP/WebSocket server
- **SQLite** — local queue storage (bundled, zero install)
- **Vue 3** — host dashboard (Tauri) + user PWA (served by Axum)
- **Tauri v2** — native desktop + Android APK from one codebase
- **mDNS** — `queue.local` discovery on local network
- **Laravel API** — cloud sync when internet returns

## Prerequisites
- Rust (installed via rustup) ✅
- Node.js + npm ✅
- For Android: `npm run tauri android init` (requires Android SDK + NDK)
- For iOS: macOS only, `npm run tauri ios init`

## Development

```bash
# Host dashboard (Tauri desktop)
npm run tauri dev

# Full local stack (Vite + Rust server)
npm run dev:full
```

## Build & Export

| Target | Command | Notes |
|---|---|---|
| Windows `.msi` / `.exe` | `npm run build:windows` | Run on Windows |
| Windows signed APK | `npm run build:windows:signed` | Requires keystore |
| Android `.apk` (signed) | `npm run build:android` | Requires Android SDK + NDK + keystore |
| macOS `.dmg` | `npm run build:macos` | Must run on macOS |
| Linux `.AppImage` | `npm run build:linux` | Must run on Linux |
| iOS `.ipa` | `npm run build:ios` | Must run on macOS, init first with `npm run build:ios:init` |
| User PWA (any browser) | `npm run pwa:build` → serve `pwa/dist/` | Works on any device via browser |

## How It Works

1. **Setup**: Host opens Offload app → enters Queue Name → defines Services & Fields → sets Optional Admin PIN.
2. **Start**: Clicks **Start Queue**. Rust starts Axum server on port 3030.
3. **Connect**: mDNS broadcasts `queue.local`. Screen shows **Join Link** (for users) and **Admin Link** (for staff).
4. **Join**: Users on same WiFi → browser → scan QR → select service → get ticket.
5. **Manage**: Staff on other devices → go to `http://{ip}:3030/admin` → Login with PIN → Call Next / View Details.
6. **Sync**: When internet returns → click **Sync to Cloud** → pushes to Laravel API.

## Laravel Sync Endpoint

Your Laravel API should accept:

```
POST /api/offload/sync
Authorization: Bearer <token>
Content-Type: application/json

[{ "id", "number", "service", "name", "status", "fields", "created_at" }, ...]
```

## Project Structure

```
offload/
├── src/                  # Vue 3 host dashboard (served at /admin)
│   ├── views/
│   │   ├── LoginView.vue
│   │   └── DashboardView.vue
│   └── stores/queue.js
├── pwa/                  # Vue 3 user PWA (served at /)
│   └── src/App.vue
└── src-tauri/            # Rust: Axum + SQLite + mDNS + WebSockets
    └── src/server.rs
```
