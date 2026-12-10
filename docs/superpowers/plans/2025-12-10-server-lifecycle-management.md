# Server Lifecycle Management Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add bulk server lifecycle operations (Start, Shutdown, Force Shutdown) to the Server List view with parallel execution, confirmation modals, and auto-refresh.

**Architecture:** Three new Tauri commands in Rust call WebLogic REST POST endpoints. Frontend adds checkbox selection, bulk action toolbar, confirmation modals, and parallel Promise.all execution with single auto-refresh.

**Tech Stack:** Rust (Tauri commands), React (ServerList.jsx), i18next (translations), existing weblogic_post helper, CSS for toolbar/modal

**Spec:** `docs/superpowers/specs/2025-12-10-server-lifecycle-management-design.md`

## Global Constraints
- Tauri commands: async, return `CommandResult<String>`, use existing `weblogic_post` helper
- WebLogic endpoints: POST `/domainRuntime/serverLifeCycleRuntimes/{serverName}/{start|shutdown|forceShutdown}`
- Frontend: React hooks, existing `useTranslation` hook, existing `PieChart`/`badge` patterns
- i18n: Add keys to `en.json` and `it.json` under `servers.*` namespace
- Parallel execution: `Promise.all` with per-server result tracking
- Single auto-refresh: Call existing `loadServers()` once after all operations complete

## Review Focus
1. **Empty selection** — action buttons must be disabled when no servers selected
2. **All RUNNING selected for Start** — Start button disabled, no API calls made
3. **All SHUTDOWN selected for Shutdown** — Shutdown button disabled
4. **Network failure during parallel ops** — other requests continue, errors collected in summary toast
5. **401 Unauthorized** — bubbles up as "Invalid credentials" (existing pattern), stops all ops

---

### Task 1: Backend - Add three server lifecycle Tauri commands

**Files:**
- Modify: `src-tauri/src/commands.rs` (append after `get_servers`)

**Interfaces:**
- Consumes: `weblogic_post` helper, `basic_auth_header`, `APP_REQUESTED_BY` constant
- Produces: Three async Tauri commands: `start_server`, `shutdown_server`, `force_shutdown_server` each `(host: String, user: String, password: String, server_name: String) -> CommandResult<String>`

- [ ] **Step 1: Write the failing test**

```bash
# No existing unit test infrastructure for Tauri commands; verify via manual cargo check
cd src-tauri && cargo check 2>&1 | grep -E "start_server|shutdown_server|force_shutdown_server" || echo "Commands not yet defined"
```
Expected: Commands not found

- [ ] **Step 2: Implement `start_server` in `src-tauri/src/commands.rs`**

Add after `get_servers` function. Use `weblogic_post` to POST `/management/weblogic/latest/domainRuntime/serverLifeCycleRuntimes/{server_name}/start` with empty JSON body. Return "ok" on success.

- [ ] **Step 3: Implement `shutdown_server` in `src-tauri/src/commands.rs`**

Same pattern, endpoint: `.../{server_name}/shutdown`

- [ ] **Step 4: Implement `force_shutdown_server` in `src-tauri/src/commands.rs`**

Same pattern, endpoint: `.../{server_name}/forceShutdown`

- [ ] **Step 5: Run cargo check to verify compiles**

```bash
cd src-tauri && cargo check
```
Expected: PASS (no errors)

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/commands.rs
git commit -m "feat(backend): add start_server, shutdown_server, force_shutdown_server commands"
```

---

### Task 2: Frontend - Add i18n translation keys for server actions

**Files:**
- Modify: `web/src/i18n/locales/en.json`
- Modify: `web/src/i18n/locales/it.json`

**Interfaces:**
- Consumes: Existing `servers` namespace in both locale files
- Produces: New keys under `servers.*` for actions, confirmations, toasts

- [ ] **Step 1: Add English keys to `web/src/i18n/locales/en.json`**

Add under `servers`:
```json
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
```

- [ ] **Step 2: Add Italian keys to `web/src/i18n/locales/it.json`**

Add under `servers` (translated):
```json
"selectAll": "Seleziona tutto",
"selectedCount": "{count} selezionati",
"actionStart": "Avvia",
"actionShutdown": "Arresta",
"actionForceShutdown": "Arresto forzato",
"confirmStart": "Avviare {count} server?",
"confirmShutdown": "Arrestare {count} server?",
"confirmForceShutdown": "Arresto forzato di {count} server? Questo terminerà immediatamente senza arresto graceful.",
"toastStartSuccess": "Avviati {success}/{total} server",
"toastShutdownSuccess": "Arrestati {success}/{total} server",
"toastForceShutdownSuccess": "Arresto forzato {success}/{total} server",
"toastPartialFailure": "{failed} di {total} falliti: {errors}"
```

- [ ] **Step 3: Verify JSON syntax**

```bash
cd web && node -e "console.log(JSON.parse(require('fs').readFileSync('src/i18n/locales/en.json', 'utf8')).servers.selectAll)"
cd web && node -e "console.log(JSON.parse(require('fs').readFileSync('src/i18n/locales/it.json', 'utf8')).servers.selectAll)"
```
Expected: Both print the translation strings

- [ ] **Step 4: Commit**

```bash
git add web/src/i18n/locales/en.json web/src/i18n/locales/it.json
git commit -m "feat(i18n): add server lifecycle action translations"
```

---

### Task 3: Frontend - Add selection state and bulk action toolbar to ServerList

**Files:**
- Modify: `web/src/components/ServerList.jsx`

**Interfaces:**
- Consumes: `servers` state, `loadServers` function, `useTranslation` hook, `t` function
- Produces: `selectedServers` Set state, `selectAll` boolean, `showBulkActions` derived, toolbar UI, checkbox column in table

- [ ] **Step 1: Add selection state hooks**

After `const [sortField, setSortField] = useState('name')`:
```jsx
const [selectedServers, setSelectedServers] = useState(new Set())
const [selectAll, setSelectAll] = useState(false)
```

- [ ] **Step 2: Add select-all handler and sync with `selectAll` checkbox**

```jsx
const handleSelectAll = (checked) => {
  setSelectAll(checked)
  if (checked) {
    setSelectedServers(new Set(sortedServers.map(s => s.name)))
  } else {
    setSelectedServers(new Set())
  }
}

const handleSelectServer = (serverName, checked) => {
  setSelectedServers(prev => {
    const next = new Set(prev)
    if (checked) next.add(serverName)
    else next.delete(serverName)
    return next
  })
}

useEffect(() => {
  setSelectAll(selectedServers.size === sortedServers.length && sortedServers.length > 0)
}, [selectedServers, sortedServers.length])
```

- [ ] **Step 3: Add checkbox column to table header and rows**

Header: `<th><input type="checkbox" checked={selectAll} onChange={e => handleSelectAll(e.target.checked)} /></th>`
Row: `<td><input type="checkbox" checked={selectedServers.has(s.name)} onChange={e => handleSelectServer(s.name, e.target.checked)} /></td>`

- [ ] **Step 4: Add bulk action toolbar (conditionally rendered)**

After table or before, when `selectedServers.size > 0`:
```jsx
{selectedServers.size > 0 && (
  <div className="bulk-actions">
    <span className="selected-count">{t('servers.selectedCount', { count: selectedServers.size })}</span>
    <div className="bulk-buttons">
      <button className="bulk-btn" onClick={() => handleBulkAction('start')} disabled={allRunning}>
        {t('servers.actionStart')}
      </button>
      <button className="bulk-btn danger" onClick={() => handleBulkAction('shutdown')} disabled={allShutdown}>
        {t('servers.actionShutdown')}
      </button>
      <button className="bulk-btn danger" onClick={() => handleBulkAction('forceShutdown')}>
        {t('servers.actionForceShutdown')}
      </button>
    </div>
  </div>
)}
```
Derived: `allRunning = selectedServers.size > 0 && [...selectedServers].every(name => servers.find(s => s.name === name)?.state === 'RUNNING')`
Derived: `allShutdown = selectedServers.size > 0 && [...selectedServers].every(name => servers.find(s => s.name === name)?.state === 'SHUTDOWN')`

- [ ] **Step 5: Add CSS for bulk actions in `web/src/App.css`**

```css
.bulk-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 16px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  margin-top: 16px;
}
.selected-count { font-size: 13px; color: #374151; font-weight: 500; }
.bulk-buttons { display: flex; gap: 8px; }
.bulk-btn { padding: 8px 16px; font-size: 13px; font-weight: 600; border-radius: 6px; border: none; cursor: pointer; transition: all 0.2s; }
.bulk-btn:disabled { opacity: 0.5; cursor: not-allowed; }
.bulk-btn:not(.danger) { background: #3b82f6; color: white; }
.bulk-btn:not(.danger):hover:not(:disabled) { background: #2563eb; }
.bulk-btn.danger { background: #ef4444; color: white; }
.bulk-btn.danger:hover:not(:disabled) { background: #dc2626; }
```

- [ ] **Step 6: Verify build**

```bash
cd web && npm run build
```
Expected: PASS

- [ ] **Step 7: Commit**

```bash
git add web/src/components/ServerList.jsx web/src/App.css
git commit -m "feat(frontend): add server selection and bulk action toolbar"
```

---

### Task 4: Frontend - Add confirmation modal and bulk execution logic

**Files:**
- Modify: `web/src/components/ServerList.jsx`

**Interfaces:**
- Consumes: `selectedServers`, `servers`, `host/user/password` props, `loadServers`, `invoke` from `@tauri-apps/api/core`, `t` from `useTranslation`
- Produces: `showConfirmModal`, `pendingAction`, `confirmCount` state; `handleBulkAction`, `executeBulkAction`, `closeConfirmModal` handlers

- [ ] **Step 1: Add modal state hooks**

```jsx
const [showConfirmModal, setShowConfirmModal] = useState(false)
const [pendingAction, setPendingAction] = useState(null) // 'start' | 'shutdown' | 'forceShutdown'
```

- [ ] **Step 2: Implement `handleBulkAction(action)`**

```jsx
const handleBulkAction = (action) => {
  setPendingAction(action)
  setShowConfirmModal(true)
}
```

- [ ] **Step 3: Implement `executeBulkAction()` with parallel Promise.all**

```jsx
const executeBulkAction = async () => {
  const serverNames = Array.from(selectedServers)
  const commandMap = {
    start: 'start_server',
    shutdown: 'shutdown_server',
    forceShutdown: 'force_shutdown_server'
  }
  const command = commandMap[pendingAction]
  const toastKeyMap = {
    start: 'toastStartSuccess',
    shutdown: 'toastShutdownSuccess',
    forceShutdown: 'toastForceShutdownSuccess'
  }
  const toastKey = toastKeyMap[pendingAction]

  setShowConfirmModal(false)
  
  const results = await Promise.all(
    serverNames.map(async (name) => {
      try {
        await invoke(command, { host, user, password, server_name: name })
        return { name, success: true }
      } catch (err) {
        return { name, success: false, error: String(err) }
      }
    })
  )

  const successCount = results.filter(r => r.success).length
  const totalCount = results.length
  const failed = results.filter(r => !r.success)

  let toastMessage = t(`servers.${toastKey}`, { success: successCount, total: totalCount })
  if (failed.length > 0) {
    const errors = failed.map(f => `${f.name}: ${f.error}`).join('; ')
    toastMessage += ` | ${t('servers.toastPartialFailure', { failed: failed.length, total: totalCount, errors })}`
  }

  // TODO: Show toast (see Step 5)
  console.log('TOAST:', toastMessage)
  
  await loadServers()
  setSelectedServers(new Set())
  setPendingAction(null)
}
```

- [ ] **Step 4: Add confirmation modal JSX**

```jsx
{showConfirmModal && (
  <div className="modal-overlay" onClick={closeConfirmModal}>
    <div className="modal" onClick={e => e.stopPropagation()}>
      <div className="modal-header">
        <h3>{t(`servers.confirm${pendingAction.charAt(0).toUpperCase() + pendingAction.slice(1)}`, { count: selectedServers.size })}</h3>
        <button className="modal-close" onClick={closeConfirmModal}>×</button>
      </div>
      <div className="modal-footer">
        <button className="refresh-btn" onClick={closeConfirmModal}>{t('common.close')}</button>
        <button className="refresh-btn primary" onClick={executeBulkAction}>{t('servers.action' + pendingAction.charAt(0).toUpperCase() + pendingAction.slice(1))}</button>
      </div>
    </div>
  </div>
)}
```

- [ ] **Step 5: Add toast notification system (simple inline)**

Add after imports: `const [toast, setToast] = useState(null)`

Add toast display JSX before return:
```jsx
{toast && (
  <div className={`toast toast-${toast.type}`} onClick={() => setToast(null)}>
    {toast.message}
  </div>
)}
```

Replace `console.log('TOAST:', toastMessage)` with:
```jsx
setToast({ type: failed.length > 0 ? 'warning' : 'success', message: toastMessage })
setTimeout(() => setToast(null), 5000)
```

- [ ] **Step 6: Add toast CSS in `web/src/App.css`**

```css
.toast {
  position: fixed;
  bottom: 24px;
  right: 24px;
  padding: 12px 20px;
  border-radius: 8px;
  font-size: 13px;
  font-weight: 500;
  z-index: 2000;
  max-width: 400px;
  box-shadow: 0 10px 25px -5px rgba(0,0,0,0.15);
  cursor: pointer;
  animation: slideIn 0.3s ease;
}
.toast-success { background: #10b981; color: white; }
.toast-warning { background: #f59e0b; color: white; }
.toast-error { background: #ef4444; color: white; }
@keyframes slideIn { from { opacity: 0; transform: translateY(20px); } to { opacity: 1; transform: translateY(0); } }
```

- [ ] **Step 7: Add `closeConfirmModal` handler**

```jsx
const closeConfirmModal = () => {
  setShowConfirmModal(false)
  setPendingAction(null)
}
```

- [ ] **Step 8: Verify build**

```bash
cd web && npm run build
```
Expected: PASS

- [ ] **Step 9: Commit**

```bash
git add web/src/components/ServerList.jsx web/src/App.css
git commit -m "feat(frontend): add confirmation modal and parallel bulk execution with toast"
```

---

### Task 5: Integration test and final polish

**Files:**
- No new files; verify all components work together

**Interfaces:**
- Consumes: All previous tasks
- Produces: Working feature end-to-end

- [ ] **Step 1: Build frontend**

```bash
cd web && npm run build
```
Expected: PASS

- [ ] **Step 2: Build Tauri backend**

```bash
cd src-tauri && cargo build --release
```
Expected: PASS

- [ ] **Step 3: Manual verification checklist**

- [ ] Checkbox in header selects/deselects all visible rows
- [ ] Individual checkboxes toggle selection
- [ ] Bulk toolbar appears only when >0 selected
- [ ] Start button disabled when all selected are RUNNING
- [ ] Shutdown button disabled when all selected are SHUTDOWN
- [ ] Force Shutdown always enabled
- [ ] Clicking action opens confirmation modal with correct message
- [ ] Confirmation shows server count via i18n
- [ ] Force Shutdown modal includes "immediately without graceful shutdown" warning
- [ ] Executing runs all selected in parallel (network tab shows concurrent requests)
- [ ] Success toast shows "Started X/Y server(s)"
- [ ] Partial failure toast shows failure details
- [ ] Server list auto-refreshes after operation (new states visible)
- [ ] Selection clears after operation
- [ ] Italian translations display correctly when language switched

- [ ] **Step 4: Commit any final fixes**

```bash
git add -A
git commit -m "feat: polish server lifecycle management"
```

---

## Execution Notes

- Tasks 1-2 can be done in parallel (backend vs i18n)
- Tasks 3-4 are sequential (toolbar then modal/execution)
- Task 5 is final integration
- Each task ends with a working, testable increment
- No test framework exists for Tauri commands; manual cargo check + frontend build are the verification gates