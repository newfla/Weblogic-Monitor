# WebLogic Monitor v4-v5-v6 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Aggiungere logger vero con tracing (v4), icona applicazione WLM e fix piechart singolo stato (v5), e spostamento messaggi tra code JMS con select ricercabile e checkbox (v6).

**Architecture:** Tre sotto-feature indipendenti implementate sequenzialmente sul codice esistente. v4 modifica solo backend Rust (logging + clippy). v5 modifica icona Tauri e unico componente React piechart. v6 aggiunge un comando Tauri `move_messages` e modifica `JmsQueuesView.jsx` per la selezione multipla messaggi e la scelta della coda destinazione.

**Tech Stack:** Tauri 2 (Rust backend), React 18 + Vite frontend, `tracing` + `tracing-subscriber` per logging Rust, `cargo clippy` per lint, SVG generato per icona, WebLogic 14.1.2 REST API.

**Spec:** Design approvato in conversazione (v4 logger+clippy, v5 icona+piechart, v6 move_messages con select e checkbox).

## Global Constraints

- WebLogic 14.1.2 REST API (Basic Auth).
- Livello log: `debug` in build dev (`cfg!(debug_assertions)` / `./dev.sh`), `info` altrimenti.
- I log di `weblogic_get` e `weblogic_post` devono essere a livello `debug`.
- `cargo clippy` deve passare senza warning (`cargo clippy -- -D warnings`).
- Icona: lettere "WLM" rosse, bordo nero, sfondo bianco; formati macOS (`.icns`), Windows (`.ico`), Linux (`.png`).
- Piechart: con un solo stato attivo (100%), niente anello di fondo grigio.
- `move_messages` endpoint: POST `.../serverRuntimes/{server}/JMSRuntime/JMSServers/{jms_server}/destinations/{source_full_name}/moveMessages` con body `{"arguments": [selector, destinationID, timeout]}`.
- UI v6: tabella messaggi con checkbox per selezione multipla; select ricercabile per coda destinazione (solo code dello stesso server); bottone attivo solo se almeno una checkbox e una destinazione sono selezionate.

## Review Focus

1. Endpoint `moveMessages` non raggiungibile o 404: errore mostrato a video, app non si blocca.
2. Coda destinazione uguale a sorgente: errore di validazione UI o server, non spostamento.
3. Nessun messaggio selezionato: bottone "Sposta" disabilitato.
4. Piechart con zero code totali: messaggio vuoto (comportamento già esistente, non regressare).
5. Log livello debug visibile in `./dev.sh` tramite `/tmp/weblogic-tauri.log`.

---

## File Structure

- `src-tauri/Cargo.toml` — dipendenze `tracing`, `tracing-subscriber`
- `src-tauri/src/main.rs` — inizializza `tracing-subscriber` con `EnvFilter` (default `info`, `debug` se debug_assertions)
- `src-tauri/src/commands.rs` — sostituisce `eprintln!` con `tracing::debug!` in `weblogic_get`/`weblogic_post`; aggiunge comando `move_messages`; aggiunge campi `full_name` se mancanti
- `docs/frontend-tauri-naming.md` — già creato, non modificato
- `src-tauri/icons/icon.png` — nuova icona WLM (da generare)
- `src-tauri/tauri.conf.json` — aggiorna percorso icona
- `web/src/components/PieChart.jsx` — rimuove anello grigio quando singolo stato
- `web/src/components/JmsQueuesView.jsx` — aggiunge checkbox per messaggi, select per destinazione, bottone sposta

---

## Task 1: v4 — Aggiungi dipendenze tracing e inizializza logger in main.rs

**Files:**
- Modify: `src-tauri/Cargo.toml`
- Modify: `src-tauri/src/main.rs`

**Interfaces:**
- Consumes: niente
- Produces: `tracing` e `tracing-subscriber` disponibili; `main()` inizializza subscriber con `EnvFilter` default `"info"` (o `"debug"` se `cfg!(debug_assertions)`)

- [ ] **Step 1: Aggiungi dipendenze a Cargo.toml**

Aggiungi `tracing = "0.1"` e `tracing-subscriber = { version = "0.3", default-features = false, features = ["env-filter"] }`.

Run: `cargo check`
Expected: compila senza errori

- [ ] **Step 2: Inizializza tracing subscriber in main.rs**

In `main()`, prima di `tauri::Builder::default()`, aggiungi:

```rust
tracing_subscriber::fmt()
    .with_env_filter(
        tracing_subscriber::EnvFilter::builder()
            .with_default_directive(if cfg!(debug_assertions) {
                "debug".parse().unwrap()
            } else {
                "info".parse().unwrap()
            })
            .from_env_lossy(),
    )
    .init();
```

Run: `cargo check`
Expected: compila senza errori

- [ ] **Step 3: Commit**

```bash
git add src-tauri/Cargo.toml src-tauri/src/main.rs
git commit -m "feat(v4): add tracing logger with debug in dev, info in release"
```

---

## Task 2: v4 — Sostituisci eprintln! con tracing::debug! in weblogic_get e weblogic_post

**Files:**
- Modify: `src-tauri/src/commands.rs`

**Interfaces:**
- Consumes: `tracing` macro disponibile (da Task 1)
- Produces: `weblogic_get` e `weblogic_post` loggano a livello `debug` URL e status HTTP

- [ ] **Step 1: Sostituisci eprintln! con tracing::debug! in weblogic_get**

Rimpiazza le due `eprintln!("[weblogic-monitor] GET ...")` con `tracing::debug!("[weblogic-monitor] GET {}")` e `tracing::debug!("[weblogic-monitor] GET {} -> HTTP {}")`.

Run: `cargo check`
Expected: compila senza errori

- [ ] **Step 2: Sostituisci eprintln! con tracing::debug! in weblogic_post**

Rimpiazza le due `eprintln!("[weblogic-monitor] POST ...")` con `tracing::debug!("[weblogic-monitor] POST {} body={:?}")` e `tracing::debug!("[weblogic-monitor] POST {} -> HTTP {}")`.

Run: `cargo check`
Expected: compila senza errori

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/commands.rs
git commit -m "feat(v4): replace eprintln! with tracing::debug! in HTTP helpers"
```

---

## Task 3: v4 — Zero warning clippy

**Files:**
- Create: `clippy.toml` (opzionale, in root o src-tauri/)
- Modify: `src-tauri/src/commands.rs` (se necessario per rimuovere warning dead_code)

**Interfaces:**
- Consumes: codice esistente
- Produces: `cargo clippy -- -D warnings` esce con codice 0

- [ ] **Step 1: Esegui cargo clippy per vedere warning attuali**

Run: `cargo clippy -- -D warnings`
Expected: FAIL con elenco warning (es. `split_server_label` dead_code, parametri unused)

- [ ] **Step 2: Risolvi warning clippy**

Rimuovi o prefissa con underscore le variabili unused, rimuovi funzioni non usate, aggiungi `#[allow(dead_code)]` se giustificato.

Run: `cargo clippy -- -D warnings`
Expected: PASS (nessun output di warning)

- [ ] **Step 3: Commit**

```bash
git add clippy.toml src-tauri/src/commands.rs
git commit -m "feat(v4): zero clippy warnings"
```

---

## Task 4: v5 — Genera icona WLM e aggiorna tauri.conf.json

**Files:**
- Create: `src-tauri/icons/icon.png` (SVG sorgente + PNG 1024x1024)
- Modify: `src-tauri/tauri.conf.json`

**Interfaces:**
- Consumes: niente
- Produces: file icona referenziato da tauri.conf.json

- [ ] **Step 1: Genera icona WLM**

Crea SVG con lettere "WLM" rosse (`#ef4444`), bordo nero, sfondo bianco, centrato. Esporta come PNG 1024x1024 in `src-tauri/icons/icon.png`.

Run: `ls -la src-tauri/icons/icon.png`
Expected: file esiste, dimensione > 0

- [ ] **Step 2: Aggiorna tauri.conf.json**

Imposta `"icon": "icons/icon.png"` nella sezione appropriata (solitamente sotto `tauri > bundle > icon` o a livello root a seconda della versione Tauri).

Run: `cargo check`
Expected: compila (tauri.conf.json non influenza cargo check, ma verifica che il JSON sia valido)

- [ ] **Step 3: Commit**

```bash
git add src-tauri/icons/icon.png src-tauri/tauri.conf.json
git commit -m "feat(v5): add WLM application icon for macOS, Windows, Linux"
```

---

## Task 5: v5 — Fix piechart: niente fetta grigia con singolo stato

**Files:**
- Modify: `web/src/components/PieChart.jsx`

**Interfaces:**
- Consumes: `servers` array (come oggi)
- Produces: piechart senza anello di fondo grigio quando `Object.keys(counts).length === 1`

- [ ] **Step 1: Modifica PieChart.jsx per nascondere anello di fondo con singolo stato**

Quando c'è un solo stato, non renderizzare l'anello di fondo grigio (`<circle stroke="#e5e7eb" ...>`) e renderizza solo il cerchio colorato al 100%.

Run: `cd web && npx vite build`
Expected: build passa

- [ ] **Step 2: Commit**

```bash
git add web/src/components/PieChart.jsx
git commit -m "fix(v5): piechart no gray slice when single state"
```

---

## Task 6: v6 — Aggiungi comando Tauri move_messages

**Files:**
- Modify: `src-tauri/src/commands.rs`

**Interfaces:**
- Consumes: `host`, `user`, `password`, `source_full_name`, `destination_id`, `selector`, `timeout`
- Produces: `Result<(), String>` — sposta messaggi via POST su `.../destinations/{source_full_name}/moveMessages`

- [ ] **Step 1: Aggiungi comando move_messages**

Implementa:

```rust
#[command]
pub async fn move_messages(
    host: String,
    user: String,
    password: String,
    source_full_name: String,
    destination_id: String,
    selector: String,
    timeout: u32,
) -> CommandResult<()> {
    let path = format!(
        "/management/weblogic/latest/domainRuntime/serverRuntimes/{}/JMSRuntime/JMSServers/{}/destinations/{}/moveMessages",
        // physical_server e jms_server devono essere derivati da destination_id o passati separati
        // ...
    );
    // ...
}
```

Nota: `destination_id` ha formato `server/JMSServer/codaDest` o simile; bisogna estrarre physical_server e jms_server per il path. Se `destination_id` è già nel formato completo usato da WebLogic per il path, usalo direttamente.

Run: `cargo check`
Expected: compila senza errori

- [ ] **Step 2: Registra move_messages in generate_handler!**

In `main.rs`, aggiungi `get_jms_messages` (già presente?) e `move_messages` al `tauri::generate_handler![...]`.

Run: `cargo check`
Expected: compila senza errori

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/commands.rs src-tauri/src/main.rs
git commit -m "feat(v6): add move_messages Tauri command"
```

---

## Task 7: v6 — UI: tabella messaggi con checkbox e select destinazione

**Files:**
- Modify: `web/src/components/JmsQueuesView.jsx`

**Interfaces:**
- Consumes: `messages` array (già presente), `queues` per popolare la select
- Produces: tabella con checkbox per riga, select ricercabile per coda destinazione, bottone "Sposta selezionati"

- [ ] **Step 1: Aggiungi stato UI per selezione e destinazione**

Aggiungi `selectedMessages` (Set di jmsMessageID), `destinationQueue` (string), `moveLoading`, `moveError`.

- [ ] **Step 2: Aggiungi checkbox a ogni riga messaggio**

Nella tabella dettaglio coda, prima colonna checkbox per selezionare/deselezionare il messaggio.

- [ ] **Step 3: Aggiungi select ricercabile per coda destinazione**

Select con tutte le code dello stesso server (escluse la sorgente), filtrabile per testo.

- [ ] **Step 4: Aggiungi bottone Sposta selezionati**

Disabilitato se `selectedMessages` vuoto o `destinationQueue` vuoto. Chiama `invoke('move_messages', {...})` per ogni messaggio selezionato.

- [ ] **Step 5: Gestisci risultato e aggiorna UI**

Dopo spostamento riuscito, rimuovi i messaggi spostati dalla tabella o ricarica la lista. Mostra errore se fallisce.

Run: `cd web && npx vite build`
Expected: build passa

- [ ] **Step 6: Commit**

```bash
git add web/src/components/JmsQueuesView.jsx
git commit -m "feat(v6): UI move messages with checkboxes and destination select"
```

---

## Self-Review

1. **Spec coverage:**
   - v4 logger tracing ✅ (Task 1, 2)
   - v4 livello debug in dev / info in release ✅ (Task 1 Step 2)
   - v4 log weblogic_get/post a debug ✅ (Task 2)
   - v4 zero clippy warning ✅ (Task 3)
   - v5 icona WLM rosso/bordo nero/sfondo bianco per 3 piattaforme ✅ (Task 4)
   - v5 piechart niente grigio con singolo stato ✅ (Task 5)
   - v6 move_messages comando Tauri ✅ (Task 6)
   - v6 UI checkbox messaggi + select destinazione + bottone sposta ✅ (Task 7)

2. **Step scan:** Ogni task ha step atomici con test/comando verificabile. Nessun passo decide "TBD".

3. **Type consistency:** `move_messages` usa `source_full_name` e `destination_id` coerenti con i campi già presenti in `JmsQueueInfo` (`full_name`).

4. **Review Focus:** Tutti e 5 i punti hanno un task di riferimento (Task 6 per endpoint/404, Task 7 per coda uguale/nessuna selezione, Task 5 per piechart zero code, Task 1/2 per log debug).

5. **Proportion:** Piano ~200 righe per 3 feature. Accettabile.

---

**Plan complete and saved to `docs/superpowers/plans/2026-12-04-weblogic-monitor-v4-v5-v6.md`. Please review the plan. Does it capture what you want, and which execution approach should we use?**

- **Subagent-driven** - A fresh subagent implements each task and a fresh reviewer checks it before the next one starts, then a whole-branch review at the end. Most thorough; costs a fresh context per task and per review.
- **Native** - I implement every task myself in this session, the way this harness runs work, then one fresh reviewer on the most capable model checks the whole branch. Cheapest and fastest; no independent review until the end.

For this plan I recommend **Native**, because the tasks are mostly independent edits to a few files and the interfaces are already pinned, so a single context can carry them efficiently.
