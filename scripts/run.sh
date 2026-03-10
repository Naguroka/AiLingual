#!/bin/bash

# Run script for AiLingual (Linux/macOS)

set -e

echo "🚀 Starting AiLingual..."
echo ""

# Check if TTS server is running
if ! curl -s http://localhost:8000/health > /dev/null 2>&1; then
    echo "📡 Starting TTS server..."
    source .venv/bin/activate
    python tts_server.py &
    TTS_PID=$!
    echo "TTS server started (PID: $TTS_PID)"
    sleep 3
else
    echo "✓ TTS server already running"
fi

# Check if Ollama is running
if ! curl -s http://localhost:11434/api/tags > /dev/null 2>&1; then
    echo "📡 Starting Ollama..."
    ollama serve &
    OLLAMA_PID=$!
    echo "Ollama started (PID: $OLLAMA_PID)"
    sleep 2
else
    echo "✓ Ollama already running"
fi

# Run the application
echo ""
echo "🎤 Launching AiLingual..."
./target/release/ailingual

# Cleanup
echo ""
echo "Cleaning up..."
if [ ! -z "$TTS_PID" ]; then
    kill $TTS_PID 2>/dev/null || true
fi
if [ ! -z "$OLLAMA_PID" ]; then
    kill $OLLAMA_PID 2>/dev/null || true
fi
