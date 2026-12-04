#!/usr/bin/env bash
set -euo pipefail

# =============================================================================
# dev.sh - Avvia l'ambiente di sviluppo con hot reload per WebLogic Monitor
#
# Avvia in parallelo:
#   1. Vite dev server (http://localhost:1420) nella cartella web/
#   2. Tauri dev (cargo tauri dev) che si collega al server Vite
#
# Al termine (Ctrl+C) entrambi i processi vengono fermati.
# =============================================================================

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WEB_DIR="$ROOT_DIR/web"

VITE_PID=""
TAURI_PID=""

cleanup() {
  echo ""
  echo "🛑 Arresto processi in corso..."

  if [[ -n "${VITE_PID:-}" ]] && kill -0 "$VITE_PID" 2>/dev/null; then
    kill "$VITE_PID" 2>/dev/null || true
    echo "   ✓ Vite fermato (PID $VITE_PID)"
  fi

  if [[ -n "${TAURI_PID:-}" ]] && kill -0 "$TAURI_PID" 2>/dev/null; then
    kill "$TAURI_PID" 2>/dev/null || true
    echo "   ✓ Tauri fermato (PID $TAURI_PID)"
  fi

  # Attendi che i processi terminino
  wait "$VITE_PID" 2>/dev/null || true
  wait "$TAURI_PID" 2>/dev/null || true

  echo "✓ Tutti i processi sono stati fermati."
  exit 0
}

trap cleanup SIGINT SIGTERM

echo "🚀 Avvio ambiente di sviluppo WebLogic Monitor..."
echo ""

# Verifica che le dipendenze siano installate
if [[ ! -d "$WEB_DIR/node_modules" ]]; then
  echo "📦 Installazione dipendenze npm..."
  (cd "$WEB_DIR" && npm install)
  echo ""
fi

# Avvia Vite dev server in background
echo "🔥 Avvio Vite dev server su http://localhost:1420..."
(cd "$WEB_DIR" && npm run dev > /tmp/weblogic-vite.log 2>&1) &
VITE_PID=$!

# Aspetta che Vite sia pronto (max 60 secondi)
echo "⏳ Attesa avvio Vite..."
for i in $(seq 1 60); do
  if curl -s http://localhost:1420 > /dev/null 2>&1; then
    echo "✓ Vite è pronto su http://localhost:1420"
    break
  fi
  if ! kill -0 "$VITE_PID" 2>/dev/null; then
    echo "❌ Vite si è arrestato inaspettatamente. Log:"
    cat /tmp/weblogic-vite.log
    exit 1
  fi
  sleep 1
done

if ! curl -s http://localhost:1420 > /dev/null 2>&1; then
  echo "❌ Vite non è diventato disponibile entro 60 secondi. Log:"
  cat /tmp/weblogic-vite.log
  exit 1
fi

echo ""

# Avvia Tauri dev
echo "🦀 Avvio Tauri (cargo tauri dev)..."
(cargo tauri dev 2>&1 | tee /tmp/weblogic-tauri.log) &
TAURI_PID=$!

echo ""
echo "✅ Ambiente di sviluppo attivo!"
echo "   - Vite:      http://localhost:1420"
echo "   - Tauri:     finestra dell'app in esecuzione"
echo ""
echo "Premi Ctrl+C per fermare tutto."
echo ""

# Attendi indefinitamente finché non arriva un segnale
wait
