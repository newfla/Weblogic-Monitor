# Server Lifecycle Management Design (v9)

## Intent & Why
Enable operators to start, shutdown, and force-shutdown multiple WebLogic servers from the monitor UI. Currently servers are read-only; this adds write operations for lifecycle control.

## Goals
- Bulk selection of servers via checkboxes
- Three actions: Start, Shutdown, Force Shutdown
- Parallel execution of bulk operations
- Confirmation modals for destructive actions (Shutdown, Force Shutdown)
- Single auto-refresh of server list after any operation
- Clear success/error feedback per server

## Non-Goals
- Per-row action buttons (deferred)
- Scheduled operations
- Role-based access control
- Operation history/audit log

## Constraints
- WebLogic REST API: POST `/domainRuntime/serverLifeCycleRuntimes/{serverName}/{start|shutdown|forceShutdown}`
- Requires Basic Auth + X-Requested-By header (already handled by `weblogic_post`)
- Tauri commands must be async, return `CommandResult<String>`
- Frontend uses React + i18n + existing PieChart/Table patterns

## Approaches Considered

### 1. Sequential bulk execution
**Trade-off**: Simpler error handling, slower for many servers
**Rejected**: User requested parallel

### 2. Parallel bulk execution (chosen)
**Trade-off**: Faster, but partial failures need individual reporting
**Mitigation**: Return per-server results, show summary toast

### 3. Optimistic UI updates
**Trade-off**: Feels faster, but state may diverge from reality
**Rejected**: User wants single auto-refresh after API completes

## Design

### Backend (Rust/Tauri)
Add three commands in `commands.rs`:
```rust
#[command]
pub async fn start_server(host, user, password, server_name) -> CommandResult<String>

#[command]
pub async fn shutdown_server(host, user, password, server_name) -> CommandResult<String>

#[command]
pub async fn force_shutdown_server(host, user, password, server_name) -> CommandResult<String>
```
Each calls `weblogic_post` to `/serverLifeCycleRuntimes/{serverName}/{operation}`.

### Frontend (React)

#### ServerList.jsx changes
1. **Selection state**: `selectedServers: Set<string>` + `selectAll` checkbox in table header
2. **Bulk action toolbar**: Visible when `selectedServers.size > 0`
   - Dropdown/button group: Start | Shutdown | Force Shutdown
   - Disabled states: Start disabled if all selected are RUNNING; Shutdown disabled if all SHUTDOWN
3. **Confirmation modal**:
   - Shutdown: "Shutdown {N} server(s)?"
   - Force Shutdown: "Force shutdown {N} server(s)? This will terminate immediately without graceful shutdown."
   - Start: no confirmation (or simple "Start {N} server(s)?")
4. **Execution**:
   - Call Tauri commands in parallel via `Promise.all`
   - Collect results: `{serverName, success, error?}[]`
   - Show summary toast: "Started 3/3 servers" or "Shutdown: 2 succeeded, 1 failed"
   - Call `loadServers()` once after all complete
5. **Translations**: Add keys for actions, confirmations, toast messages

#### UI Sketch
```
┌─────────────────────────────────────────────────────────┐
│ Server Status                    [Refresh]              │
├─────────────────────────────────────────────────────────┤
│ [PieChart]                    [Legend]                  │
├─────────────────────────────────────────────────────────┤
│ [✓] Name        State          Updated          ▼     │
│ ─── ────        ─────          ────────          ─     │
│ [☐] server1     RUNNING        10:30:00                │
│ [☐] server2     SHUTDOWN       10:29:45                │
│ [☐] server3     RUNNING        10:30:12                │
│                                                     │
│ [3 selected]  [Start] [Shutdown] [Force Shutdown]    │
└─────────────────────────────────────────────────────────┘
```

## i18n Keys to Add
```json
{
  "servers": {
    "selectAll": "Select all",
    "selectedCount": "{count} selected",
    "actionStart": "Start",
    "actionShutdown": "Shutdown",
    "actionForceShutdown": "Force Shutdown",
    "confirmStart": "Start {count} server(s)?",
    "confirmShutdown": "Shutdown {count} server(s)?",
    "confirmForceShutdown": "Force shutdown {count} server(s)? This will terminate immediately without graceful shutdown.",
    "toastStartSuccess": "Started {success}/{total} server(s)",
    "toastShutdownSuccess": "Shutdown {success}/{total} server(s)",
    "toastForceShutdownSuccess": "Force shutdown {success}/{total} server(s)",
    "toastPartialFailure": "{failed} of {total} failed: {errors}"
  }
}
```

## Error Handling
- Network/auth errors: show in toast, don't block other parallel requests
- Per-server HTTP errors: collect in results, show in summary
- 401 Unauthorized: bubble up as "Invalid credentials" (existing pattern)
- Empty selection: disable action buttons

## Implementation Order
1. Backend: Add three Tauri commands
2. Frontend: Selection state + bulk toolbar
3. Frontend: Confirmation modal + i18n
4. Frontend: Parallel execution + toast + auto-refresh
5. Testing: Manual verify with WebLogic instance