# Piano v6 — move_messages Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Aggiungere comando Tauri `move_jms_messages` e UI per spostare messaggi JMS tra code

**Architecture:** Estensione backward-compatible del backend esistente (nuovo comando) + UI integrata in `JmsQueuesView` per selezione multipla messaggi e scelta coda destinazione

**Tech Stack:** Rust (Tauri v2, reqwest, serde), React 18, Vite, CSS Modules esistenti

**Spec:** `docs/superpowers/specs/2024-12-08-move-messages-design.md`

## Global Constraints
- Seguire pattern esistenti in `commands.rs`: `weblogic_post`, `CommandResult`, tracing, gestione errori HTTP 401/404/500
- Mantenere naming convention: `snake_case` Rust, `camelCase` JS, comandi Tauri `snake_case`
- Riutilizzare tipi esistenti: `JmsQueueInfo`, `JmsMessageInfo`
- Frontend: usare classi CSS esistenti (`.servers-table`, `.refresh-btn`, `.error`, `.loading`, modal styles)
- TDD: scrivere test prima del codice (backend: `cargo test`, frontend: `npm test` se configurato)

## Review Focus
1. **Target destination format**: WebLogic accetta **JNDI name** per `targetDestination` (non full_name). `JmsQueueInfo` deve esporre `jndi_name`
2. **Message IDs compatibility**: ID da `getJMSMessages` compatibili con `moveJMSMessages`? (presumibilmente stessi ID interni)
3. **Cross-JMS-server move**: **Limitato a stesso `jms_server`** — frontend filtra target per `jms_server` uguale a sorgente
4. **Empty selection guard**: UI bottone **disabilitato** (non nascosto) se 0 selezionati; backend valida `message_ids.is_empty()`
5. **Large message sets**: Move funziona solo su messaggi visibili (max 10000 da `getJMSMessages`). Documentare in UI.

---

### Task 1: Backend - Add `move_jms_messages` command + extend `JmsQueueInfo`

**Files:**
- Modify: `src-tauri/src/commands.rs` (add `jndi_name` to `JmsQueueInfo`, add new command after `get_jms_messages`)
- Test: `src-tauri/tests/move_messages_test.rs` (new integration test file)

**Interfaces:**
- Consumes: `weblogic_post`, `CommandResult`, `basic_auth_header`, `APP_REQUESTED_BY` from same file
- Produces: `move_jms_messages` command callable from frontend via `invoke('move_jms_messages', {...})`; `JmsQueueInfo.jndi_name` per target destination

- [ ] **Step 1.1: Write failing integration test**

```rust
// src-tauri/tests/move_messages_test.rs
use weblogic_monitor::commands::{move_jms_messages, CommandResult};

#[tokio::test]
async fn test_move_jms_messages_invalid_credentials() {
    // Test che credenziali errate ritornano errore "Credenziali non valide"
    let result = move_jms_messages(
        "localhost:7001".to_string(),
        "baduser".to_string(),
        "badpass".to_string(),
        "AdminServer".to_string(),
        "JMSServer1".to_string(),
        "MyQueue".to_string(),
        "MyQueue".to_string(),
        "jms.module.Queue1".to_string(),  // target destination
        vec!["ID:123".to_string()],
    ).await;
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "Credenziali non valide");
}

#[tokio::test]
async fn test_move_jms_messages_empty_message_ids() {
    // Test che lista vuota di message_ids ritorna errore validazione
    let result = move_jms_messages(
        "localhost:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
        "AdminServer".to_string(),
        "JMSServer1".to_string(),
        "MyQueue".to_string(),
        "MyQueue".to_string(),
        "jms.module.Queue2".to_string(),
        vec![],  // empty
    ).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("almeno un messaggio"));
}
```

- [ ] **Step 1.2: Run test to verify it fails**

```bash
cd src-tauri && cargo test test_move_jms_messages -- --nocapture
```
Expected: FAIL - function `move_jms_messages` not found

- [ ] **Step 1.3: Extend `JmsQueueInfo` with `jndi_name` field**

In `commands.rs`, modify `JmsQueueInfo` struct (around line 380):

```rust
/// Information about a JMS queue.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JmsQueueInfo {
    pub name: String,
    pub server: String,
    pub messages_count: u32,
    // Campi interni per costruire il path REST di get_jms_messages.
    pub physical_server: String,
    pub jms_server: String,
    // Nome completo della coda come restituito da WebLogic (es. modulo!stringa@vero_nome_queue).
    pub full_name: String,
    // JNDI name della coda (es. jms.module.MyQueue) per operazioni come moveJMSMessages.
    pub jndi_name: String,
}
```

- [ ] **Step 1.4: Update `get_jms_queues` to extract `jndi_name`**

In `parse_jms_queues_from_items` (around line 560), extract JNDI name from item:

```rust
// Estrae JNDI name dal link href o campo jndiName
let jndi_name = item
    .pointer("/links/0/href")
    .and_then(|v| v.as_str())
    .and_then(|href| href.split('/').next_back())  // ultima parte dell'URL
    .unwrap_or(&name)
    .to_string();

queues.push(JmsQueueInfo {
    name,
    server: server_label.to_string(),
    messages_count,
    physical_server: physical_server.to_string(),
    jms_server: jms_server_raw.to_string(),
    full_name: name_raw.to_string(),
    jndi_name,
});
```

- [ ] **Step 1.5: Implement `move_jms_messages` command in `commands.rs`**

Add after `get_jms_messages`:

```rust
/// Sposta messaggi JMS da una coda a un'altra destinazione.
/// Usa l'operazione moveJMSMessages di WebLogic REST.
#[command]
pub async fn move_jms_messages(
    host: String,
    user: String,
    password: String,
    // Source queue (dove sono i messaggi ora)
    physical_server: String,
    jms_server: String,
    full_name: String,
    queue_name: String,
    // Target queue
    target_destination: String,  // JNDI name della coda destinazione
    // Messages to move
    message_ids: Vec<String>,
) -> CommandResult<String> {
    // Validazione input
    if message_ids.is_empty() {
        return Err("Almeno un messaggio deve essere selezionato".to_string());
    }
    if target_destination.trim().is_empty() {
        return Err("Destinazione target obbligatoria".to_string());
    }

    // Percorso per moveJMSMessages (analogo a getJMSMessages)
    let move_path = format!(
        "/management/weblogic/latest/domainRuntime/serverRuntimes/{}/JMSRuntime/JMSServers/{}/destinations/{}/moveJMSMessages",
        physical_server, jms_server, full_name
    );

    tracing::info!("[weblogic-monitor] move_jms_messages: {} -> {} ({} messaggi)", queue_name, target_destination, message_ids.len());

    let response = weblogic_post(
        &host,
        &user,
        &password,
        &move_path,
        Some(serde_json::json!({
            "messageIDs": message_ids,
            "targetDestination": target_destination
        })),
    )
    .await?;

    if !response.status().is_success() {
        let status = response.status().as_u16();
        let error_body = response.text().await.unwrap_or_default();
        tracing::error!("[weblogic-monitor] moveJMSMessages failed HTTP {}: {}", status, error_body);
        return Err(format!(
            "Impossibile spostare messaggi da {} a {}: HTTP {} - {}",
            queue_name, target_destination, status, error_body
        ));
    }

    // WebLogic restituisce solitamente { "return": "OK" } o simile
    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Errore parsing risposta moveJMSMessages: {}", e))?;

    tracing::info!("[weblogic-monitor] moveJMSMessages success: {:?}", body);
    Ok("ok".to_string())
}
```

- [ ] **Step 1.6: Register command in `main.rs`**

Add `move_jms_messages` to `tauri::generate_handler![]` in `main.rs`

- [ ] **Step 1.7: Run test to verify it passes**

```bash
cd src-tauri && cargo test test_move_jms_messages -- --nocapture
```
Expected: PASS

- [ ] **Step 1.8: Run full test suite and clippy**

```bash
cd src-tauri && cargo test && cargo clippy -- -D warnings
```
Expected: All green

- [ ] **Step 1.9: Commit**

```bash
git add src-tauri/src/commands.rs src-tauri/src/main.rs src-tauri/tests/move_messages_test.rs
git commit -m "feat(v6): add move_jms_messages Tauri command + jndi_name to JmsQueueInfo"
```

---

### Task 2: Frontend - Add message selection state and UI

**Files:**
- Modify: `web/src/components/JmsQueuesView.jsx`

**Interfaces:**
- Consumes: `invoke` from `@tauri-apps/api/core`, `queues` state (already loaded), `selectedQueue` state
- Produces: New state `selectedMessageIds`, `showMoveModal`, `moveTargetQueue`, `moveLoading`, `moveError`; UI elements for selection and modal

- [ ] **Step 2.1: Write failing component test (if test setup exists) or manual verification steps**

Since no test framework configured for frontend, define manual verification:
- [ ] Checkbox column appears in message table
- [ ] Selecting checkboxes updates "Sposta selezionati (N)" button count
- [ ] **Button "Sposta selezionati (N)" always visible but disabled when 0 selected**
- [ ] Clicking button opens modal with queue list
- [ ] Modal excludes source queue AND filters by same `jms_server`
- [ ] Selecting target + confirm calls `invoke('move_jms_messages', ...)` with `targetDestination = jndi_name`
- [ ] Success: modal closes, messages reload, selection clears
- [ ] Error: shows in modal, allows retry
- [ ] UI shows notice: "Visualizzati primi 10.000 messaggi. Per code più grandi, ripetere l'operazione."

- [ ] **Step 2.2: Add selection state and handlers in `JmsQueuesView.jsx`**

Add after line 25 (after `messages` state):

```javascript
const [selectedMessageIds, setSelectedMessageIds] = useState(new Set())
const [showMoveModal, setShowMoveModal] = useState(false)
const [moveTargetQueue, setMoveTargetQueue] = useState(null)
const [moveLoading, setMoveLoading] = useState(false)
const [moveError, setMoveError] = useState('')
```

Add handlers (after `loadMessages` function):

```javascript
const toggleMessageSelection = (messageId) => {
  setSelectedMessageIds(prev => {
    const next = new Set(prev)
    if (next.has(messageId)) {
      next.delete(messageId)
    } else {
      next.add(messageId)
    }
    return next
  })
}

const toggleSelectAll = () => {
  if (selectedMessageIds.size === messages.length) {
    setSelectedMessageIds(new Set())
  } else {
    setSelectedMessageIds(new Set(messages.map(m => m.jms_message_id)))
  }
}

const handleMoveClick = () => {
  if (selectedMessageIds.size === 0) return
  // Trova code disponibili come target (escludi coda sorgente, stesso jms_server)
  const targetQueues = queues.filter(q => 
    q.name !== selectedQueue.name && q.jms_server === selectedQueue.jms_server
  )
  if (targetQueues.length === 0) {
    alert('Nessuna coda destinazione disponibile sullo stesso JMS Server')
    return
  }
  setMoveError('')
  setShowMoveModal(true)
}

const handleMoveConfirm = async () => {
  if (!moveTargetQueue || selectedMessageIds.size === 0) return
  setMoveLoading(true)
  setMoveError('')
  try {
    await invoke('move_jms_messages', {
      host,
      user,
      password,
      physicalServer: selectedQueue.physical_server,
      jmsServer: selectedQueue.jms_server,
      fullName: selectedQueue.full_name,
      queueName: selectedQueue.name,
      targetDestination: moveTargetQueue.jndi_name,  // usa jndi_name come target
      messageIds: Array.from(selectedMessageIds),
    })
    // Successo
    setShowMoveModal(false)
    setSelectedMessageIds(new Set())
    setMoveTargetQueue(null)
    await loadMessages()  // ricarica lista messaggi
  } catch (err) {
    setMoveError(String(err))
  } finally {
    setMoveLoading(false)
  }
}

const handleMoveCancel = () => {
  setShowMoveModal(false)
  setMoveTargetQueue(null)
  setMoveError('')
}
```

- [ ] **Step 2.3: Add checkbox column and "Sposta selezionati" button in message table**

In the message detail view (inside `if (selectedQueue)` block), modify table:

```jsx
// In thead - add checkbox column
<thead>
  <tr>
    <th style={{width: '40px'}}>
      {messages.length > 0 && (
        <input
          type="checkbox"
          checked={selectedMessageIds.size === messages.length && messages.length > 0}
          indeterminate={selectedMessageIds.size > 0 && selectedMessageIds.size < messages.length}
          onChange={toggleSelectAll}
        />
      )}
    </th>
    <th>JMS Message ID</th>
    <th>Header</th>
    <th>Corpo messaggio</th>
  </tr>
</thead>

// In tbody - add checkbox per row
{messages.map((m) => (
  <tr key={m.jms_message_id}>
    <td style={{width: '40px'}}>
      <input
        type="checkbox"
        checked={selectedMessageIds.has(m.jms_message_id)}
        onChange={() => toggleMessageSelection(m.jms_message_id)}
      />
    </td>
    <td>
      <span className="message-id">{m.jms_message_id}</span>
    </td>
    // ... rest unchanged
  </tr>
))}

// After table - add move button when selection exists
// After table - add move button (always visible, disabled when 0 selected)
<div className="move-actions" style={{marginTop: '16px', display: 'flex', gap: '8px', justifyContent: 'flex-end'}}>
    <button
      className="refresh-btn"
      onClick={handleMoveClick}
      disabled={moveLoading || selectedMessageIds.size === 0}
    >
      Sposta selezionati ({selectedMessageIds.size})
    </button>
  </div>

// 10k limit notice
{messages.length >= 10000 && (
  <p style={{marginTop: '12px', padding: '8px', background: '#fef3c7', border: '1px solid #fcd34d', borderRadius: '4px', fontSize: '0.875rem', color: '#92400e'}}>
    ⚠ Visualizzati primi 10.000 messaggi. Per code più grandi, ripetere l'operazione.
  </p>
)}
```

- [ ] **Step 2.4: Add Move Modal component (inside JmsQueuesView or separate)**

Add before return statement (after handlers):

```jsx
// Move Modal
const MoveModal = ({ isOpen, onClose, onConfirm, queues, sourceQueue, selectedQueue, moveTargetQueue, setMoveTargetQueue, moveLoading, moveError }) => {
  if (!isOpen) return null

  // Filtra per stesso jms_server ed escludi sorgente
  const targetQueues = queues.filter(q => 
    q.name !== sourceQueue.name && q.jms_server === sourceQueue.jms_server
  )

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal" onClick={e => e.stopPropagation()}>
        <div className="modal-header">
          <h3>Sposta {selectedMessageIds.size} messaggio/i</h3>
          <button className="modal-close" onClick={onClose}>×</button>
        </div>
        <div className="modal-body">
          <p>Da: <strong>{sourceQueue.name}</strong> su <strong>{sourceQueue.server}</strong></p>
          <p>A: </p>
          <select
            value={moveTargetQueue?.jndi_name || ''}
            onChange={e => {
              const found = targetQueues.find(q => q.jndi_name === e.target.value)
              setMoveTargetQueue(found || null)
            }}
            disabled={moveLoading}
            style={{width: '100%', padding: '8px', marginBottom: '12px'}}
          >
            <option value="">-- Seleziona coda destinazione --</option>
            {targetQueues.map(q => (
              <option key={q.jndi_name} value={q.jndi_name}>
                {q.name} (su {q.server}) - {q.messages_count} msg
              </option>
            ))}
          </select>
          {moveError && <div className="error" style={{marginBottom: '12px'}}>{moveError}</div>}
        </div>
        <div className="modal-footer" style={{display: 'flex', justifyContent: 'flex-end', gap: '8px'}}>
          <button className="refresh-btn" onClick={onClose} disabled={moveLoading}>Annulla</button>
          <button className="refresh-btn primary" onClick={onConfirm} disabled={moveLoading || !moveTargetQueue}>
            {moveLoading ? 'Spostamento...' : 'Conferma spostamento'}
          </button>
        </div>
      </div>
    </div>
  )
}
```

- [ ] **Step 2.5: Include Modal in JSX return (inside selectedQueue view)**

Add after the table/div in the `if (selectedQueue)` block:

```jsx
<MoveModal
  isOpen={showMoveModal}
  onClose={handleMoveCancel}
  onConfirm={handleMoveConfirm}
  queues={queues}
  sourceQueue={selectedQueue}
  selectedQueue={selectedQueue}
  moveTargetQueue={moveTargetQueue}
  setMoveTargetQueue={setMoveTargetQueue}
  moveLoading={moveLoading}
  moveError={moveError}
/>
```

- [ ] **Step 2.6: Add modal CSS to `App.css` or component styles**

Add to `web/src/App.css`:

```css
/* Modal styles */
.modal-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.5);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
  animation: fadeIn 0.2s ease;
}

.modal {
  background: white;
  border-radius: 8px;
  padding: 24px;
  min-width: 400px;
  max-width: 90vw;
  box-shadow: 0 20px 25px -5px rgba(0, 0, 0, 0.1), 0 10px 10px -5px rgba(0, 0, 0, 0.04);
  animation: slideUp 0.2s ease;
}

.modal-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16px;
}

.modal-header h3 {
  margin: 0;
  font-size: 1.125rem;
}

.modal-close {
  background: none;
  border: none;
  font-size: 1.5rem;
  cursor: pointer;
  color: #6b7280;
  padding: 0 8px;
}

.modal-close:hover {
  color: #111827;
}

.modal-footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 16px;
  padding-top: 16px;
  border-top: 1px solid #e5e7eb;
}

.refresh-btn.primary {
  background: #3b82f6;
  color: white;
}

.refresh-btn.primary:hover:not(:disabled) {
  background: #2563eb;
}

.refresh-btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

@keyframes fadeIn {
  from { opacity: 0; }
  to { opacity: 1; }
}

@keyframes slideUp {
  from { opacity: 0; transform: translateY(10px); }
  to { opacity: 1; transform: translateY(0); }
}

/* Move actions */
.move-actions {
  display: flex;
  justify-content: flex-end;
  margin-top: 16px;
}
```

- [ ] **Step 2.7: Manual verification**

```bash
cd web && npm run dev
# Apri app, login, vai su Code JMS, seleziona coda con messaggi
# Verifica: checkbox colonna, selezione multipla, bottone "Sposta selezionati"
# Apri modal, seleziona target, conferma → verifica chiamata backend
```

- [ ] **Step 2.8: Run build verification**

```bash
cd web && npm run build
```
Expected: PASS

- [ ] **Step 2.9: Commit**

```bash
git add web/src/components/JmsQueuesView.jsx web/src/App.css
git commit -m "feat(v6): add move messages UI in JmsQueuesView"
```

---

### Task 3: End-to-End Verification & Polish

**Files:**
- Test: Manual E2E test
- Verify: `cargo clippy`, `vite build`, `cargo tauri build` (if possible)

**Interfaces:**
- Consumes: Completed Task 1 & 2
- Produces: Verified working feature

- [ ] **Step 3.1: Backend verification**

```bash
cd src-tauri && cargo clippy -- -D warnings && cargo test
```
Expected: All green

- [ ] **Step 3.2: Frontend verification**

```bash
cd web && npm run build && npm run lint 2>/dev/null || true
```
Expected: Build PASS

- [ ] **Step 3.3: Integration test (manual)**

1. Avvia `./dev.sh`
2. Login WebLogic
3. Vai su "Code JMS"
4. Clicca su una coda con messaggi
5. Seleziona 1+ messaggi (checkbox)
6. Clicca "Sposta selezionati (N)"
7. Scegli coda destinazione diversa dalla sorgente
8. Conferma → verifica messaggio "ok" e ricarica lista
9. Verifica messaggi spostati (coda sorgente diminuita, destinazione aumentata - se visibile)

- [ ] **Step 3.4: Edge case tests**

- [ ] Sposta 0 messaggi → bottone disabilitato/nascosto
- [ ] Seleziona tutte → checkbox header funziona
- [ ] Target = source → escluso dalla lista (già filtrato)
- [ ] Credenziali scadute → errore "Credenziali non valide"
- [ ] Target destination inesistente → errore WebLogic gestito
- [ ] Network error → errore connessione gestito

- [ ] **Step 3.5: Final commit**

```bash
git add -A
git commit -m "chore(v6): final polish and verification"
```

---

## Self-Review Checklist

- [ ] **Spec coverage**: Tutte le requirement del design implementate?
  - [x] Backend command `move_jms_messages` con parametri corretti
  - [x] Chiamata REST `moveJMSMessages` con body corretto
  - [x] Frontend: selezione multipla checkbox
  - [x] Frontend: bottone "Sposta selezionati" **sempre visibile, disabilitato se 0 selezionati**
  - [x] Frontend: modal target queue con lista code **filtrate per stesso `jms_server`**
  - [x] Frontend: gestione loading/error/success
  - [x] Esclusione coda sorgente da target
  - [x] `JmsQueueInfo.jndi_name` aggiunto e usato come `targetDestination`
  - [x] UI notice limite 10k messaggi

- [ ] **Type consistency**: Tipi match tra frontend/backend?
  - `messageIds: Vec<String>` ↔ `Array.from(selectedMessageIds)` ✓
  - `targetDestination: String` ↔ `moveTargetQueue.jndi_name` ✓
  - Parametri source queue identici a `get_jms_messages` ✓

- [ ] **Review Focus tests**: Ogni focus ha test?
  - Target destination format → test manuale E2E con JNDI name (jndi_name)
  - Message IDs compatibility → test manuale E2E
  - Cross-JMS-server → frontend filtra per stesso `jms_server`
  - Empty selection → UI bottone disabilitato (non nascosto) se size=0; backend valida
  - Large sets → limitato a messaggi visibili (10000 max); notice in UI

- [ ] **Proportion**: Piano proporzionato alla feature? Sì, 3 task ben definiti

---

## Execution Handoff

**Plan complete and saved to `docs/superpowers/plans/2024-12-08-move-messages-plan.md`. Please review the plan. Which execution approach would you prefer?**

- **Subagent-driven** - A fresh subagent implements each task and a fresh reviewer checks it before the next one starts, then a whole-branch review at the end. Most thorough; costs a fresh context per task and per review.
- **Native** - I implement every task myself in this session, the way this harness runs work, then one fresh reviewer on the most capable model checks the whole branch. Cheapest and fastest; no independent review until the end. Runs well with a mid-tier session model, since the plan carries the design.

**For this plan I recommend Native, because the tasks are tightly coupled (backend command must exist before frontend can call it) and there are only 3 tasks with clear interfaces. Does the plan capture what you want, and which approach should we use?**