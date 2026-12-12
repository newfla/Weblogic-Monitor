# API Settings Design

## Intent & Why

Add configurable API parameters to the Settings screen, organized by functionality:
- **Messages**: JMS message fetch limits and move timeouts
- **Server Shutdown**: Graceful shutdown timeout
- **General Timeouts**: HTTP client timeouts for GET/POST

Users can tune these for their environment (slow networks, large queues, etc.)

## Goals

- Add 5 new settings to `AppSettings` struct (Rust + frontend)
- Organize Settings UI in 3 collapsible sections with tooltips
- Persist in same `settings_user.json` / `settings_defaults.json`
- Tooltips show description + default value
- No range validation (free input)
- Update defaults file on first run

## Non-Goals

- Range validation (min/max)
- Server-specific settings (global only for now)
- Runtime apply without restart (requires app restart for HTTP timeouts)

## Settings Structure

### Rust: AppSettings
```rust
pub struct AppSettings {
    pub language: String,
    // Messages
    pub messages_max_count: u32,           // default: 10000
    pub messages_move_timeout_sec: u32,    // default: 30
    // Server Shutdown
    pub shutdown_timeout_sec: u32,         // default: 30
    // General Timeouts
    pub http_get_timeout_sec: u32,         // default: 10
    pub http_post_timeout_sec: u32,        // default: 15
}
```

### Defaults File (`settings_defaults.json`)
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

## UI Design

### Settings Screen - Three Sections

```
┌─────────────────────────────────────────────────────────────┐
│ Settings                                    [Reset to Default] │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  ▼ Messages                                          ⓘ     │
│     ┌─────────────────────────────────────────────────┐   │
│     │ Max Messages per Fetch                    [10000] │   │
│     │ Max messages returned by getJMSMessages.        │   │
│     │ Default: 10000                                  │   │
│     └─────────────────────────────────────────────────┘   │
│     ┌─────────────────────────────────────────────────┐   │
│     │ Move Messages Timeout (sec)                   [30]  │   │
│     │ Timeout for moveMessages operation.             │   │
│     │ Default: 30                                     │   │
│     └─────────────────────────────────────────────────┘   │
│                                                              │
│  ▼ Server Shutdown                                         ⓘ  │
│     ┌─────────────────────────────────────────────────┐   │
│     │ Graceful Shutdown Timeout (sec)               [30]  │   │
│     │ Seconds to wait for graceful shutdown.          │   │
│     │ Default: 30                                     │   │
│     └─────────────────────────────────────────────────┘   │
│                                                              │
│  ▼ General Timeouts                                        ⓘ  │
│     ┌─────────────────────────────────────────────────┐   │
│     │ HTTP GET Timeout (sec)                        [10]  │   │
│     │ Timeout for GET requests (login, lists, etc).   │   │
│     │ Default: 10                                     │   │
│     └─────────────────────────────────────────────────┘   │
│     ┌─────────────────────────────────────────────────┐   │
│     │ HTTP POST Timeout (sec)                       [15]  │   │
│     │ Timeout for POST requests (ops, move, etc).     │   │
│     │ Default: 15                                     │   │
│     └─────────────────────────────────────────────────┘   │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

### Tooltip Format
```
[Label] ⓘ
  → Hover: "Max messages returned by getJMSMessages. Default: 10000"
```

## Translation Keys

```json
"settings": {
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
}
```

## Implementation Order

1. **Rust**: Update `AppSettings` struct + defaults + commands
2. **Translations**: Add keys to en.json / it.json
3. **Frontend Types**: Update Settings component with new fields
4. **UI**: Add three sections with collapsible cards + tooltips
5. **Integration**: Wire up to commands + apply on change
6. **Defaults**: Update `ensure_defaults_exists` with new fields

## Affected Files

- `src-tauri/src/commands.rs` - AppSettings struct, defaults, commands
- `src-tauri/src/main.rs` - Command registration (already registered)
- `web/src/i18n/locales/en.json` + `it.json` - Translations
- `web/src/components/Settings.jsx` - UI with 3 sections
- `web/src/App.css` - Section/collapsible/tooltip styles