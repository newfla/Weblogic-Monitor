# Regola di命名: Tauri 2 command parameters

## Problema
Tauri 2 espone i nomi degli argomenti dei comandi Rust nello schema JavaScript generato automaticamente in **camelCase**, mentre i campi dei struct Rust restituiti al frontend mantengono lo **snake_case** originale.

## Regola
Quando si chiama `invoke('comando', {...})` dal frontend:

| Cosa | Convenzione | Esempio |
|------|-------------|---------|
| Chiavi dell'oggetto passato a `invoke` | **camelCase** (come esposto da Tauri) | `queueName`, `physicalServer`, `jmsServer` |
| Campi degli oggetti restituiti dal backend (es. `selectedQueue`) | **snake_case** (come definiti in Rust) | `selectedQueue.name`, `selectedQueue.physical_server`, `selectedQueue.jms_server` |

## Esempio corretto

```jsx
const result = await invoke('get_jms_messages', {
  host,
  user,
  password,
  queueName: selectedQueue.name,          // camelCase per Tauri schema
  physicalServer: selectedQueue.physical_server, // snake_case dal backend
  jmsServer: selectedQueue.jms_server,    // snake_case dal backend
})
```

## Esempio errato

```jsx
// ❌ NON funziona: chiavi snake_case non matchano lo schema Tauri
invoke('get_jms_messages', {
  queue_name: selectedQueue.name,
  physical_server: selectedQueue.physical_server,
  jms_server: selectedQueue.jms_server,
})
```

## Perché
Tauri 2 genera lo schema dei comandi dai nomi dei parametri delle funzioni Rust (`#[command]`). Per interoperabilità con JavaScript, converte automaticamente i nomi in camelCase nello schema esposto via `invoke`. I valori restituiti dal backend, invece, vengono serializzati con i nomi originali dei campi Rust (snake_case).
