# Piano v7 — Rust English + Tests Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Tradurre tutto il codice Rust in inglese + aggiungere test per tutti i comandi Tauri

**Architecture:** Modifica in-place dei file esistenti + nuovo file test consolidato

**Tech Stack:** Rust 2021, Tauri 2, tokio, tracing, reqwest

**Spec:** `docs/superpowers/specs/2024-12-09-v7-rust-english-tests-design.md`

## Global Constraints
- Tutti i commenti `///`, `//` in inglese
- Tutti i messaggi `tracing::info/debug/error/warn` in inglese
- Tutti i messaggi `Err()` restituiti ai frontend in inglese
- `dev.sh`: tutti gli `echo`/messaggi in inglese
- Test: `cargo test` passa, `cargo clippy -- -D warnings` clean
- Pattern test: validazione input + path errori comuni (no mock server)

## Review Focus
1. **Complete translation**: Nessun italiano rimasto in codice Rust
2. **Test coverage**: 6 comandi × almeno 2 test = 12+ test
3. **Error messages consistency**: Formato uniforme
4. **dev.sh**: Tutto in inglese, funzionante

---

### Task 1: Translate `commands.rs` to English

**Files:**
- Modify: `src-tauri/src/commands.rs` (all comments, logs, error strings)

**Interfaces:**
- Consumes: None (self-contained)
- Produces: English-only source file

- [ ] **Step 1.1: Translate module-level constants and structs** (lines 1-50)
  - `APP_REQUESTED_BY` comment
  - `CommandResult` comment
  - `ServerInfo` struct comments
  - `basic_auth_header` function comment
  - `weblogic_get` function + internal logs/errors

- [ ] **Step 1.2: Translate `login` command** (lines ~60-120)
  - Function doc comment
  - `tracing::info` messages
  - Error strings: "Credenziali non valide", "Impossibile contattare WebLogic..."

- [ ] **Step 1.3: Translate `get_servers` command** (lines ~120-180)
  - Function doc comment
  - Helper functions: `extract_server_names` comments
  - Logs/errors

- [ ] **Step 1.4: Translate `get_bridges` command** (lines ~180-280)
  - `BridgeInfo` struct comments
  - Helper: `extract_server_names`, `parse_bridges_for_server`
  - Logs/errors

- [ ] **Step 1.5: Translate `get_jms_queues` command** (lines ~280-480)
  - `JmsQueueInfo`, `JmsMessageInfo` struct comments
  - Helpers: `extract_jms_server_refs`, `parse_jms_queues_from_items`
  - All logs/errors

- [ ] **Step 1.6: Translate `get_jms_messages` + `move_jms_messages`** (lines ~480-end)
  - `JmsMessageInfo` struct
  - `weblogic_post` function
  - `get_jms_text_message` helper
  - `move_jms_messages` command
  - All logs/errors

- [ ] **Step 1.7: Verify build + clippy**
  ```bash
  cd src-tauri && cargo build && cargo clippy -- -D warnings
  ```
  Expected: Clean

- [ ] **Step 1.8: Commit**
  ```bash
  git add src-tauri/src/commands.rs
  git commit -m "chore(v7): translate commands.rs to English"
  ```

---

### Task 2: Translate `main.rs`, `lib.rs`, `dev.sh`

**Files:**
- Modify: `src-tauri/src/main.rs`
- Modify: `src-tauri/src/lib.rs`
- Modify: `dev.sh`

**Interfaces:**
- Consumes: Task 1 output
- Produces: English-only entry points and dev script

- [ ] **Step 2.1: Translate `main.rs` comments/logs**
  - Module doc comment
  - `tracing_subscriber` filter comments
  - Log messages in main

- [ ] **Step 2.2: Translate `lib.rs`** (if any comments)

- [ ] **Step 2.3: Translate `dev.sh` to English**
  - Shebang comment
  - All `echo` messages: "🚀 Starting...", "📦 Installing...", "🔥 Starting Vite...", "⏳ Waiting...", "✅ Ready", "🦀 Starting Tauri...", "🛑 Stopping...", "✓ Stopped"

- [ ] **Step 2.4: Verify dev.sh works**
  ```bash
  chmod +x dev.sh && ./dev.sh  # test manuale rapido (Ctrl+C dopo avvio)
  ```

- [ ] **Step 2.5: Commit**
  ```bash
  git add src-tauri/src/main.rs src-tauri/src/lib.rs dev.sh
  git commit -m "chore(v7): translate main.rs, lib.rs, dev.sh to English"
  ```

---

### Task 3: Create Comprehensive Test Suite

**Files:**
- Create: `src-tauri/tests/commands_test.rs` (replaces move_messages_test.rs)

**Interfaces:**
- Consumes: All commands from commands.rs
- Produces: Test coverage for all 6 commands

- [ ] **Step 3.1: Create test module structure**
  ```rust
  // src-tauri/tests/commands_test.rs
  use weblogic_monitor::commands::*;
  ```

- [ ] **Step 3.2: Test `login` command** (3 test)
  - `test_login_empty_host` → validation error
  - `test_login_empty_user` → validation error  
  - `test_login_invalid_credentials_simulation` → network error (connection refused)

- [ ] **Step 3.3: Test `get_servers` command** (2 test)
  - `test_get_servers_empty_host` → validation
  - `test_get_servers_network_error` → connection refused

- [ ] **Step 3.4: Test `get_bridges` command** (2 test)
  - `test_get_bridges_empty_host`
  - `test_get_bridges_network_error`

- [ ] **Step 3.5: Test `get_jms_queues` command** (2 test)
  - `test_get_jms_queues_empty_host`
  - `test_get_jms_queues_network_error`

- [ ] **Step 3.6: Test `get_jms_messages` command** (3 test)
  - `test_get_jms_messages_empty_params` (host/user/password/queue empty)
  - `test_get_jms_messages_missing_source_params` (physical_server/jms_server/full_name)
  - `test_get_jms_messages_network_error`

- [ ] **Step 3.7: Test `move_jms_messages` command** (3 test - existing + new)
  - Keep existing 4 tests from move_messages_test.rs
  - Add: `test_move_jms_messages_missing_destination_id`
  - Add: `test_move_jms_messages_network_error`

- [ ] **Step 3.8: Extract test helpers** (optional, in same file)
  ```rust
  mod helpers {
      pub fn test_host() -> String { "localhost:7001".into() }
      pub fn test_creds() -> (String, String) { ("weblogic".into(), "password".into()) }
      pub fn assert_validation_err(result: CommandResult<impl std::fmt::Debug>, expected: &str) { ... }
  }
  ```

- [ ] **Step 3.9: Remove old test file**
  ```bash
  rm src-tauri/tests/move_messages_test.rs
  ```

- [ ] **Step 3.10: Run full test suite**
  ```bash
  cd src-tauri && cargo test
  ```
  Expected: 17+ tests pass

- [ ] **Step 3.11: Clippy + fmt check**
  ```bash
  cd src-tauri && cargo clippy -- -D warnings && cargo fmt --check
  ```
  Expected: Clean

- [ ] **Step 3.12: Commit**
  ```bash
  git add src-tauri/tests/commands_test.rs
  git rm src-tauri/tests/move_messages_test.rs
  git commit -m "test(v7): add comprehensive tests for all Tauri commands"
  ```

---

### Task 4: Final Verification

**Files:** All modified

- [ ] **Step 4.1: Full build + test**
  ```bash
  cd src-tauri && cargo test && cargo clippy -- -D warnings && cargo fmt --check
  cd ../web && npm run build
  ```

- [ ] **Step 4.2: Grep for remaining Italian**
  ```bash
  grep -r -i "errore\|impossibile\|creazione\|connessione\|credential\|server\|messaggi\|coda\|spost" src-tauri/src/ --include="*.rs" | grep -v "// " || echo "Clean"
  ```

- [ ] **Step 4.3: Commit any final fixes**
  ```bash
  git add -A && git commit -m "chore(v7): final polish"
  ```

---

## Execution Handoff

**Plan complete.** Ready for execution with `superpowers:executing-plans`.

**Recommended approach: Native** (single session, tightly coupled translation+test tasks).