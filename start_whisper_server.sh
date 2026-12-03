#!/bin/bash
# Tech Unwind – Start Whisper Local Server
DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
cd "$DIR"

echo "🎙️ Starting Tech Unwind Whisper Server on http://127.0.0.1:8765..."
./whisper_env/bin/python3 whisper_server.py

