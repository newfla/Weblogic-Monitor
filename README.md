# WebLogic JMS Monitor

A cross-platform desktop application for monitoring Oracle WebLogic Server JMS resources (queues, bridges, messages) built with **Tauri 2**, **Rust**, and **React**.

**Current version: 0.1.1** (v9)

## Features

### Server Management
- **Multi-server support**: Add, edit, and remove WebLogic server connections
- **Secure authentication**: Username/password stored per server (Base64 encoded)
- **Connection testing**: Verify server reachability before saving
- **Server Lifecycle Management (v9)**: Start, Shutdown, and Force Shutdown servers
- **Bulk operations (v9)**: Select multiple servers via checkboxes, execute actions in parallel
- **Confirmation dialogs (v9)**: Safety prompts for destructive actions (shutdown/force shutdown)
- **Toast notifications (v9)**: Success/warning toasts with per-server results
- **Auto-refresh (v9)**: Server list updates automatically after operations

### JMS Queue Monitoring
- **Real-time queue listing**: Fetch all JMS queues from configured servers
- **Message inspection**: View message count, state, and detailed message properties
- **Message search**: Filter queues by name/JNDI
- **Message move**: Select and move messages between queues (with destination picker)

### Bridge Status Dashboard
- **Bridge overview**: List all messaging bridges with status (ACTIVE/INACTIVE/DEGRADED)
- **Visual indicators**: Color-coded status badges and sortable columns
- **PieChart visualization**: Donut chart showing bridge state distribution
- **Per-server aggregation**: Combined view across all configured servers

### Internationalization (i18n)
- **English & Italian** translations built-in
- **Language selector** in sidebar and login screen
- **Persistent preference** stored in localStorage

### Cross-Platform
- Native binaries for **Linux (x64)**, **Windows (x64)**, **macOS (x64 + ARM64)**
- Single executable (no JVM/JRE required)
- System tray support via Tauri

---

## Tech Stack

| Layer | Technology | Version |
|-------|------------|---------|
| **Frontend** | React | 18.3 |
| | Vite | 5.4 |
| | TypeScript | — (JSX) |
| | i18next + react-i18next | 27 / 18 |
| **Backend** | Rust | 2021 edition |
| | Tauri | 2.x |
| | reqwest (HTTP client) | 0.11 |
| | serde / serde_json | 1.x |
| | tracing / tracing-subscriber | 0.1 / 0.3 |
| **Build** | cargo | stable |
| | npm | 9+ / Node 20+ |

### Architecture

```
┌─────────────────────────────────────┐
│            Tauri 2 App              │
├──────────────────┬──────────────────┤
│  Frontend (Web)  │  Backend (Rust)  │
│  React + Vite    │  Tauri Commands  │
│  Port 1420 (dev) │  Native Rust     │
└────────┬─────────┴────────┬─────────┘
         │                 │
         ▼                 ▼
   ┌─────────────┐   ┌──────────────┐
   │ WebLogic    │   │ File System  │
   │ REST API    │   │ (config)     │
   └─────────────┘   └──────────────┘
```

- **IPC**: Tauri `invoke()` commands (async Rust → frontend)
- **Config**: JSON file in OS config dir (`~/.config/weblogic-monitor/servers.json`)
- **Logging**: `tracing` with `RUST_LOG` env var (debug in dev, info in release)

---

## Prerequisites

- **Rust** (stable): `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- **Node.js** 20+: `nvm install 20` or download from nodejs.org
- **System dependencies** (Linux):
  ```bash
  # Ubuntu/Debian
  sudo apt update && sudo apt install -y libwebkit2gtk-4.1-dev \
    libayatana-appindicator3-dev librsvg2-dev patchelf
  # Fedora
  sudo dnf install webkit2gtk4.1-devel libayatana-appindicator-gtk3-devel \
    librsvg2-devel patchelf
  ```
- **Windows**: Visual Studio Build Tools + WebView2 (installed by Tauri)
- **macOS**: Xcode Command Line Tools (`xcode-select --install`)

---

## Quick Start (Development)

```bash
# Clone
git clone <repository-url>
cd weblogic-monitor

# Install frontend deps
cd web && npm install && cd ..

# Run in dev mode (hot reload)
./dev.sh
```

The `dev.sh` script starts:
1. Vite dev server on `http://localhost:1420`
2. Tauri app with Rust backend (auto-rebuild on changes)

### Manual Dev Commands

```bash
# Frontend only
cd web && npm run dev

# Backend only (requires frontend built)
cd src-tauri && cargo tauri dev

# Full build (production)
cd web && npm run build && cd ../src-tauri && cargo tauri build
```

---

## Build for Release

### Local Build (Current Platform)

```bash
# Build frontend
cd web && npm run build

# Build Tauri app (optimized)
cd ../src-tauri && cargo tauri build --release
```

Output: `src-tauri/target/release/weblogic-monitor` (or `.exe` / `.app`)

### Multi-Platform (GitHub Actions)

The repository includes CI/CD workflows for automated releases:

| Workflow | Trigger | Outputs |
|----------|---------|---------|
| **CI** | PR / push to main | Rust tests, clippy, fmt, frontend build |
| **Release** | Tag `v*` / manual | 4 artifacts: Linux x64, Windows x64, macOS x64, macOS ARM64 |
| **PR Preview** | Pull request | Linux binary for testing |

To create a release:
```bash
git tag v0.1.1 && git push origin v0.1.1
```

Artifacts are uploaded as GitHub Release assets (retention: 90 days).

---

## Configuration

### Server Configuration File

Location: `~/.config/weblogic-monitor/servers.json` (Linux/macOS)  
`%APPDATA%\weblogic-monitor\servers.json` (Windows)

```json
[
  {
    "name": "Production",
    "host": "https://weblogic.example.com:7002",
    "username": "weblogic",
    "password": "base64_encoded_password"
  }
]
```

- Passwords are **Base64 encoded** (not encrypted — avoid storing sensitive prod creds)
- Host must include protocol (`http://` or `https://`) and port

### Environment Variables

| Variable | Purpose | Default |
|----------|---------|---------|
| `RUST_LOG` | Backend log level | `info` (release), `debug` (dev) |
| `TAURI_DEBUG` | Enable Tauri devtools | `1` in dev |

---

## Project Structure

```
weblogic-monitor/
├── Cargo.toml                 # Workspace root
├── README.md                  # This file
├── dev.sh                     # Dev helper script
├── .gitignore
├── src-tauri/                 # Rust backend
│   ├── Cargo.toml
│   ├── tauri.conf.json        # Tauri config (app metadata, icons, permissions)
│   ├── build.rs               # Build script (version embedding)
│   ├── src/
│   │   ├── main.rs            # Entry point, Tauri setup
│   │   ├── lib.rs             # Module declarations
│   │   └── commands.rs        # Tauri commands (login, queues, bridges, move, server lifecycle)
│   └── tests/
│       └── commands_test.rs   # 21 integration tests
├── web/                       # React frontend
│   ├── package.json
│   ├── vite.config.js
│   ├── index.html
│   └── src/
│       ├── main.jsx           # App bootstrap + i18n init
│       ├── App.jsx            # Root component, routing
│       ├── components/
│       │   ├── Login.jsx
│       │   ├── Sidebar.jsx
│       │   ├── ServerList.jsx
│       │   ├── BridgeList.jsx
│       │   ├── JmsQueuesView.jsx
│       │   ├── PieChart.jsx
│       │   └── LanguageSelector.jsx
│       └── i18n/
│           ├── index.js       # i18n configuration
│           └── locales/
│               ├── en.json    # English translations (100+ keys)
│               └── it.json    # Italian translations (100+ keys)
└── docs/
    └── superpowers/           # Internal planning docs
```

---

## Testing

```bash
# Run all Rust tests (21 integration tests)
cd src-tauri && cargo test

# Lint
cargo clippy -- -D warnings

# Format check
cargo fmt --check

# Frontend build verification
cd ../web && npm run build
```

All checks must pass before merging to `main`.

---

## Adding Translations

1. Add keys to `web/src/i18n/locales/en.json`
2. Add corresponding translations to `web/src/i18n/locales/it.json`
3. Use `t('key')` in components (via `useTranslation` hook)

---

## v9 Changelog (0.1.1)

### Added
- **Server Lifecycle Management**: Start, Shutdown, Force Shutdown via WebLogic REST API
- **Bulk server operations**: Checkbox selection (select-all + individual), parallel execution
- **Confirmation modals**: Safety prompts with force shutdown warning
- **Toast notifications**: Success/warning toasts with per-server results
- **Auto-refresh**: Server list updates after lifecycle operations
- **New server states**: FORCE_SHUTTING_DOWN, FAILED_NOT_RESTARTABLE, SHUTTING_DOWN, INACTIVE
- **Updated visuals**: PieChart colors and badges for all new states
- **Bridge ACTIVE badge**: Green badge (same as RUNNING)

### Changed
- **Modal overlay**: Fixed to cover full viewport (`position: fixed`)
- **i18n interpolation**: Fixed placeholder syntax (`{{count}}`)
- **shutdown/forceShutdown API**: Added `Prefer: respond-async` header + body params
- **Version bump**: 0.1.0 → 0.1.1

### Testing
- 9 new integration tests for lifecycle commands (21 total)

---

## License

MIT License — see `LICENSE` file (if present) or add one.

---

## Acknowledgements

- [Tauri](https://tauri.app/) — Native desktop framework
- [React](https://react.dev/) — UI library
- [i18next](https://www.i18next.com/) — Internationalization
- [WebLogic REST API](https://docs.oracle.com/en/middleware/standalone/websockets/12.2.1.4/develop-restful-management-services.html) — Monitoring endpoints