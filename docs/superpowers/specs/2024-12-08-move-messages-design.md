# Piano v6 — move_messages: Comando Tauri + UI per Spostare Messaggi JMS

## Intent & Why
Aggiungere la capacità di spostare messaggi JMS da una coda a un'altra direttamente dall'interfaccia. Questo è un'operazione comune di amministrazione WebLogic per gestire messaggi bloccati, code di dead-letter, o ridistribuire carichi.

## Goals
1. **Backend**: Nuovo comando Tauri `move_jms_messages` che chiama l'operazione WebLogic REST `moveJMSMessages`
2. **Frontend**: UI in `JmsQueuesView` per selezionare messaggi e coda destinazione, poi invocare il comando
3. **UX**: Selezione multipla messaggi (checkbox), modal per scegliere coda target, feedback successo/errore

## Non-Goals
- Spostamento tra domini/server diversi (solo stesso server JMS)
- Filtri/selezione per selector JMS (solo selezione manuale messaggi visibili)
- Operazioni batch asincrone / job scheduling

## Constraints
- WebLogic REST API: `moveJMSMessages` accetta `messageIDs` (array) e `targetDestination` (JNDI name)
- Il percorso REST è analogo a `getJMSMessages`: `/serverRuntimes/{physical_server}/JMSRuntime/JMSServers/{jms_server}/destinations/{full_name}/moveJMSMessages`
- **Cross-JMS-server limitato**: `targetDestination` deve essere sullo stesso JMS Server (stesso `jms_server` nel path)
- Mantenere pattern esistenti: `weblogic_post`, `CommandResult`, tracing, gestione errori HTTP 401/404
- Frontend: usare componenti/style esistenti (modal, bottoni, tabelle)
- **Pagination limit**: `getJMSMessages` max 10000 messaggi → move opera solo su subset visibile

## Approaches Considered

### Approach A: Comando separato `move_jms_messages` + UI integrata in JmsQueuesView (SCELTO)
- **Pro**: Coerente con architettura attuale (comandi atomici), riutilizza `queues` già caricate per target, UX integrata
- **Contro**: Più codice frontend per gestione selezione e modal

### Approach B: Estendere `get_jms_messages` con parametro `action: "move"`
- **Pro**: Meno comandi
- **Contro**: Viola single responsibility, mixing query/mutation, API confusa

### Approach C: Nuova vista dedicata "Sposta Messaggi"
- **Pro**: Separazione pulita
- **Contro**: Over-engineering per feature semplice, contesto perso (coda sorgente)

## Design

### Backend - Nuovo comando `move_jms_messages`
**Signature:**
```rust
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
) -> CommandResult<String>  // "ok" o messaggio errore
```

**Validazione backend:**
- `message_ids.is_empty()` → Err("Almeno un messaggio deve essere selezionato")
- `target_destination.trim().is_empty()` → Err("Destinazione target obbligatoria")

**REST Call:**
- POST `/management/weblogic/latest/domainRuntime/serverRuntimes/{physical_server}/JMSRuntime/JMSServers/{jms_server}/destinations/{full_name}/moveJMSMessages`
- Body: `{ "messageIDs": [...], "targetDestination": "..." }`
- Response: WebLogic restituisce oggetto con risultato operazione

### Frontend - JmsQueuesView modifications
**State additions:**
- `selectedMessageIds: Set<string>` - ID messaggi selezionati
- `showMoveModal: boolean` - visibilità modal destinazione
- `moveTargetQueue: JmsQueueInfo | null` - coda target selezionata
- `moveLoading: boolean` - stato chiamata move
- `moveError: string` - errore eventuale

**UI Changes:**
1. In tabella messaggi: aggiungere colonna checkbox (header con "select all")
2. **Bottone "Sposta selezionati (N)" sempre visibile ma disabilitato se 0 selezionati**
3. Click bottone → apre modal con lista code disponibili (esclusa coda sorgente, **filtrate per stesso `jms_server`**)
4. Selezione target + conferma → chiama `move_jms_messages`
5. Successo: ricarica messaggi, chiudi modal, reset selezione
6. Errore: mostra in modal, permetti ritentare

**Modal Target Queue:**
- Lista code da `queues` **filtrate: `q.jms_server === selectedQueue.jms_server && q.name !== selectedQueue.name`**
- Mostra: nome, server, messaggi correnti
- Search/filter se tante code

**Nota UI limite 10k:** Aggiungere messaggio informativo: *"Visualizzati primi 10.000 messaggi. Per code più grandi, ripetere l'operazione."

## Review Focus (Input classes likely to bite)
1. **Target destination format**: WebLogic accetta **JNDI name** per `targetDestination` (non full_name). Verificare che `JmsQueueInfo` esponga `jndi_name` estratto da risposta WebLogic
2. **Message IDs format**: `getJMSMessages` restituisce ID in che formato? Verificare compatibilità con `moveJMSMessages` (presumibilmente stessi ID interni)
3. **Cross-JMS-server move**: **Limitato a stesso `jms_server`** — frontend filtra target queues per `jms_server` uguale a sorgente
4. **Empty selection**: UI bottone disabilitato (non nascosto) se 0 selezionati; backend valida `message_ids.is_empty()`
5. **Large message counts**: Paginazione `getJMSMessages` (max 10000) - move funziona solo su subset visibile. Documentare in UI.

## File Structure
- **Backend**: `src-tauri/src/commands.rs` - aggiungere `move_jms_messages` command
- **Frontend**: `web/src/components/JmsQueuesView.jsx` - aggiungere selezione, modal, chiamata comando
- **Types**: Estendere `JmsQueueInfo` in `commands.rs` con campo `jndi_name: String` (estratto da risposta WebLogic, es. `links[0].href` o campo `jndiName`); frontend usa `moveTargetQueue.jndi_name` come `targetDestination`