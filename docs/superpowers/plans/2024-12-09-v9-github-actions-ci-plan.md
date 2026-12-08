# Piano v9 — GitHub Actions CI/CD Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Workflow GitHub Actions per CI (test/build PR) + Release Build multi-platform (artifact macOS/Windows/Linux)

**Architecture:** 3 workflow YAML files, matrix strategy per OS, cargo/Node caching

**Tech Stack:** GitHub Actions, Rust (cargo), Tauri 2, Node.js, Ubuntu/Windows/macOS runners

**Spec:** `docs/superpowers/specs/2024-12-09-v9-github-actions-ci-design.md`

## Global Constraints
- CI: `pull_request` + `push` su `main` → test Rust + build frontend
- Release: `push` tag `v*` + `workflow_dispatch` → build 4 target (Linux x64, Windows x64, macOS x64, macOS ARM64)
- Cache: cargo registry/git + target + web/node_modules
- Artifact retention: CI 7 giorni, Release 90 giorni
- No code signing in v9 (documentato per v10+)

## Review Focus
1. **CI passes**: `cargo test`, `clippy`, `fmt`, `npm run build` verdi su Ubuntu
2. **Release builds**: 4 target compilano senza errori
3. **Artifacts validi**: Scaricabili, eseguibili (test manuale Linux/macOS)
4. **Cache effectiveness**: Build successive < 5 min
5. **Matrix parallel**: OS build parallele
6. **Tag trigger**: Solo `v*` attivano release

---

### Task 1: CI Workflow (`.github/workflows/ci.yml`)

**Files:**
- Create: `.github/workflows/ci.yml`

**Interfaces:**
- Consumes: Repository code, Cargo.lock, package-lock.json
- Produces: CI status badge, test results

- [ ] **Step 1.1: Create workflow file structure**
  ```yaml
  name: CI
  on:
    pull_request:
      branches: [main]
    push:
      branches: [main]
  ```

- [ ] **Step 1.2: Add `rust-test` job (Ubuntu)**
  - Setup: `actions/checkout@v4`, `dtolnay/rust-toolchain@stable`
  - Cache: `actions/cache@v4` per `~/.cargo`, `target`
  - Steps: `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace`

- [ ] **Step 1.3: Add `frontend-build` job (Ubuntu)**
  - Setup: `actions/checkout@v4`, `actions/setup-node@v4` (Node 20)
  - Cache: `actions/cache@v4` per `web/node_modules` (key: package-lock.json)
  - Steps: `cd web && npm ci && npm run build`

- [ ] **Step 1.4: Add job dependencies**
  - `frontend-build` può correre in parallelo a `rust-test`
  - `needs: []` (none)

- [ ] **Step 1.5: Test workflow**
  - Push su branch test → verifica Actions tab
  - Verifica: tutti i step verdi, tempo < 10 min

- [ ] **Step 1.6: Commit**
  ```bash
  git add .github/workflows/ci.yml
  git commit -m "ci(v9): add CI workflow for Rust tests and frontend build"
  ```

---

### Task 2: Release Build Workflow (`.github/workflows/release.yml`)

**Files:**
- Create: `.github/workflows/release.yml`

**Interfaces:**
- Consumes: Tag `v*`, repository code
- Produces: 4 artifact (Linux, Windows, macOS x64, macOS ARM64)

- [ ] **Step 2.1: Create workflow trigger**
  ```yaml
  name: Release Build
  on:
    push:
      tags: ['v*']
    workflow_dispatch: {}
  ```

- [ ] **Step 2.2: Define matrix strategy (4 targets)**
  ```yaml
  strategy:
    fail-fast: false
    matrix:
      include:
        - os: ubuntu-latest
          target: x86_64-unknown-linux-gnu
          artifact_name: weblogic-monitor-linux
          binary_name: weblogic-monitor
        - os: windows-latest
          target: x86_64-pc-windows-msvc
          artifact_name: weblogic-monitor-windows
          binary_name: weblogic-monitor.exe
        - os: macos-latest
          target: x86_64-apple-darwin
          artifact_name: weblogic-monitor-macos-x64
          binary_name: weblogic-monitor
        - os: macos-latest
          target: aarch64-apple-darwin
          artifact_name: weblogic-monitor-macos-arm64
          binary_name: weblogic-monitor
  ```

- [ ] **Step 2.3: Add `build` job with matrix**
  - `runs-on: ${{ matrix.os }}`
  - Setup: checkout, rust-toolchain (with target), node
  - Cache: cargo + node_modules (per OS)
  - Steps:
    1. `rustup target add ${{ matrix.target }}`
    2. `cd web && npm ci && npm run build`
    3. `cargo tauri build --target ${{ matrix.target }}`
    4. Locate binary: `target/${{ matrix.target }}/release/${{ matrix.binary_name }}` (o `.app` per macOS)
    5. Package artifact (zip/tar.gz per Linux, zip per Windows, .app per macOS)
    6. `actions/upload-artifact@v4` con nome `${{ matrix.artifact_name }}-${{ github.ref_name }}`

- [ ] **Step 2.4: Handle macOS bundle (`.app`)**
  - Tauri produce `.app` in `target/release/bundle/macos/`
  - Zip entire `.app` folder for artifact

- [ ] **Step 2.5: Handle Windows installer**
  - Tauri produce `.msi` in `target/release/bundle/msi/`
  - Include `.msi` + `.exe` in artifact

- [ ] **Step 2.6: Artifact retention**
  ```yaml
  retention-days: 90
  ```

- [ ] **Step 2.7: Test with manual dispatch**
  - `workflow_dispatch` da Actions tab
  - Verifica: 4 job completano, artifact scaricabili

- [ ] **Step 2.8: Test with tag push**
  ```bash
  git tag v0.1.0-test && git push origin v0.1.0-test
  ```

- [ ] **Step 2.9: Commit**
  ```bash
  git add .github/workflows/release.yml
  git commit -m "ci(v9): add release build workflow with matrix for 4 targets"
  ```

---

### Task 3: PR Preview Build Workflow (Optional - `.github/workflows/pr-build.yml`)

**Files:**
- Create: `.github/workflows/pr-build.yml`

**Interfaces:**
- Consumes: Pull request
- Produces: Linux binary artifact for PR testing

- [ ] **Step 3.1: Create lightweight PR build workflow**
  - Trigger: `pull_request`
  - Single job: Ubuntu, build Linux target only
  - Faster than full release matrix
  - Artifact: `weblogic-monitor-linux-pr-${{ github.event.number }}`
  - Retention: 7 giorni

- [ ] **Step 3.2: Share cache with CI**
  - Same cache keys as CI workflow

- [ ] **Step 3.3: Commit**
  ```bash
  git add .github/workflows/pr-build.yml
  git commit -m "ci(v9): add PR preview build workflow"
  ```

---

### Task 4: Documentation + Secrets Guide

**Files:**
- Create: `.github/SECRETS.md`

**Interfaces:**
- Consumes: Release workflow requirements
- Produces: Documentazione per future code signing

- [ ] **Step 4.1: Document required secrets for v10+**
  ```markdown
  # Secrets for Code Signing (v10+)

  ## macOS
  - MACOS_CERTIFICATE (base64 .p12)
  - MACOS_CERTIFICATE_PASSWORD
  - APPLE_ID
  - APPLE_TEAM_ID
  - APPLE_PASSWORD (app-specific)

  ## Windows
  - WINDOWS_CERTIFICATE (base64 .pfx)
  - WINDOWS_CERTIFICATE_PASSWORD

  ## Linux (AppImage/Snap/Flatpak - optional)
  - GPG_PRIVATE_KEY
  - GPG_PASSPHRASE
  ```

- [ ] **Step 4.2: Add workflow permissions**
  - Ensure `contents: read` default
  - Add `actions: write` if needed for artifact upload

- [ ] **Step 4.3: Commit**
  ```bash
  git add .github/SECRETS.md
  git commit -m "docs(v9): add secrets documentation for future code signing"
  ```

---

### Task 5: Final Verification

**Files:** All workflows

- [ ] **Step 5.1: Validate YAML syntax**
  ```bash
  # GitHub Actions lint (via action)
  # Or local: yamllint .github/workflows/
  ```

- [ ] **Step 5.2: Test full cycle**
  1. Create PR → CI runs → verde
  2. Merge PR → CI su main → verde
  3. Tag `v0.2.0` → Release workflow → 4 artifact generati
  4. Scarica artifact Linux → `chmod +x && ./weblogic-monitor` → avvia
  5. Verifica artifact macOS/Windows scaricabili

- [ ] **Step 5.3: Check cache effectiveness**
  - Second run CI → tempo < 5 min (cache hit)
  - Verifica log: "Cache restored successfully"

- [ ] **Step 5.4: Final commit**
  ```bash
  git add -A && git commit -m "chore(v9): final CI/CD polish"
  ```

---

## Execution Handoff

**Plan complete.** Ready for execution with `superpowers:executing-plans`.

**Recommended: Native** (workflow creation + testing sequenziale, ogni task verificabile via push).

**Nota:** I workflow richiedono push su GitHub per testare. Sviluppo locale → push branch test → verifica Actions → merge.