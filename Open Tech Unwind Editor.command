#!/bin/bash
# ══════════════════════════════════════════════════════════════════
#  Tech Unwind Editor — Launcher
#  Double-click this file to start everything automatically.
# ══════════════════════════════════════════════════════════════════

# Move to the project folder (wherever this script lives)
cd "$(dirname "$0")"

PROJECT_DIR="$(pwd)"
WHISPER_PY="$PROJECT_DIR/whisper_env/bin/python3"
SERVER_SCRIPT="$PROJECT_DIR/whisper_server.py"
EDITOR_FILE="$PROJECT_DIR/Tech Unwind – Editor (3).html"
PORT=8765
LOG_FILE="/tmp/whisper_server.log"

echo ""
echo "┌─────────────────────────────────────────┐"
echo "│        TECH UNWIND EDITOR LAUNCHER       │"
echo "└─────────────────────────────────────────┘"
echo ""

# ── 1. Check if Whisper server is already running ──────────────
if curl -s --max-time 1 "http://127.0.0.1:$PORT/status" > /dev/null 2>&1; then
  echo "✅ Whisper server already running on port $PORT"
else
  echo "🚀 Starting Whisper server on port $PORT..."

  # Check the python env exists
  if [ ! -f "$WHISPER_PY" ]; then
    echo "⚠️  whisper_env not found — trying system python3"
    WHISPER_PY="python3"
  fi

  # Launch server in background, log to file
  nohup "$WHISPER_PY" "$SERVER_SCRIPT" > "$LOG_FILE" 2>&1 &
  SERVER_PID=$!
  echo "   Server PID: $SERVER_PID"

  # Wait up to 10s for it to become ready
  echo -n "   Waiting for server"
  for i in $(seq 1 20); do
    sleep 0.5
    if curl -s --max-time 1 "http://127.0.0.1:$PORT/status" > /dev/null 2>&1; then
      echo ""
      echo "✅ Whisper server is ready!"
      break
    fi
    echo -n "."
  done

  # Final check
  if ! curl -s --max-time 1 "http://127.0.0.1:$PORT/status" > /dev/null 2>&1; then
    echo ""
    echo "⚠️  Server may still be loading (first run loads Whisper model)."
    echo "   Log: $LOG_FILE"
  fi
fi

# ── 2. Open the Editor in the browser ─────────────────────────
echo ""
echo "🌐 Opening Tech Unwind Editor..."

if [ -f "$EDITOR_FILE" ]; then
  open "$EDITOR_FILE"
  echo "✅ Editor opened in browser"
else
  echo "❌ Editor HTML not found at: $EDITOR_FILE"
fi

echo ""
echo "┌─────────────────────────────────────────────────────────┐"
echo "│  You can close this Terminal window — the server keeps  │"
echo "│  running in the background until you restart your Mac.  │"
echo "│                                                         │"
echo "│  Server log: /tmp/whisper_server.log                    │"
echo "│  Stop server: kill \$(lsof -ti:8765)                     │"
echo "└─────────────────────────────────────────────────────────┘"
echo ""

