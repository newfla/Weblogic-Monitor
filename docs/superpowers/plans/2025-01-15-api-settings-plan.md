# API Settings Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add 5 configurable API parameters to Settings screen organized in 3 sections (Messages, Server Shutdown, General Timeouts) with tooltips showing description + default value.

**Architecture:** Extend existing `AppSettings` struct and two-file persistence (`settings_defaults.json` + `settings_user.json`). Settings UI adds 3 collapsible sections with labeled inputs and hover tooltips.

**Tech Stack:** Tauri v2, React, i18next, existing settings infrastructure

**Spec:** `docs/superpowers/specs/2025-01-15-api-settings-design.md`

## Global Constraints

- Same two-file design: `settings_defaults.json` (app-managed) + `settings_user.json` (user overrides)
- Tooltips: description + "Default: X"
- No range validation
- HTTP timeout changes require app restart (documented in tooltip)
- All 5 fields in same `AppSettings` struct

## Review Focus

1. **Defaults file updated**: `ensure_defaults_exists` creates all 5 new fields
2. **Persistence**: User changes saved to `settings_user.json`, loaded on login
3. **UI organization**: 3 sections, collapsible, tooltips with description+default
4. **Rust integration**: Commands use new settings values (not hardcoded)
5. **Translations**: EN/IT for all new labels and descriptions

---

### Task 1: Rust AppSettings + Defaults + Commands

**Files:**
- Modify: `src-tauri/src/commands.rs`

**Interfaces:**
- Produces: Updated `AppSettings` struct with 5 new fields
- `ensure_defaults_exists` creates all fields in defaults file

- [ ] **Step 1.1: Update `AppSettings` struct**

```rust
pub struct AppSettings {
    pub language: String,
    // Messages
    pub messages_max_count: u32,
    pub messages_move_timeout_sec: u32,
    // Server Shutdown
    pub shutdown_timeout_sec: u32,
    // General Timeouts
    pub http_get_timeout_sec: u32,
    pub http_post_timeout_sec: u32,
}
```

- [ ] **Step 1.2: Update `ensure_defaults_exists`**

Create defaults with all 7 fields (language + 5 new + any future):
```json
{
  "language": "en",
  "messages_max_count": 10000,
  "messages_move_timeout_sec": 30,
  "shutdown_timeout_sec": 30,
  "http_get_timeout_sec": 10,
  "http_post_timeout_sec": 15
}
```

- [ ] **Step 1.3: Verify `get_settings_user` fallback**

Return all defaults if user file missing.

- [ ] **Step 1.4: Build and verify**

Run: `cd src-tauri && cargo build`

---

### Task 2: Translation Keys

**Files:**
- Modify: `web/src/i18n/locales/en.json`
- Modify: `web/src/i18n/locales/it.json`

- [ ] **Step 2.1: Add English keys under `settings`**

```json
"sections": {
  "messages": "Messages",
  "serverShutdown": "Server Shutdown",
  "generalTimeouts": "General Timeouts"
},
"messagesMaxCount": "Max Messages per Fetch",
"messagesMaxCountDesc": "Max messages returned by getJMSMessages.",
"messagesMoveTimeout": "Move Messages Timeout (sec)",
"messagesMoveTimeoutDesc": "Timeout for moveMessages operation.",
"shutdownTimeout": "Graceful Shutdown Timeout (sec)",
"shutdownTimeoutDesc": "Seconds to wait for graceful shutdown.",
"httpGetTimeout": "HTTP GET Timeout (sec)",
"httpGetTimeoutDesc": "Timeout for GET requests (login, lists, etc).",
"httpPostTimeout": "HTTP POST Timeout (sec)",
"httpPostTimeoutDesc": "Timeout for POST requests (operations, move, etc)."
```

- [ ] **Step 2.2: Add Italian keys**

```json
"sections": {
  "messages": "Messaggi",
  "serverShutdown": "Spegnimento Server",
  "generalTimeouts": "Timeout Generali"
},
"messagesMaxCount": "Max Messaggi per Recupero",
"messagesMaxCountDesc": "Massimo messaggi restituiti da getJMSMessages.",
"messagesMoveTimeout": "Timeout Spostamento Messaggi (sec)",
"messagesMoveTimeoutDesc": "Timeout per operazione moveMessages.",
"shutdownTimeout": "Timeout Spegnimento Graceful (sec)",
"shutdownTimeoutDesc": "Secondi di attesa per spegnimento graceful.",
"httpGetTimeout": "Timeout HTTP GET (sec)",
"httpGetTimeoutDesc": "Timeout per richieste GET (login, liste, ecc).",
"httpPostTimeout": "Timeout HTTP POST (sec)",
"httpPostTimeoutDesc": "Timeout per richieste POST (operazioni, spostamento, ecc)."
```

---

### Task 3: Settings UI Component

**Files:**
- Modify: `web/src/components/Settings.jsx`
- Modify: `web/src/App.css` (add section/collapsible/tooltip styles)

**Interfaces:**
- Consumes: `useTranslation`, `invoke`, new settings fields
- Produces: 3 collapsible sections with inputs + tooltips

- [ ] **Step 3.1: Add section state**

```jsx
const [expandedSections, setExpandedSections] = useState({
  messages: true,
  serverShutdown: true,
  generalTimeouts: true,
});
```

- [ ] **Step 3.2: Render 3 sections**

Each section:
- Header with title + chevron toggle + tooltip icon (ⓘ)
- Collapsible content with labeled number inputs
- Tooltip on label shows description + default

- [ ] **Step 3.3: Input handlers**

On change: `invoke('save_settings_user', { settings: {...allFields} })`

- [ ] **Step 3.4: Load current settings**

On mount: `invoke('get_settings_user')` to populate form

- [ ] **Step 3.5: Styles**

Add to App.css:
- `.settings-section-card` (card container)
- `.settings-section-header` (title + chevron + tooltip)
- `.settings-field` (label + input + tooltip)
- `.tooltip-icon` / `.tooltip-content` (hover tooltip)
- `.collapsible-content` (slide animation)

---

### Task 4: Rust Integration - Use Settings in Commands

**Files:**
- Modify: `src-tauri/src/commands.rs`

**Interfaces:**
- Consumes: New `AppSettings` fields
- Produces: Commands use dynamic values instead of hardcoded

- [ ] **Step 4.1: Add helper to load settings in commands**

```rust
async fn load_settings(app: &tauri::AppHandle) -> CommandResult<AppSettings> {
    get_settings_user(app.clone()).await
}
```

- [ ] **Step 4.2: Update `weblogic_get` timeout**

Use `settings.http_get_timeout_sec` instead of 10

- [ ] **Step 4.3: Update `weblogic_post` timeout**

Use `settings.http_post_timeout_sec` instead of 15

- [ ] **Step 4.4: Update `shutdown_server` timeout**

Use `settings.shutdown_timeout_sec` instead of 30

- [ ] **Step 4.5: Update `get_jms_messages` max**

Use `settings.messages_max_count` instead of 10000

- [ ] **Step 4.6: Update `move_jms_messages` timeout**

Use `settings.messages_move_timeout_sec` instead of 30 (convert to ms)

- [ ] **Step 4.7: Build and verify**

Run: `cd src-tauri && cargo build`

---

### Task 5: Frontend Integration - Load Settings on Login

**Files:**
- Modify: `web/src/App.jsx`

**Interfaces:**
- On login: load settings and populate Settings component

- [ ] **Step 5.1: Settings component accepts initial values**

Props: `initialSettings` or load internally via `useEffect`

- [ ] **Step 5.2: App.jsx loads settings after login**

After successful login: `invoke('get_settings_user')` → pass to Settings

---

### Task 6: End-to-End Verification

**Files:** None (manual test)

- [ ] **Step 6.1: Build all**

`cd web && npm run build && cd ../src-tauri && cargo build`

- [ ] **Step 6.2: Test Settings UI**

Open Settings → verify 3 sections, inputs show current values, tooltips work

- [ ] **Step 6.3: Test persistence**

Change values → close/reopen app → values persist

- [ ] **Step 6.4: Test reset**

Click Reset → all values return to defaults

- [ ] **Step 6.5: Test Rust integration**

Verify commands use new timeout values (check logs)

- [ ] **Step 6.6: Test translations**

Switch language → all labels/descriptions translate

---

## Execution Notes

Tasks 1-2 independent (Rust vs translations). Tasks 3-4 depend on 1-2. Task 5 depends on 3. Task 6 final verification.

Recommended: Native execution (tight coupling through shared interfaces).