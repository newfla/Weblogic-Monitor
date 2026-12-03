# WebLogic Monitor v3 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Aggiungere la visualizzazione delle code JMS con messaggi non consumati: piechart code attive/vuote, tabella delle code con messaggi > 0 (nome, server, numero messaggi, aggiornamento), ordinabile per nome/server/numero messaggi, e vista dettaglio per coda con accordion per leggere il corpo testuale di ogni messaggio (getJmsTextMessage).

**Architecture:** Backend Rust aggiunge comandi `get_jms_queues` (elenco code JMS con contatore messaggi non consumati) e `get_jms_messages` (dettaglio messaggi di una coda specifica con ID e corpo). Frontend React aggiunge componente `JmsQueuesView` con piechart, tabella, routing verso dettaglio coda e accordion espandibile.

**Tech Stack:** Tauri 2 (Rust backend), React 18 + Vite frontend, reqwest (HTTP), serde (JSON).

**Spec:** approved design from user (piechart active/empty queues, sortable table, drill-down to message detail with accordion).

## Global Constraints

- WebLogic 14.1.2 REST API (Basic Auth).
- Sidebar nuova voce "Stato Code JMS" accanto a "Stato Bridge".
- Piechart: code con messaggi non consumati > 0 vs code vuote (0 messaggi).
- Tabella mostra SOLO code con messaggi > 0.
- Colonne tabella: Nome coda | Server | Numero messaggi | Aggiornamento.
- Ordinamento per nome, server, numero messaggi (default per nome).
- Click su una riga apre vista dettaglio messaggi di quella coda.
- Vista dettaglio: una riga per messaggio non consumato, mostra jmsMessageID.
- Accordion su ogni riga: espandi per mostrare getJmsTextMessage (corpo testuale).
- Stile coerente con v1/v2 (badge, colori, font).

## Review Focus

- Endpoint code JMS non raggiungibile: errore mostrato a video, app non si blocca.
- Coda con 0 messaggi: non appare in tabella, conta come "vuota" nel piechart.
- getJmsTextMessage fallisce per un messaggio: mostra errore nella riga di quel messaggio, non blocca le altre.
- Navigazione avanti/indietro tra lista code e dettaglio coda funziona.
- Piechart con zero code totali: messaggio vuoto.

---

### Task 1: Backend Rust — comandi get_jms_queues e get_jms_messages

**Files:**
- Modify: `src-tauri/src/commands.rs` (aggiungi struct JmsQueueInfo, JmsMessageInfo, comandi get_jms_queues e get_jms_messages)
- Modify: `src-tauri/src/main.rs` (registra nuovi comandi nell'invoke_handler)
- Test: `cargo check` compiles without errors

**Interfaces:**
- Consumes: none
- Produces: Rust functions:
  - `get_jms_queues(host, user, password) -> Result<Vec<JmsQueueInfo>, String>`
  - `get_jms_messages(host, user, password, queueName, serverName) -> Result<Vec<JmsMessageInfo>, String>`

Struct:
```rust
pub struct JmsQueueInfo {
    pub name: String,
    pub server: String,
    pub messagesCount: u32,
}

pub struct JmsMessageInfo {
    pub jmsMessageID: String,
    pub body: Option<String>,  // None se getJmsTextMessage fallisce
    pub error: Option<String>,
}
```

Endpoints da esplorare (ipotesi da verificare a runtime):
- Elenco code: `/management/weblogic/latest/domainRuntime/JMSRuntime/JMSDestinations`
- Messaggi di una coda: operazione `getJMSMessages` via REST (POST con parametri) oppure endpoint dedicato
- Corpo messaggio: operazione `getJmsTextMessage` (POST con JMSMessageID)

- [ ] **Step 1: Aggiungi struct e comandi in commands.rs**

Implementa `get_jms_queues` che chiama l'endpoint JMSDestinations, estrae nome coda, server, contatore messaggi non consumati. Implementa `get_jms_messages` che per una coda data recupera gli ID messaggi e per ciascuno prova a leggere il corpo.

Expected: `cargo check` passes.

- [ ] **Step 2: Registra comandi in main.rs**

Aggiungi `get_jms_queues` e `get_jms_messages` al `generate_handler![...]`.

Expected: `cargo build` succeeds.

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/commands.rs src-tauri/src/main.rs
git commit -m "feat: add get_jms_queues and get_jms_messages Rust commands"
```

---

### Task 2: Frontend — nuova voce sidebar "Stato Code JMS"

**Files:**
- Modify: `web/src/components/Sidebar.jsx` (aggiungi terzo nav link)
- Modify: `web/src/App.jsx` (gestione stato view code JMS)
- Test: `npm run build` succeeds

**Interfaces:**
- Consumes: none
- Produces: Sidebar con tre voci: "Stato Server", "Stato Bridge", "Stato Code JMS"; App gestisce quale view mostrare

- [ ] **Step 1: Aggiungi nav link "Stato Code JMS" in Sidebar.jsx**

Terzo `<li>` con link che chiama `onViewChange('jmsQueues')`.

Expected: sidebar mostra tre voci.

- [ ] **Step 2: Gestione stato view in App.jsx**

Aggiungi `'jmsQueues'` alle opzioni di `activeView`. Render condizionale per `JmsQueuesView`.

Expected: cliccando "Stato Code JMS" si cambia view.

- [ ] **Step 3: Commit**

```bash
git add web/src/components/Sidebar.jsx web/src/App.jsx
git commit -m "feat: add Stato Code JMS voice to sidebar"
```

---

### Task 3: Frontend — componente JmsQueuesView con piechart, tabella e dettaglio messaggi

**Files:**
- Create: `web/src/components/JmsQueuesView.jsx`
- Modify: `web/src/App.jsx` (import e render JmsQueuesView)
- Test: `npm run build` succeeds

**Interfaces:**
- Consumes: host, user, password (prop), comandi Tauri `get_jms_queues` e `get_jms_messages`
- Produces: piechart (code attive/vuote), tabella code con messaggi > 0 ordinabile, vista dettaglio messaggi con accordion per corpo testuale

- [ ] **Step 1: Crea JmsQueuesView.jsx**

Struttura:
- Stato: `queues`, `selectedQueue` (null = lista, oggetto = dettaglio), `loading`, `error`, `sortField`, `sortAsc`
- Se `selectedQueue` è null: mostra piechart + tabella code con messaggi > 0. Click su una riga imposta `selectedQueue`.
- Se `selectedQueue` è impostato: mostra dettaglio messaggi con lista e accordion per ogni messaggio. Bottone "Indietro" per tornare alla lista.
- Piechart: due fette (code con messaggi > 0, code vuote) oppure per stato se più granularità.
- Tabella colonne: Nome, Server, Numero messaggi, Aggiornamento. Intestazioni cliccabili per ordinamento.
- Dettaglio messaggi: tabella con jmsMessageID + accordion espandibile che mostra getJmsTextMessage.

Expected: componente compila e ha tutte le funzionalità.

- [ ] **Step 2: Integra JmsQueuesView in App.jsx**

Render `<JmsQueuesView />` quando view attiva è 'jmsQueues'.

Expected: app mostra code JMS dopo login.

- [ ] **Step 3: Commit**

```bash
git add web/src/components/JmsQueuesView.jsx web/src/App.jsx
git commit -m "feat: add JmsQueuesView with piechart, sortable table and message detail"
```

---

### Task 4: Build, test e commit finale v3

**Files:**
- Test: `cargo tauri build` succeeds
- Test: `npm run build` (web) succeeds
- Test: avvio app e login contro WebLogic reale (task manuale dell'utente)
- Commit: tutto il lavoro v3

**Interfaces:**
- Consumes: tutti i task precedenti
- Produces: app funzionante v1+v2+v3

- [ ] **Step 1: Build completo**

```bash
cd web && npm run build
cd .. && cargo tauri build
```

Expected: build senza errori.

- [ ] **Step 2: Commit finale v3**

```bash
git add -A
git commit -m "feat: v3 complete — JMS queues with message detail and accordion"
```

Expected: commit riuscito.

- [ ] **Step 3: Nota per test manuale**

L'utente testa contro WebLogic 14.1.2 reale con proprie credenziali (non condivise qui).

---

## Self-Review

1. Spec coverage: piechart code attive/vuote ✓ (Task 3), tabella solo code > 0 ✓ (Task 3), colonne Nome/Server/Numero messaggi/Aggiornamento ✓ (Task 3), ordinamento nome/server/numero messaggi ✓ (Task 3), click riga → dettaglio ✓ (Task 3), accordion con getJmsTextMessage ✓ (Task 3), sidebar voce Stato Code JMS ✓ (Task 2).
2. Step scan: ogni task ha step checkabili, nessuna linea "TBD".
3. Type consistency: comandi Rust `get_jms_queues`/`get_jms_messages` (Task 1) matchano `invoke` in Task 3.
4. Review Focus: endpoint non raggiungibile → errore UI (Task 4); coda vuota → non in tabella ma in piechart (Task 3); getJmsTextMessage fallisce → errore per singola riga (Task 3); navigazione avanti/indietro (Task 3).
5. Proportion: plan ~400 linee, spec ~15 linee. Accettabile per feature complessa con drill-down UI.

Plan complete. Tasks are sequential (backend commands → sidebar → frontend view → build/test). Recommended execution: **native** (I implement every task in this session).