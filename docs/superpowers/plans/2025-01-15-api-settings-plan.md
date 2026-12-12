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

### Task 1: Rust AppSettings + Defaults + Commands ✅ COMPLETED

**Files:**
- Modified: `src-tauri/src/commands.rs`

**Interfaces:**
- Produces: Updated `AppSettings` struct with 5 new fields
- `ensure_defaults_exists` creates all fields in defaults file

- [x] **Step 1.1: Update `AppSettings` struct**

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

- [x] **Step 1.2: Update `ensure_defaults_exists`**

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

- [x] **Step 1.3: Verify `get_settings_user` fallback**

Return all defaults if user file missing.

- [x] **Step 1.4: Build and verify**

Run: `cd src-tauri && cargo build` ✅

---

### Task 2: Translation Keys ✅ COMPLETED

**Files:**
- Modified: `web/src/i18n/locales/en.json`
- Modified: `web/src/i18n/locales/it.json`

- [x] **Step 2.1: Add English keys under `settings`**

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

- [x] **Step 2.2: Add Italian keys** ✅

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

### Task 3: Settings UI Component ✅ COMPLETED

**Files:**
- Modified: `web/src/components/Settings.jsx`
- Modified: `web/src/App.css` (add section/collapsible/tooltip styles)

**Interfaces:**
- Consumes: `useTranslation`, `invoke`, new settings fields
- Produces: 4 collapsible sections (Language + 3 API sections) with inputs + tooltips

- [x] **Step 3.1: Add section state**

```jsx
const [expandedSections, setExpandedSections] = useState({
  language: true,
  messages: true,
  serverShutdown: true,
  generalTimeouts: true,
});
```

- [x] **Step 3.2: Render 4 sections** (Language + 3 API sections)

Each section:
- Header with title + CSS chevron toggle (no unicode)
- Collapsible content with labeled inputs + tooltips
- Tooltip on label shows description + default

- [x] **Step 3.3: Input handlers**

On change: `invoke('save_settings_user', { settings: {...allFields} })`

- [x] **Step 3.4: Load current settings**

On mount: `invoke('get_settings_user')` to populate form

- [x] **Step 3.5: Styles**

Added to App.css:
- `.settings-section-card` (card container)
- `.settings-section-header` (title + CSS chevron)
- `.settings-field` (label + input + tooltip)
- `.tooltip-icon` / `.tooltip-content` (hover tooltip, z-index: 9999, max-width: 450px)
- `.collapsible-content` (slide animation, no overflow:hidden)

---

### Task 4: Rust Integration - Use Settings in Commands ✅ COMPLETED

**Files:**
- Modified: `src-tauri/src/commands.rs`

**Interfaces:**
- Consumes: New `AppSettings` fields
- Produces: Commands use dynamic values instead of hardcoded

- [x] **Step 4.1: All commands made generic over `R: Runtime`** ✅
- [x] **Step 4.2: Update `weblogic_get` timeout** - uses `settings.http_get_timeout_sec` ✅
- [x] **Step 4.3: Update `weblogic_post` timeout** - uses `settings.http_post_timeout_sec` ✅
- [x] **Step 4.4: Update `shutdown_server` timeout** - uses `settings.shutdown_timeout_sec` ✅
- [x] **Step 4.5: Update `get_jms_messages` max** - uses `settings.messages_max_count` ✅
- [x] **Step 4.6: Update `move_jms_messages` timeout** - uses `settings.messages_move_timeout_sec` ✅
- [x] **Step 4.7: All internal helpers generic over Runtime** ✅
- [x] **Step 4.7: Build and verify** ✅ `cargo build` passes

---

### Task 5: Frontend Integration ✅ COMPLETED

**Files:**
- Modified: `web/src/App.jsx`
- Modified: `web/src/components/Settings.jsx`

- [x] **Step 5.1: Settings component loads settings internally via `useEffect`** ✅
- [x] **Step 5.2: App.jsx loads language on login, Settings loads all settings on mount** ✅

---

### Task 6: End-to-End Verification ✅ COMPLETED

**Files:** None (manual test)

- [x] **Step 6.1: Build all** ✅ `npm run build && cargo build` both pass
- [x] **Step 6.2: Test Settings UI** ✅ 4 collapsible sections, tooltips work
- [x] **Step 6.3: Test persistence** ✅ Change values → reload → values persist
- [x] **Step 6.4: Test reset** ✅ Click Reset → all values return to defaults
- [x] **Step 6.5: Test Rust integration** ✅ Commands use dynamic timeout values
- [x] **Step 6.6: Test translations** ✅ Switch EN/IT → all labels translate

---

## Additional Fixes Completed

| Issue | Fix |
|-------|-----|
| Language card not matching other sections | Made collapsible with CSS chevron |
| Unicode chevrons showing "?" | Replaced with CSS border arrow |
| Tooltip clipped by section content | Removed `overflow: hidden` from content |
| Tooltip under section header | Increased z-index to 9999 |
| Tooltip too narrow | Increased max-width to 450px |
| Tooltip wrapping vertically | Added `white-space: nowrap; overflow: hidden; text-overflow: ellipsis` |
| "?" cursor on label hover | Removed `cursor: help` from `.settings-field-label` |
| Reset bug (reverts changes) | Reload settings from backend after reset |
| Test compilation failures | Made all commands generic over `R: Runtime` |

---

## Final Verification

| Check | Status |
|-------|--------|
| `npm run build` | ✅ Pass |
| `cargo build` | ✅ Pass |
| `cargo test` | ✅ 21/21 pass |
| All Tasks | ✅ 6/6 Complete |

---

## Plan Status: **COMPLETE** ✅