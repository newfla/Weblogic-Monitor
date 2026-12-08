# Piano v9 — GitHub Actions CI/CD Workflows

## Intent & Why
Automatizzare testing e build multi-piattaforma ad ogni PR. Fornire artifact scaricabili (macOS, Windows, Linux) per test manuali e distribuzione.

## Goals
1. **CI Pipeline**: Esegue test Rust (`cargo test`, `cargo clippy`) ad ogni PR/push
2. **Multi-platform Build**: Build Tauri per macOS, Windows, Linux
3. **Artifacts**: Pacchetti scaricabili per ogni OS (`.app`, `.msi`, `.AppImage`/`.deb`/`.rpm`)
4. **Matrix Strategy**: Parallelizzazione build per OS
5. **Cache**: Caching cargo/dependencies per velocità

## Non-Goals
- Deploy automatico su store (App Store, Microsoft Store, Snap/Flatpak)
- Code signing certificati (richiede segreti esterni)
- Nightly/scheduled builds
- Frontend E2E testing (Playwright/Cypress) - solo unit/integration Rust

## Current State
- Repository Git con `main` branch
- Build locale funzionante: `cargo tauri build` su macOS
- `dev.sh` per sviluppo locale
- Nessun workflow GitHub Actions

## Design

### Workflow 1: CI (`.github/workflows/ci.yml`)
**Trigger**: `pull_request`, `push` su `main`
**Jobs**:
- `rust-test`: Ubuntu-latest
  - `cargo test --workspace`
  - `cargo clippy --workspace -- -D warnings`
  - `cargo fmt --check`
- `frontend-build`: Ubuntu-latest
  - `cd web && npm ci && npm run build`

### Workflow 2: Release Build (`.github/workflows/release.yml`)
**Trigger**: `push` tag `v*` (es. `v1.0.0`), `workflow_dispatch` (manual)
**Jobs** (matrix strategy):
```yaml
strategy:
  matrix:
    include:
      - os: ubuntu-latest
        target: x86_64-unknown-linux-gnu
        artifact: weblogic-monitor-linux
      - os: windows-latest
        target: x86_64-pc-windows-msvc
        artifact: weblogic-monitor-windows
      - os: macos-latest
        target: x86_64-apple-darwin
        artifact: WebLogic Monitor.app
      - os: macos-latest
        target: aarch64-apple-darwin
        artifact: WebLogic Monitor-arm64.app
```
**Steps per job**:
1. Checkout + setup Rust (stable) + Node.js
2. Cache cargo (~/.cargo) + web/node_modules
3. `cd web && npm ci && npm run build`
4. `cargo tauri build --target ${{ matrix.target }}`
5. Upload artifact (nome: `${{ matrix.artifact }}-${{ github.ref_name }}`)

### Workflow 3: PR Preview Build (opzionale, `.github/workflows/pr-build.yml`)
**Trigger**: `pull_request`
**Job**: Build solo Linux (più veloce) per verificare compilazione
- Upload artifact `weblogic-monitor-linux-pr-${{ github.event.number }}`

### Secrets Required (per future code signing)
- `MACOS_CERTIFICATE` (base64 .p12)
- `MACOS_CERTIFICATE_PASSWORD`
- `WINDOWS_CERTIFICATE` (base64 .pfx)
- `WINDOWS_CERTIFICATE_PASSWORD`
- `APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_PASSWORD` (notarization)

*Non configurati in v9, solo documentati per v10+*

### Cache Strategy
```yaml
- uses: actions/cache@v4
  with:
    path: |
      ~/.cargo/registry
      ~/.cargo/git
      target
      web/node_modules
    key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}-${{ hashFiles('web/package-lock.json') }}
```

### Artifact Retention
- CI artifacts: 7 giorni
- Release artifacts: 90 giorni (o per sempre se taggati)

## Review Focus
1. **Build success**: Tutti e 4 target compilano senza errori
2. **Test pass**: `cargo test` + `clippy` verde su Linux CI
3. **Artifact validity**: Pacchetti scaricabili, eseguibili (almeno Linux/macOS testabili in CI)
4. **Cache effectiveness**: Build successive < 5 min
5. **Matrix parallelization**: Build OS parallele, non sequenziali
6. **Tag trigger**: Solo tag `v*` attivano release build

## File Structure
- Create: `.github/workflows/ci.yml`
- Create: `.github/workflows/release.yml`
- Create: `.github/workflows/pr-build.yml` (opzionale)
- Document: `.github/SECRETS.md` (lista secrets per code signing futuro)