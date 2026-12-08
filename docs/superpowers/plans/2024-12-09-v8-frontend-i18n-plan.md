# Piano v8 — Frontend i18n Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Aggiungere supporto i18n (English/Italian) al frontend React con default English

**Architecture:** i18next + react-i18next + JSON locales + LanguageSelector component

**Tech Stack:** React 18, i18next, react-i18next, i18next-browser-languagedetector, Vite

**Spec:** `docs/superpowers/specs/2024-12-09-v8-frontend-i18n-design.md`

## Global Constraints
- Default language: English
- Persistenza: localStorage (`i18nextLng`)
- Tutte le stringhe UI tramite `t('key')` - zero hardcoded italiano
- Type-safe hook `useTranslation` con chiavi TypeScript
- Fallback: inglese per chiavi mancanti
- Bundle size: lazy loading namespace opzionale

## Review Focus
1. **Complete coverage**: Zero stringhe italiane hardcoded nei componenti
2. **Default English**: Primo load → inglese
3. **Persistence**: Cambio lingua salvato in localStorage
4. **Performance**: Lazy loading (opzionale v8)
5. **Type safety**: Hook tipizzato per chiavi
4. **Fallback graceful**: Chiave mancante → mostra chiave (dev) / inglese (prod)

---

### Task 1: Install Dependencies + i18n Config

**Files:**
- Modify: `web/package.json`
- Create: `web/src/i18n/index.ts`
- Create: `web/src/i18n/locales/en.json`
- Create: `web/src/i18n/locales/it.json`
- Create: `web/src/i18n/useTranslation.ts`

**Interfaces:**
- Consumes: package.json
- Produces: i18n infrastructure ready for components

- [ ] **Step 1.1: Install dependencies**
  ```bash
  cd web && npm install i18next react-i18next i18next-browser-languagedetector
  npm install -D @types/i18next__browser-languagedetector
  ```

- [ ] **Step 1.2: Create `i18n/index.ts` configuration**
  ```typescript
  import i18n from 'i18next';
  import { initReactI18next } from 'react-i18next';
  import LanguageDetector from 'i18next-browser-languagedetector';
  import en from './locales/en.json';
  import it from './locales/it.json';

  i18n
    .use(LanguageDetector)
    .use(initReactI18next)
    .init({
      resources: { en: { translation: en }, it: { translation: it } },
      fallbackLng: 'en',
      defaultNS: 'translation',
      lng: undefined, // Let detector use localStorage/navigator
      detection: {
        order: ['localStorage', 'navigator', 'htmlTag'],
        caches: ['localStorage'],
        lookupLocalStorage: 'i18nextLng',
      },
      interpolation: { escapeValue: false },
      react: { useSuspense: false },
    });

  export default i18n;
  ```

- [ ] **Step 1.3: Create `locales/en.json`** (complete translation keys from spec)
  - Copy full structure from design doc

- [ ] **Step 1.4: Create `locales/it.json`** (Italian translations)
  - Translate all values from en.json

- [ ] **Step 1.5: Create typed `useTranslation` hook**
  ```typescript
  // web/src/i18n/useTranslation.ts
  import { useTranslation as useI18nTranslation } from 'react-i18next';

  export type TranslationKeys = keyof typeof import('./locales/en.json');

  export function useTranslation() {
    const { t, i18n } = useI18nTranslation();
    return {
      t: (key: TranslationKeys, options?: any) => t(key, options),
      i18n,
      changeLanguage: i18n.changeLanguage.bind(i18n),
      language: i18n.language,
    };
  }
  ```

- [ ] **Step 1.6: Verify build**
  ```bash
  cd web && npm run build
  ```

- [ ] **Step 1.7: Commit**
  ```bash
  git add web/package.json web/package-lock.json web/src/i18n/
  git commit -m "feat(v8): add i18n infrastructure with en/it locales"
  ```

---

### Task 2: Wrap App with I18nextProvider

**Files:**
- Modify: `web/src/main.jsx`

**Interfaces:**
- Consumes: i18n config from Task 1
- Produces: App wrapped with provider

- [ ] **Step 2.1: Import i18n in main.jsx**
  ```jsx
  import './i18n'; // side-effect initialization
  import { I18nextProvider } from 'react-i18next';
  import i18n from './i18n';
  ```

- [ ] **Step 2.2: Wrap App component**
  ```jsx
  ReactDOM.createRoot(document.getElementById('root')).render(
    <React.StrictMode>
      <I18nextProvider i18n={i18n}>
        <App />
      </I18nextProvider>
    </React.StrictMode>
  );
  ```

- [ ] **Step 2.3: Verify build + manual test**
  ```bash
  cd web && npm run build
  # Test: npm run dev → verifica che app carichi in inglese
  ```

- [ ] **Step 2.4: Commit**
  ```bash
  git add web/src/main.jsx
  git commit -m "feat(v8): wrap App with I18nextProvider"
  ```

---

### Task 3: Refactor Components to use t()

**Files:**
- Modify: `web/src/components/Login.jsx`
- Modify: `web/src/components/Sidebar.jsx`
- Modify: `web/src/components/ServerList.jsx`
- Modify: `web/src/components/BridgeList.jsx`
- Modify: `web/src/components/JmsQueuesView.jsx`
- Modify: `web/src/components/PieChart.jsx`
- Modify: `web/src/App.jsx` (if any strings)

**Interfaces:**
- Consumes: `useTranslation` hook from Task 1
- Produces: Components using `t('key')` instead of hardcoded strings

**Approach:** One component at a time, verify build after each.

- [ ] **Step 3.1: Refactor `Login.jsx`**
  - Import `useTranslation` from `@/i18n/useTranslation`
  - Replace: "Login", "Host", "Username", "Password", "Login", error messages
  - Keys: `login.title`, `login.host`, `login.user`, `login.password`, `login.submit`, `login.error`

- [ ] **Step 3.2: Refactor `Sidebar.jsx`**
  - Replace: "Servers", "Bridges", "Code JMS", "Logout", user/host labels
  - Keys: `sidebar.servers`, `sidebar.bridges`, `sidebar.queues`, `sidebar.logout`, `sidebar.user`, `sidebar.host`

- [ ] **Step 3.3: Refactor `ServerList.jsx`**
  - Replace: "Stato Server", "Aggiorna", table headers, badge texts
  - Keys: `servers.title`, `servers.refresh`, `servers.name`, `servers.state`, `servers.port`, `servers.machine`, `servers.updated`

- [ ] **Step 3.4: Refactor `BridgeList.jsx`**
  - Replace: "Stato Bridge", "Aggiorna", table headers
  - Keys: `bridges.title`, `bridges.refresh`, `bridges.name`, `bridges.server`, `bridges.state`

- [ ] **Step 3.5: Refactor `JmsQueuesView.jsx`** (largest)
  - Replace all strings: title, headers, messages, move modal, pie chart
  - Keys from `queues.*` namespace
  - Include: move modal, button texts, limit notice, states

- [ ] **Step 3.6: Refactor `PieChart.jsx`**
  - Replace: "Stato Server", "Code JMS", legend labels
  - Keys: `pieChart.title`, `pieChart.label`, `states.*`

- [ ] **Step 3.7: Refactor `App.jsx`** (if any)
  - Check for hardcoded strings

- [ ] **Step 3.8: Verify build + manual test each language**
  ```bash
  cd web && npm run build
  # Test: change language in dev tools localStorage → reload
  ```

- [ ] **Step 3.9: Commit**
  ```bash
  git add web/src/components/
  git commit -m "feat(v8): refactor all components to use i18n translations"
  ```

---

### Task 4: Language Selector Component + Integration

**Files:**
- Create: `web/src/components/LanguageSelector.jsx`
- Modify: `web/src/components/Sidebar.jsx` (add selector)

**Interfaces:**
- Consumes: `useTranslation` hook, `i18n` instance
- Produces: Dropdown selector in sidebar

- [ ] **Step 4.1: Create `LanguageSelector.jsx`**
  ```jsx
  import { useTranslation } from '@/i18n/useTranslation';

  const languages = [
    { code: 'en', label: 'English', flag: '🇺🇸' },
    { code: 'it', label: 'Italiano', flag: '🇮🇹' },
  ];

  export default function LanguageSelector() {
    const { i18n, language } = useTranslation();
    const current = languages.find(l => l.code === language) || languages[0];

    return (
      <div className="language-selector" style={{ position: 'relative' }}>
        <button
          className="lang-trigger"
          onClick={() => i18n.changeLanguage(current.code === 'en' ? 'it' : 'en')}
          style={{ display: 'flex', alignItems: 'center', gap: 8, padding: '8px 12px', background: 'transparent', border: '1px solid #334155', color: '#cbd5e1', borderRadius: 6, cursor: 'pointer' }}
        >
          <span>{current.flag}</span>
          <span>{current.label}</span>
        </button>
      </div>
    );
  }
  ```
  *Note: Expand to dropdown on click for >2 languages*

- [ ] **Step 4.2: Add to `Sidebar.jsx`**
  - Import `LanguageSelector`
  - Add in sidebar footer (below user-info, above logout)
  - Style consistent with sidebar theme

- [ ] **Step 4.3: Verify persistence**
  - Change language → reload page → language persists
  - Check localStorage key `i18nextLng`

- [ ] **Step 4.4: Commit**
  ```bash
  git add web/src/components/LanguageSelector.jsx web/src/components/Sidebar.jsx
  git commit -m "feat(v8): add language selector in sidebar"
  ```

---

### Task 5: Final Verification + Polish

**Files:** All modified

- [ ] **Step 5.1: Full build**
  ```bash
  cd web && npm run build
  ```

- [ ] **Step 5.2: Manual E2E test**
  1. Fresh browser/incognito → app loads in English
  2. Change to Italian via selector → UI in Italian
  3. Reload → still Italian
  4. Change back to English → UI in English
  5. Reload → still English
  6. Navigate all views (Login, Servers, Bridges, Queues) → all translated

- [ ] **Step 5.3: Check for missing keys**
  ```bash
  cd web && grep -r "t(" src/components/ --include="*.jsx" | grep -v "useTranslation" | wc -l
  # Compare with key count in en.json
  ```

- [ ] **Step 5.4: Commit final**
  ```bash
  git add -A && git commit -m "chore(v8): final i18n polish and verification"
  ```

---

## Execution Handoff

**Plan complete.** Ready for execution with `superpowers:executing-plans`.

**Recommended: Native** (sequential component refactoring, each verifiable independently).