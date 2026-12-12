# Settings Screen Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a Settings screen accessible via sidebar footer icon with language dropdown and reset-to-default, backed by two JSON files in `appLocalDataDir` (defaults + user overrides).

**Architecture:** Tauri v2 Rust commands handle file I/O in `appLocalDataDir`. React frontend adds Settings view, sidebar footer icon, and integrates with existing i18n system. Two-file design: `settings_defaults.json` (app-managed) and `settings_user.json` (user overrides). Reset = delete user file.

**Tech Stack:** Tauri v2, React, i18next, TypeScript (Rust side), plain JS (frontend)

**Spec:** `docs/superpowers/specs/2025-01-15-settings-screen-design.md`

## Global Constraints

- Tauri v2 `tauri::path::BaseDirectory::AppLocalData` for file paths
- Default language: `"en"`
- Supported languages: `"en"`, `"it"`
- Settings files: JSON, human-readable
- i18n persistence via localStorage remains unchanged (language change triggers i18n.changeLanguage)
- No new dependencies

## Review Focus

1. **First run / missing files:** App creates defaults file on first launch; user file created on first save
2. **Language change persistence:** Changing language in Settings updates i18n + user file + localStorage (via i18n)
3. **Reset behavior:** Reset deletes user file, reapplies defaults, updates i18n
4. **Collapsed sidebar:** Settings icon visible and functional in both collapsed/expanded states
5. **Removed language button:** Old sidebar footer language toggle fully removed, no dead code

---

### Task 1: Rust Settings Commands

**Files:**
- Modify: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/main.rs`

**Interfaces:**
- Produces: Four Tauri commands:
  - `get_settings_defaults() -> CommandResult<AppSettings>`
  - `get_settings_user() -> CommandResult<AppSettings>`
  - `save_settings_user(settings: AppSettings) -> CommandResult<()>`
  - `reset_settings_user() -> CommandResult<()>`
- `AppSettings` struct: `{ language: String }`

- [ ] **Step 1.1: Add `AppSettings` struct and `settings_path` helper in `commands.rs`**

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub language: String,
}

fn settings_dir(app: &tauri::AppHandle) -> CommandResult<std::path::PathBuf> {
    app.path().app_local_data_dir().map_err(|e| e.to_string())
}

fn defaults_path(app: &tauri::AppHandle) -> CommandResult<std::path::PathBuf> {
    settings_dir(app).map(|p| p.join("settings_defaults.json"))
}

fn user_path(app: &tauri::AppHandle) -> CommandResult<std::path::PathBuf> {
    settings_dir(app).map(|p| p.join("settings_user.json"))
}
```

- [ ] **Step 1.2: Implement `ensure_defaults_exists(app)` helper**

Creates `settings_defaults.json` with `{"language": "en"}` if missing.

- [ ] **Step 1.3: Implement `get_settings_defaults` command**

Reads and returns defaults file. Calls `ensure_defaults_exists` first.

- [ ] **Step 1.4: Implement `get_settings_user` command**

Reads user file. Returns `AppSettings { language: "en" }` if file missing (falls back to default).

- [ ] **Step 1.5: Implement `save_settings_user` command**

Writes `AppSettings` to user file (creates parent dir if needed).

- [ ] **Step 1.6: Implement `reset_settings_user` command**

Deletes user file if exists. Returns `Ok(())`.

- [ ] **Step 1.7: Register commands in `main.rs`**

Add all four to `tauri::generate_handler![]`.

- [ ] **Step 1.8: Build and verify**

Run: `cd src-tauri && cargo build`
Expected: Compiles without errors.

---

### Task 2: Translation Keys

**Files:**
- Modify: `web/src/i18n/locales/en.json`
- Modify: `web/src/i18n/locales/it.json`

**Interfaces:**
- Produces: `settings` namespace in both locales

- [ ] **Step 2.1: Add English settings keys to `en.json`**

```json
"settings": {
  "title": "Settings",
  "language": "Language",
  "reset": "Reset to Default",
  "resetConfirm": "Reset all settings to default values?"
}
```

- [ ] **Step 2.2: Add Italian settings keys to `it.json`**

```json
"settings": {
  "title": "Impostazioni",
  "language": "Lingua",
  "reset": "Ripristina predefiniti",
  "resetConfirm": "Ripristinare tutte le impostazioni ai valori predefiniti?"
}
```

- [ ] **Step 2.3: Verify**

Run dev server, check no console errors about missing keys.

---

### Task 3: Settings Component

**Files:**
- Create: `web/src/components/Settings.jsx`

**Interfaces:**
- Consumes: `useTranslation` hook, `invoke` from `@tauri-apps/api/core`
- Produces: `Settings` component rendering dropdown + reset button

- [ ] **Step 3.1: Create `Settings.jsx` with language dropdown**

Dropdown options: `[{code: 'en', label: 'English', flag: '🇺🇸'}, {code: 'it', label: 'Italiano', flag: '🇮🇹'}]`
Selected value bound to current language from i18n.
On change: call `i18n.changeLanguage(code)` + `invoke('save_settings_user', { settings: { language: code } })`.

- [ ] **Step 3.2: Add Reset button with confirmation**

On click: confirm via `window.confirm(t('settings.resetConfirm'))` → if yes: `invoke('reset_settings_user')` → then `i18n.changeLanguage('en')`.

- [ ] **Step 3.3: Load user settings on mount (optional)**

Could call `get_settings_user` on mount to sync, but i18n already loads from localStorage. Keep simple: trust i18n state.

- [ ] **Step 3.4: Style**

Match existing app aesthetic: card-like container, labeled dropdown, button with secondary style.

---

### Task 4: App Integration

**Files:**
- Modify: `web/src/App.jsx`

**Interfaces:**
- Consumes: `Settings` component, `invoke` from Tauri
- Produces: `activeView` state includes `'settings'`, loads user settings on login

- [ ] **Step 4.1: Import `Settings` component**

- [ ] **Step 4.2: Add `'settings'` to `activeView` handling**

Render `<Settings />` when `activeView === 'settings'`.

- [ ] **Step 4.3: Load user settings on login**

In `handleLogin`, after successful login: `invoke('get_settings_user')` → if returned language differs from current i18n language, call `i18n.changeLanguage(settings.language)`.

---

### Task 5: Sidebar Footer Icon

**Files:**
- Modify: `web/src/components/Sidebar.jsx`

**Interfaces:**
- Consumes: `onViewChange` prop, `t` from useTranslation
- Produces: Settings icon in footer (both collapsed & expanded), removes language button

- [ ] **Step 5.1: Add settings icon to footer (expanded)**

In footer section (where logout button is), add:
```jsx
<button className="sidebar-settings-btn" onClick={() => onViewChange('settings')} title={t('settings.title')}>
  ⚙️ <span>{t('settings.title')}</span>
</button>
```
Place before logout button.

- [ ] **Step 5.2: Add settings icon for collapsed state**

In collapsed footer (currently empty), add icon-only button with `aria-label={t('settings.title')}`.

- [ ] **Step 5.3: Remove language toggle button**

Delete the `sidebar-lang-btn` button and its `handleLanguageChange` / `currentLang` logic.

- [ ] **Step 5.4: Remove unused `languages` array and `currentLang`**

Clean up dead code.

---

### Task 6: Delete Unused LanguageSelector

**Files:**
- Delete: `web/src/components/LanguageSelector.jsx`

**Interfaces:** None (was unused)

- [ ] **Step 6.1: Delete file**

- [ ] **Step 6.2: Verify no imports remain**

`grep -r LanguageSelector web/src` should return nothing.

---

### Task 7: End-to-End Verification

**Files:** None (manual test)

- [ ] **Step 7.1: Build and run**

`cd web && npm run build && cd ../src-tauri && cargo tauri dev`

- [ ] **Step 7.2: Test language change**

Open Settings → change to Italiano → UI switches to Italian → reload app → language persists.

- [ ] **Step 7.3: Test reset**

Open Settings → click Reset → confirm → language returns to English → reload → stays English.

- [ ] **Step 7.4: Test collapsed sidebar**

Collapse sidebar → settings icon visible → click → opens Settings view.

- [ ] **Step 7.5: Verify files exist**

Check `appLocalDataDir/settings_defaults.json` and `settings_user.json` exist and have correct content.

---

## Execution Notes

Tasks 1-2 are independent (Rust vs translations). Tasks 3-6 depend on 1-2. Task 7 is final verification.

Recommended execution: Native (single session) — tasks are tightly coupled through shared interfaces (Tauri commands, translation keys, component imports).