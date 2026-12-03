#!/bin/bash
# ══════════════════════════════════════════════════════════════════
#  Install Whisper Server as a macOS Background Service
#  Run this ONCE — after that the server auto-starts on login.
# ══════════════════════════════════════════════════════════════════

PLIST_SRC="$(dirname "$0")/scratch/com.techunwind.whisper-server.plist"
PLIST_DST="$HOME/Library/LaunchAgents/com.techunwind.whisper-server.plist"

echo ""
echo "Installing Whisper Server as a login service..."

# Copy plist to LaunchAgents
cp "$PLIST_SRC" "$PLIST_DST"

# Unload any old version first (ignore error if not loaded)
launchctl unload "$PLIST_DST" 2>/dev/null

# Load the service
launchctl load -w "$PLIST_DST"

echo ""
echo "✅ Done! The Whisper server will now:"
echo "   • Start automatically when you log in to your Mac"
echo "   • Restart automatically if it ever crashes"
echo "   • Run silently in the background — no Terminal needed"
echo ""
echo "   Server log: /tmp/whisper_server.log"
echo "   To uninstall: launchctl unload $PLIST_DST"
echo ""

