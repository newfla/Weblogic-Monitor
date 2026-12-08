#!/usr/bin/env bash
set -euo pipefail

# =============================================================================
# dev.sh - Start development environment with hot reload for WebLogic Monitor
#
# Starts in parallel:
#   1. Vite dev server (http://localhost:1420) in web/
#   2. Tauri dev (cargo tauri dev) connecting to Vite server
#
# On exit (Ctrl+C) both processes are stopped.
# =============================================================================

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WEB_DIR="$ROOT_DIR/web"

VITE_PID=""
TAURI_PID=""

cleanup() {
  echo ""
  echo "🛑 Stopping processes..."

  if [[ -n "${VITE_PID:-}" ]] && kill -0 "$VITE_PID" 2>/dev/null; then
    kill "$VITE_PID" 2>/dev/null || true
    echo "   ✓ Vite stopped (PID $VITE_PID)"
  fi

  if [[ -n "${TAURI_PID:-}" ]] && kill -0 "$TAURI_PID" 2>/dev/null; then
    kill "$TAURI_PID" 2>/dev/null || true
    echo "   ✓ Tauri stopped (PID $TAURI_PID)"
  fi

  # Wait for processes to terminate
  wait "$VITE_PID" 2>/dev/null || true
  wait "$TAURI_PID" 2>/dev/null || true

  echo "✓ All processes stopped."
  exit 0
}

trap cleanup SIGINT SIGTERM

echo "🚀 Starting WebLogic Monitor development environment..."
echo ""

# Check if dependencies are installed
if [[ ! -d "$WEB_DIR/node_modules" ]]; then
  echo "📦 Installing npm dependencies..."
  (cd "$WEB_DIR" && npm install)
  echo ""
fi

# Start Vite dev server in background
echo "🔥 Starting Vite dev server on http://localhost:1420..."
(cd "$WEB_DIR" && npm run dev > /tmp/weblogic-vite.log 2>&1) &
VITE_PID=$!

# Wait for Vite to be ready (max 60 seconds)
echo "⏳ Waiting for Vite to start..."
for i in $(seq 1 60); do
  if curl -s http://localhost:1420 > /dev/null 2>&1; then
    echo "✓ Vite is ready at http://localhost:1420"
    break
  fi
  if ! kill -0 "$VITE_PID" 2>/dev/null; then
    echo "❌ Vite stopped unexpectedly. Log:"
    cat /tmp/weblogic-vite.log
    exit 1
  fi
  sleep 1
done

if ! curl -s http://localhost:1420 > /dev/null 2>&1; then
  echo "❌ Vite did not become available within 60 seconds. Log:"
  cat /tmp/weblogic-vite.log
  exit 1
fi

echo ""

# Start Tauri dev
echo "🦀 Starting Tauri (cargo tauri dev)..."
(cargo tauri dev 2>&1 | tee /tmp/weblogic-tauri.log) &
TAURI_PID=$!

echo ""
echo "✅ Development environment active!"
echo "   - Vite:      http://localhost:1420"
echo "   - Tauri:     app window running"
echo ""
echo "Press Ctrl+C to stop everything."
echo ""

# Wait indefinitely until signal received
wait