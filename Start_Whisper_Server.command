#!/bin/bash
DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
cd "$DIR"

echo "=========================================================="
echo "  Tech Unwind – Starting Local Whisper & Mux Server       "
echo "  URL: http://127.0.0.1:8765                              "
echo "=========================================================="
echo ""

if [ -f "./whisper_env/bin/python3" ]; then
    ./whisper_env/bin/python3 whisper_server.py
else
    python3 whisper_server.py
fi

