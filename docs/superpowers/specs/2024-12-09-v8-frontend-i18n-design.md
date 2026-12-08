# Piano v8 — Frontend i18n (English/Italian)

## Intent & Why
Aggiungere supporto multi-lingua al frontend React. Default: inglese. Estensibile per future lingue.

## Goals
1. **i18n infrastructure**: Libreria leggera (es. `i18next` o custom hook) per traduzioni
2. **Lingue supportate**: English (default), Italiano
3. **Language selector UI**: Accessibile da header/sidebar
3. **Persistenza**: Salva preferenza in localStorage
4. **Default**: English al primo avvio
5. **Extensibility**: Facile aggiungere nuove lingue (file JSON per lingua)

## Non-Goals
- RTL languages (arabo, ebraico) - richiederebbe CSS dedicato
- Traduzione dinamica da server
- Pluralizzazione complessa (solo casi semplici)

## Current State
Frontend React in `web/src/`:
- Componenti: `App.jsx`, `Login.jsx`, `Sidebar.jsx`, `ServerList.jsx`, `BridgeList.jsx`, `JmsQueuesView.jsx`, `PieChart.jsx`
- Tutti i testi hardcoded in italiano
- Nessuna infrastruttura i18n

## Design Approaches

### Approach A: i18next + react-i18next (STANDARD)
- **Pro**: Industry standard, ricco di funzionalità (interpolazione, plurali, nesting), TypeScript support, lazy loading
- **Contro**: Dipendenza in più (~15KB gzipped), learning curve

### Approach B: Custom Hook + JSON (LIGHTWEIGHT)
- **Pro**: Zero dipendenze, controllo totale, bundle size minimo
- **Contro**: Reinventare la ruota, meno features (plurali, formattazione date/numeri)

### Approach C: react-intl (FORMATJS)
- **Pro**: Standard ICU, ottimo per formattazione
- **Contro**: Più complesso, overhead per progetto semplice

**Raccomandazione: Approach A (i18next)** - Best practice, ben mantenuto, feature-complete per crescita futura.

## Design

### File Structure
```
web/src/
├── i18n/
│   ├── index.ts              # Configurazione i18next
│   ├── locales/
│   │   ├── en.json           # Inglese (default)
│   │   └── it.json           # Italiano
│   └── useTranslation.ts     # Hook wrapper tipizzato
├── components/
│   ├── LanguageSelector.jsx  # Nuovo componente selector
│   └── ...existing
```

### Translation Keys Structure (en.json)
```json
{
  "app": { "title": "WebLogic JMS Monitor" },
  "login": { "title": "Login", "host": "Host", "user": "Username", "password": "Password", "submit": "Login", "error": "Connection error: {{error}}" },
  "sidebar": { "servers": "Servers", "bridges": "Bridges", "queues": "JMS Queues", "logout": "Logout", "user": "User", "host": "Host" },
  "servers": { "title": "Server Status", "refresh": "Refresh", "name": "Name", "state": "State", "port": "Port", "machine": "Machine", "updated": "Updated" },
  "bridges": { "title": "Bridge Status", "refresh": "Refresh", "name": "Name", "server": "Server", "state": "State" },
  "queues": { "title": "JMS Queues", "refresh": "Refresh", "name": "Name", "server": "Server", "messages": "Messages", "updated": "Updated", "selectQueue": "Select a queue to view messages", "messagesTitle": "Messages in queue: {{name}}", "back": "Back", "messageId": "JMS Message ID", "header": "Header", "body": "Message Body", "showHeader": "Show header", "showBody": "Show message body", "noMessages": "No unconsumed messages found", "selectAll": "Select all", "moveSelected": "Move selected ({{count}})", "moveModalTitle": "Move {{count}} message(s)", "from": "From: {{name}} on {{server}}", "to": "To:", "selectTarget": "Select target queue", "searchPlaceholder": "Search target queue...", "noQueuesFound": "No queues found", "cancel": "Cancel", "confirmMove": "Confirm move", "moving": "Moving...", "moveSuccess": "Messages moved successfully", "moveError": "Error moving messages: {{error}}", "limitNotice": "Showing first 10,000 messages. For larger queues, repeat the operation.", "pieChart": { "title": "JMS Queues", "label": "queue" } },
  "common": { "loading": "Loading...", "error": "Error", "retry": "Retry", "close": "Close" },
  "states": { "RUNNING": "Running", "ACTIVE": "Active", "EMPTY": "Empty", "SHUTDOWN": "Shutdown", "STARTING": "Starting", "STOPPING": "Stopping", "WITH_MESSAGES": "With Messages", "UNKNOWN": "Unknown" }
}
```

### Language Selector UI
Posizione: In `Sidebar.jsx` in basso, o in `App.jsx` header
- Icona globo/bandiera
- Dropdown con: 🇺🇸 English, 🇮🇹 Italiano
- Checkmark su lingua attiva
- Click → cambia lingua, salva in localStorage, aggiorna UI immediatamente

### Implementation Steps
1. Install `i18next`, `react-i18next`, `i18next-browser-languagedetector`
2. Create `i18n/index.ts` config con risorse en/it
3. Wrap `App` con `I18nextProvider`
4. Create `useTranslation` hook tipizzato
5. Refactor tutti i componenti: sostituire stringhe hardcoded con `t('key')`
6. Create `LanguageSelector` component
7. Add to Sidebar
8. Test: cambio lingua persiste al reload

## Review Focus
1. **Complete coverage**: Tutte le stringhe UI tradotte (niente hardcoded italiano)
2. **Default English**: Primo caricamento → inglese
3. **Persistence**: Cambio lingua salvato in localStorage
4. **Performance**: Lazy loading namespace (opzionale per v8)
5. **Type safety**: Hook tipizzato per chiavi traduzione
6. **Fallback**: Chiave mancante → mostra chiave (dev) o inglese (prod)

## File Structure
- Create: `web/src/i18n/` (config + locales)
- Modify: `web/src/main.jsx` (provider wrapper)
- Modify: Tutti i componenti JSX (replace strings with t())
- Create: `web/src/components/LanguageSelector.jsx`
- Modify: `web/src/components/Sidebar.jsx` (add selector)
- Modify: `web/package.json` (add deps)