# Piano v7 — Rust Code English + Tests for All Commands

## Intent & Why
Rendere tutto il codice Rust in inglese (commenti, log, stringhe di errore) per standardizzazione e manutenibilità internazionale. Aggiungere test di integrazione per tutti i comandi Tauri esistenti (login, get_servers, get_bridges, get_jms_queues, get_jms_messages) oltre a move_jms_messages.

## Goals
1. **English Rust code**: Tutti i commenti, log (tracing), messaggi di errore in inglese
2. **dev.sh in English**: Script di sviluppo con messaggi in inglese
3. **Test coverage**: Test di integrazione per ogni comando Tauri (mock server non richiesto, testano validazione input e path errori)
4. **Clippy clean**: Zero warning con `-D warnings`

## Non-Goals
- Mock server WebLogic per test E2E reali
- Property-based testing
- Benchmark testing

## Current State Analysis
Comandi esistenti in `commands.rs`:
- `login` - autenticazione
- `get_servers` - lista server + stati
- `get_bridges` - messaging bridges
- `get_jms_queues` - code JMS + messaggi non consumati
- `get_jms_messages` - dettaglio messaggi singoli
- `move_jms_messages` - spostamento messaggi (v6)

Pattern attuale: funzioni `weblogic_get`/`weblogic_post` + validazione input + gestione errori HTTP 401/404/500

Test esistenti: solo `move_messages_test.rs` (4 test validazione input)

## Design

### 1. English Translation
Tutti i commenti `///`, `//`, stringhe `tracing::info/debug/error`, messaggi `Err()` → inglese.

Esempi:
- `"Errore creazione client HTTP: {}"` → `"Failed to create HTTP client: {}"`
- `"Credenziali non valide"` → `"Invalid credentials"`
- `"Impossibile contattare WebLogic..."` → `"Unable to reach WebLogic on any available endpoint"`

### 2. dev.sh English
Tutti gli `echo`, messaggi di log, commenti → inglese.

### 3. Test Structure
File: `src-tauri/tests/commands_test.rs` (unico file per tutti i comandi)

Per ogni comando: test validazione input + path errori comuni (empty params, invalid credentials simulation).

Pattern test (come move_messages_test.rs):
```rust
#[tokio::test]
async fn test_login_empty_credentials() { ... }

#[tokio::test]
async fn test_get_servers_invalid_host() { ... }
```

### 4. Test Helpers
Modulo `test_helpers` per evitare duplicazione:
- `create_test_context()` - host/user/password fittizi
- `assert_validation_error(result, expected_substring)`

## Review Focus
1. **Complete translation**: Nessun italiano rimasto in codice Rust
2. **Test coverage**: Ogni comando ha almeno 2 test (validazione + errore)
3. **Error messages consistency**: Formato uniforme messaggi errore
4. **Clippy**: Zero warning con `-D warnings`
5. **dev.sh**: Tutto in inglese, funzionante

## File Structure
- Modify: `src-tauri/src/commands.rs` (translate)
- Modify: `src-tauri/src/main.rs` (translate comments)
- Modify: `src-tauri/src/lib.rs` (translate if any)
- Modify: `dev.sh` (translate)
- Create: `src-tauri/tests/commands_test.rs` (all commands tests)
- Modify: `src-tauri/Cargo.toml` (verify dev-dependencies)