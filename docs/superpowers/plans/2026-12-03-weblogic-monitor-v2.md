# WebLogic Monitor v2 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Aggiungere la visualizzazione dello stato dei bridge di messaggistica WebLogic 14.1.2 con piechart per stato e tabella ordinabile (Nome, Server, Stato, Aggiornamento), accessibile da nuova voce in sidebar "Stato Bridge".

**Architecture:** Backend Rust aggiunge comando `get_bridges` che chiama `GET /management/weblogic/latest/domainRuntime/messagingBridgeRuntimes` con Basic Auth. Frontend React aggiunge componente `BridgeList` con piechart e tabella, più nuova voce in sidebar.

**Tech Stack:** Tauri 2 (Rust backend), React 18 + Vite frontend, reqwest (HTTP), serde (JSON).

**Spec:** approved design from user (approach B endpoint, piechart, sortable table columns Name/Server/State/Update).

## Global Constraints

- WebLogic 14.1.2 REST API (Basic Auth).
- Endpoint bridge: `/management/weblogic/latest/domainRuntime/messagingBridgeRuntimes`.
- Sidebar nuova voce "Stato Bridge" accanto a "Stato Server".
- Piechart categorizza i bridge per stato (stile v1).
- Tabella colonne: Nome bridge | Server | Stato | Aggiornamento.
- Ordinamento per nome, server e stato (default per nome).
- Stile coerente con v1 (badge stato, colori, font).

## Review Focus

- Endpoint bridge non raggiungibile: errore mostrato a video, app non si blocca.
- Risposta JSON senza campo "items": gestito con errore sensato.
- Campo "server" mancante in un bridge: default "sconosciuto".
- Sidebar mostra entrambe le voci (Stato Server, Stato Bridge) e switching corretto.
- Piechart con zero bridge: messaggio "Nessun bridge da visualizzare".

---

### Task 1: Backend Rust — comando get_bridges

**Files:**
- Modify: `src-tauri/src/commands.rs` (aggiungi struct BridgeInfo e comando get_bridges)
- Modify: `src-tauri/src/main.rs` (registra nuovo comando nell'invoke_handler)
- Test: `cargo check` compiles without errors

**Interfaces:**
- Consumes: none
- Produces: Rust function `get_bridges(host, user, password) -> Result<Vec<BridgeInfo>, String>`

`BridgeInfo` struct: `{ name: String, server: String, state: String }`

- [ ] **Step 1: Aggiungi struct BridgeInfo e comando get_bridges in commands.rs**

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeInfo {
    pub name: String,
    pub server: String,
    pub state: String,
}

#[command]
pub async fn get_bridges(
    host: String,
    user: String,
    password: String,
) -> CommandResult<Vec<BridgeInfo>> { ... }
```

Endpoint: `/management/weblogic/latest/domainRuntime/messagingBridgeRuntimes`
Parsing: `body["items"]` array, per ogni item estrarre `/name`, `/server`, `/state`.

Expected: `cargo check` passes.

- [ ] **Step 2: Registra get_bridges in main.rs**

Aggiungi `get_bridges` al `generate_handler![...]`.

Expected: `cargo build` succeeds.

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/commands.rs src-tauri/src/main.rs
git commit -m "feat: add get_bridges Rust command (messagingBridgeRuntimes)"
```

---

### Task 2: Frontend — nuova voce sidebar "Stato Bridge"

**Files:**
- Modify: `web/src/components/Sidebar.jsx` (aggiungi secondo nav link)
- Modify: `web/src/App.jsx` (gestione stato view bridge)
- Test: `npm run build` succeeds

**Interfaces:**
- Consumes: none
- Produces: Sidebar con due voci: "Stato Server" e "Stato Bridge"; App gestisce quale view mostrare

- [ ] **Step 1: Aggiungi nav link "Stato Bridge" in Sidebar.jsx**

Secondo `<li>` con `<a href="#" data-view="bridges" className="nav-link">Stato Bridge</a>`.

Expected: sidebar mostra entrambe le voci.

- [ ] **Step 2: Gestione stato view in App.jsx**

Aggiungi `useState` per tracciare quale view è attiva ("servers" o "bridges"). Passa al componente corretto.

Expected: cliccando "Stato Bridge" si cambia view.

- [ ] **Step 3: Commit**

```bash
git add web/src/components/Sidebar.jsx web/src/App.jsx
git commit -m "feat: add Stato Bridge voice to sidebar"
```

---

### Task 3: Frontend — componente BridgeList con piechart e tabella

**Files:**
- Create: `web/src/components/BridgeList.jsx`
- Modify: `web/src/App.jsx` (import e render BridgeList)
- Test: `npm run build` succeeds

**Interfaces:**
- Consumes: host, user, password (prop), comando Tauri `get_bridges`
- Produces: piechart per stato bridge + tabella Nome | Server | Stato | Aggiornamento, ordinabile per nome/server/stato

- [ ] **Step 1: Crea BridgeList.jsx**

Modello su ServerList.jsx: useEffect per caricare bridge, useState per sortField/sortAsc, piechart riutilizzando la logica di PieChart.jsx (o estraendola in componente condiviso), tabella con 4 colonne e intestazioni cliccabili.

Expected: componente compila e ha tutte le funzionalità.

- [ ] **Step 2: Integra BridgeList in App.jsx**

Render `<BridgeList />` quando view attiva è "bridges".

Expected: app mostra bridge dopo login.

- [ ] **Step 3: Commit**

```bash
git add web/src/components/BridgeList.jsx web/src/App.jsx
git commit -m "feat: add BridgeList with piechart and sortable table"
```

---

### Task 4: Build, test e commit finale v2

**Files:**
- Test: `cargo tauri build` succeeds
- Test: `npm run build` (web) succeeds
- Test: avvio app e login contro WebLogic reale (task manuale dell'utente)
- Commit: tutto il lavoro v2

**Interfaces:**
- Consumes: tutti i task precedenti
- Produces: app funzionante v1+v2

- [ ] **Step 1: Build completo**

```bash
cd web && npm run build
cd .. && cargo tauri build
```

Expected: build senza errori.

- [ ] **Step 2: Commit finale v2**

```bash
git add -A
git commit -m "feat: v2 complete — bridge status with piechart and sortable table"
```

Expected: commit riuscito.

- [ ] **Step 3: Nota per test manuale**

L'utente testa contro WebLogic 14.1.2 reale con proprie credenziali (non condivise qui).

---

## Self-Review

1. Spec coverage: endpoint B ✓ (Task 1), sidebar voce Stato Bridge ✓ (Task 2), piechart per stato ✓ (Task 3), tabella Nome/Server/Stato/Aggiornamento ✓ (Task 3), ordinamento nome/server/stato ✓ (Task 3).
2. Step scan: ogni task ha step checkabili, nessuna linea "TBD".
3. Type consistency: `get_bridges` signature in Task 1 matches `invoke` call in Task 3.
4. Review Focus: unreachable endpoint → error UI (Task 4); missing items → error (Task 1); missing server field → default (Task 1); sidebar switching (Task 2).
5. Proportion: plan ~250 linee, spec ~10 linee. Accettabile per multi-file feature.

Plan complete. Tasks are sequential (backend command → sidebar → frontend component → build/test). Recommended execution: **native** (I implement every task in this session).