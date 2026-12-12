# Settings Screen Design

## Intent & Why

Create a Settings screen accessible via a footer icon in the sidebar. In this first iteration, it allows:
- Selecting application language via dropdown (EN/IT)
- Resetting to default language

Future settings will be added here. The settings persistence uses two files in `appLocalDataDir`:
- `settings_defaults.json` — default values (managed by app, can be updated via updates)
- `settings_user.json` — user overrides (persisted via UI)

On reset, the user file is cleared and defaults are reapplied.

## Goals

- Settings icon in sidebar footer (collapsed & expanded)
- Settings view with dropdown language selector + reset button
- Rust commands to read/write both settings files
- Language change persists across sessions
- Remove existing language toggle from sidebar footer
- Remove unused `LanguageSelector.jsx` component

## Non-Goals

- Theme selection (future)
- Auto-refresh interval (future)
- Server connection defaults (future)

## Constraints

- Tauri v2 with `tauri::path::BaseDirectory::AppLocalData`
- Existing i18n system uses i18next with localStorage
- Settings files must be JSON, human-readable
- Default language: English

## Approaches Considered

### 1. Single settings file (rejected)
One file merging defaults + user values. Rejected: harder to reset cleanly, no clear separation.

### 2. Two files: defaults + user overrides (chosen)
- `settings_defaults.json` — shipped/updated with app
- `settings_user.json` — only user changes
- Reset = delete user file
- Easy to reason about, version, and migrate

### 3. Settings in localStorage only (rejected)
User wants files accessible via Rust API for potential external tooling/backup.

## Design

### Rust Commands (commands.rs)

```rust
#[derive(Serialize, Deserialize)]
pub struct AppSettings {
    pub language: String, // "en" | "it"
}

#[command]
pub async fn get_settings_defaults() -> CommandResult<AppSettings>

#[command]
pub async fn get_settings_user() -> CommandResult<AppSettings>

#[command]
pub async fn save_settings_user(settings: AppSettings) -> CommandResult<()>

#[command]
pub async fn reset_settings_user() -> CommandResult<()>
```

File paths: `{appLocalDataDir}/settings_defaults.json`, `{appLocalDataDir}/settings_user.json`

On first run: create defaults file if missing with `{"language": "en"}`.

### Frontend

#### New Files
- `web/src/components/Settings.jsx` — Settings view component

#### Modified Files
- `web/src/App.jsx` — Add 'settings' view, load settings on startup
- `web/src/components/Sidebar.jsx` — Add settings icon in footer, remove language button
- `web/src/i18n/locales/en.json` + `it.json` — Add settings translations
- Delete `web/src/components/LanguageSelector.jsx` (unused)

#### Settings View Layout
```
┌─────────────────────────────────────┐
│  Settings (t('settings.title'))     │
├─────────────────────────────────────┤
│                                     │
│  Language / Lingua                  │
│  ┌─────────────────────────────┐   │
│  │ ▼ English        🇺🇸       │   │  ← Dropdown
│  └─────────────────────────────┘   │
│                                     │
│  [Reset to Default]                 │  ← Button
│                                     │
└─────────────────────────────────────┘
```

#### Sidebar Footer (both collapsed & expanded)
- Expanded: Settings icon + label "Settings"
- Collapsed: Settings icon only (⚙️ or 'S')

### Translations to Add

**en.json:**
```json
"settings": {
  "title": "Settings",
  "language": "Language",
  "reset": "Reset to Default",
  "resetConfirm": "Reset all settings to default values?"
}
```

**it.json:**
```json
"settings": {
  "title": "Impostazioni",
  "language": "Lingua",
  "reset": "Ripristina predefiniti",
  "resetConfirm": "Ripristinare tutte le impostazioni ai valori predefiniti?"
}
```

## Implementation Order

1. Rust: Add commands for settings files
2. Rust: Register commands in main.rs
3. Frontend: Add translation keys
4. Frontend: Create Settings.jsx component
5. Frontend: Update App.jsx to handle settings view + load settings on init
6. Frontend: Update Sidebar.jsx footer icon + remove language button
7. Frontend: Delete LanguageSelector.jsx
8. Test: Verify language change + persist + reset

## Open Questions (Resolved)

- Settings access: Footer icon only ✓
- Language selector: Dropdown ✓
- Reset: Two-file system with defaults ✓
- Future settings: Extensible structure ✓