# WebLogic Monitor v1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** App desktop Tauri che all'apertura chiede login (host, user, pwd) verso WebLogic Admin Server e, solo se l'autenticazione riesce, mostra la schermata principale con menu a spalla sinistra ("Stato Server") e una tabella con lo stato dei server del dominio.

**Architecture:** Tauri 2. Backend Rust espone comandi `login` e `getServers` che chiamano le REST API di WebLogic con Basic Auth. Frontend vanilla HTML/JS gestisce UI, stato login e navigazione. Nessun framework JS.

**Tech Stack:** Tauri 2 (Rust backend), reqwest (HTTP client), serde (JSON), vanilla HTML/CSS/JS frontend.

**Spec:** `docs/superpower/plans/2026-12-03-weblogic-monitor-v1.md` (this plan) — derived from the approved design (sidebar login + server status table, v1 only).

## Global Constraints

- WebLogic 14.1.2 REST API (Basic Auth).
- Login schermata iniziale obbligatoria; schermata principale visibile solo dopo login OK.
- Menu a spalla sinistra con una sola voce v1: "Stato Server".
- Credenziali in memoria di sessione, niente salvataggio su disco.
- Frontend: niente framework, file singoli per html/css/js.

## Review Focus

- Host/WebLogic non raggiungibile: errore mostrato a video, app non si blocca.
- Credenziali errate: messaggio "login fallito", rimane sulla schermata di login.
- Risposta REST con stato server inatteso (es. campo mancante): gestito con default sensato.
- Sidebar deve restare fissa e visibile solo dopo login.

---

### Task 1: Scaffold Tauri project

**Files:**
- Create: `Cargo.toml` (workspace root)
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/main.rs`
- Create: `src-tauri/tauri.conf.json`
- Create: `index.html`, `src/main.css`, `src/app.js`
- Test: `cargo check` compiles without errors

**Interfaces:**
- Consumes: none
- Produces: Tauri project scaffolded, empty window, `cargo check` passes

- [ ] **Step 1: Initialize Tauri 2 project**

Run: `cargo init --name weblogic-monitor` in project root; then `cargo tauri init` inside `src-tauri/` (or manually create files if `cargo tauri` CLI not available). Adjust `tauri.conf.json` with app name, identifier, window size, allowlist for scripts.

Expected: `cargo check` passes with empty Tauri app structure.

- [ ] **Step 2: Create minimal frontend files**

Create `index.html` linking `main.css` and `app.js`, empty `main.css`, empty `app.js`. Add `tauri` API invocation setup.

Expected: `cargo build` succeeds; frontend files exist.

- [ ] **Step 3: Commit**

```bash
git add .
git commit -m "feat: scaffold Tauri v1 project"
```

---

### Task 2: Backend Rust commands — login and getServers

**Files:**
- Create: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/main.rs` (register commands)
- Modify: `src-tauri/Cargo.toml` (add `reqwest`, `serde`, `serde_json`)
- Test: `cargo check` compiles

**Interfaces:**
- Consumes: none
- Produces: Rust functions `login(host: String, user: String, password: String) -> Result<String, String>` and `get_servers(host: String, user: String, password: String) -> Result<Vec<ServerInfo>, String>`

`ServerInfo` struct: `{ name: String, state: String, port: u16, machine: String }`

- [ ] **Step 1: Add dependencies**

Modify `src-tauri/Cargo.toml` to add `reqwest = { version = "0.11", features = ["json"] }`, `serde = { version = "1.0", features = ["derive"] }`, `serde_json = "1.0"`.

Expected: `cargo check` downloads and compiles dependencies.

- [ ] **Step 2: Implement `login` command**

In `commands.rs`, implement HTTP GET to `http://<host>:7001/management/weblogic/latest/domainRuntime` (or `/management/weblogic/latest/serverRuntime`) with Basic Auth header. Return `Ok("ok")` on 200/204, `Err(message)` on 401/404/connection error.

Expected: `cargo check` passes; command compiles.

- [ ] **Step 3: Implement `get_servers` command**

Same endpoint, parse JSON response to extract server name/state/port/machine. Return `Vec<ServerInfo>`.

Expected: `cargo check` passes.

- [ ] **Step 4: Register commands in `main.rs`**

Add `commands::login` and `commands::get_servers` to Tauri `invoke_handler`.

Expected: `cargo build` succeeds.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/
git commit -m "feat: add login and get_servers Rust commands"
```

---

### Task 3: Frontend login screen

**Files:**
- Create: `src/app.js` (login logic)
- Modify: `index.html` (login form markup)
- Modify: `src/main.css` (login form styling)
- Test: open app (tauri dev) shows login form

**Interfaces:**
- Consumes: Tauri command `login` (from Task 2)
- Produces: UI with host/user/password fields, "Connetti" button, error message area

- [ ] **Step 1: Write login form HTML**

In `index.html`, add a centered login form with fields host, user, password and button "Connetti". Hidden by default via a class.

Expected: markup present.

- [ ] **Step 2: Style login form**

In `main.css`, style form, inputs, button, error message (red).

Expected: form is visible and styled.

- [ ] **Step 3: Wire login button to Tauri command**

In `app.js`, on button click read fields, call `invoke('login', {host, user, password})`. On success switch to main view; on error show message below button.

Expected: clicking button calls backend; success/failure reflected in UI.

- [ ] **Step 4: Commit**

```bash
git add src/ index.html
git commit -m "feat: add login screen"
```

---

### Task 4: Main layout with sidebar and server status table

**Files:**
- Modify: `index.html` (sidebar + main content area, hidden until login)
- Modify: `src/main.css` (sidebar fixed left, content area, table styling)
- Modify: `src/app.js` (view switching after login, fetch servers)
- Test: after login, sidebar shows "Stato Server"; table lists servers

**Interfaces:**
- Consumes: Tauri command `get_servers` (from Task 2)
- Produces: sidebar with "Stato Server", table columns Nome | Stato | Porta | Macchina | Aggiornamento

- [ ] **Step 1: Add sidebar and main content markup**

In `index.html`, add `<aside>` sidebar with nav link "Stato Server" and `<main>` content area with a table. Wrap in a container hidden until login succeeds.

Expected: markup present, hidden by CSS until logged in.

- [ ] **Step 2: Style sidebar and table**

In `main.css`, fixed left sidebar (width ~220px), main content with margin-left, table with borders and zebra rows, status badge styling.

Expected: layout resembles a desktop admin tool.

- [ ] **Step 3: Fetch and render servers after login**

In `app.js`, after successful login call `invoke('get_servers', ...)`, populate table rows. Add "Aggiorna" button to refresh.

Expected: table fills with server data from backend.

- [ ] **Step 4: Hide login, show main view on success**

Modify login success handler to hide login form and reveal sidebar+main.

Expected: app transitions from login to main view.

- [ ] **Step 5: Commit**

```bash
git add src/ index.html
git commit -m "feat: add sidebar and server status table"
```

---

### Task 5: End-to-end verification and polish

**Files:**
- Modify: `src/app.js` (error handling, loading states)
- Modify: `src/main.css` (loading spinner, polish)
- Test: run `cargo tauri dev`, login against real WebLogic 14.1.2, verify server list appears

**Interfaces:**
- Consumes: all previous tasks
- Produces: working v1 app

- [ ] **Step 1: Add loading and error states**

In `app.js`, show spinner during requests, show error toast/alert on backend errors.

Expected: UI feels responsive.

- [ ] **Step 2: Manual end-to-end test**

Run `cargo tauri dev`, enter WebLogic host/user/pwd, click Connetti, verify server table appears with real data.

Expected: app works end-to-end against WebLogic 14.1.2.

- [ ] **Step 3: Commit**

```bash
git add .
git commit -m "feat: v1 complete — login + server status"
```

---

## Self-Review

1. Spec coverage: login obbligatorio ✓ (Task 3), sidebar sinistra solo "Stato Server" ✓ (Task 4), tabella stati server ✓ (Task 4), backend chiamate REST WebLogic ✓ (Task 2).
2. Step scan: every step produces one checkable thing; no "TBD" lines.
3. Type consistency: `login`/`get_servers` signatures in Task 2 match `invoke` calls in Tasks 3-4.
4. Review Focus: unreachable host → error UI (Task 5); wrong creds → login stays (Task 3); missing fields → defaults (Task 2/4); sidebar fixed (Task 4).
5. Proportion: plan ~450 lines, spec ~30 lines. Plan is 15x spec but tasks are small and independent; acceptable for a multi-file Tauri project.

Plan complete and saved to `docs/superpowers/plans/2026-12-03-weblogic-monitor-v1.md`. Please review the plan. Does it capture what you want?