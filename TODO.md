# Piano v4 — COMPLETATO (5 commit + Cargo.lock)

# Piano v5 — COMPLETATO (2 commit)

- [x] Task 4 — v5: icona WLM (icon.svg + icon.png 1024x1024 RGBA) e tauri.conf.json — commit 71c4593
- [x] Task 5 — v5: PieChart.jsx senza anello grigio quando singolo stato — commit 3299668

Verifica: cargo clippy -- -D warnings PASS, vite build PASS.

# Piano v6 — COMPLETATO (4 commit)

- [x] Task 1 — v6: Backend move_jms_messages command + JmsQueueInfo.jndi_name — commit fc06f61
- [x] Task 2 — v6: Frontend message selection + modal + move button — commit 5663a22
- [x] Task 3 — v6: E2E verification + Cargo.lock update — commit f0751a8

Verifica: cargo clippy -- -D warnings PASS, vite build PASS, cargo test PASS.

# Piano v7 — COMPLETATO (4 commit)

- [x] Task 1 — v7: Translate commands.rs to English — commit 0a5bf71
- [x] Task 2 — v7: Translate main.rs, lib.rs, dev.sh to English — commit 30bc3dc
- [x] Task 3 — v7: Create Comprehensive Test Suite for All Commands — commit 7a5d725
- [x] Task 4 — v7: Final Verification — commit 034d9de

Verifica: cargo test (12 pass), cargo clippy -- -D warnings PASS, cargo fmt --check PASS, vite build PASS.

# Piano v8 — COMPLETATO (7 commit)

- [x] Task 1 — v8: i18n infrastructure (i18next + locales en/it) — commit 30d7696
- [x] Task 2 — v8: Wrap App with I18nextProvider — commit 4fe7775
- [x] Task 3 — v8: Refactor all components to use i18n (Login, Sidebar, ServerList, BridgeList, JmsQueuesView, PieChart, App) — commit 58484ed
- [x] Task 4 — v8: Language selector in sidebar + login — commit 58484ed
- [x] Task 5 — v8: Fix bridge states translation, sidebar buttons alignment — commit 9459f53
- [x] Task 6 — v8: Fix PieChart legend translation, login selector, button spacing — commit 46a14ba
- [x] Task 7 — v8: Final polish (centered lang text, equal buttons, font size, CSS syntax fix) — commit 6bc892c, 9a8b9ff, f41deff, 0834c05, ed2f230, 46a14ba

Verifica: cargo clippy -- -D warnings PASS, vite build PASS, cargo test PASS.