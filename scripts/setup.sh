#!/bin/bash
set -e

echo "🚀 AiLingual Setup"
echo "=================="
echo ""

# Check for Rust
if ! command -v cargo &> /dev/null; then
    echo "📦 Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source $HOME/.cargo/env
else
    echo "✓ Rust found"
fi

# Check for Ollama
if ! command -v ollama &> /dev/null; then
    echo "📦 Installing Ollama..."
    curl -fsSL https://ollama.com/install.sh | sh
else
    echo "✓ Ollama found"
fi

# Start Ollama service if not running
if ! pgrep -x "ollama" > /dev/null; then
    echo "🔧 Starting Ollama service..."
    ollama serve &
    OLLAMA_PID=$!
    sleep 2
else
    echo "✓ Ollama service running"
fi

# Pull the LLM model
echo "📥 Pulling Qwen2.5 model (this may take a while)..."
ollama pull qwen2.5:14b-instruct

# Check for Python 3
if ! command -v python3 &> /dev/null; then
    echo "❌ Python 3 is required but not found. Please install Python 3.8 or later."
    exit 1
else
    echo "✓ Python 3 found"
fi

# Create Python virtual environment for TTS
echo "🐍 Setting up Python environment for TTS..."
if [ ! -d ".venv" ]; then
    python3 -m venv .venv
fi

source .venv/bin/activate

# Install Python dependencies
echo "📦 Installing Python packages..."
pip install --upgrade pip

# Install PyTorch with CUDA support
echo "📦 Installing PyTorch (CUDA 12.1)..."
pip install torch torchaudio --index-url https://download.pytorch.org/whl/cu121

# Install Kokoro TTS and dependencies
echo "📦 Installing Kokoro TTS..."
pip install kokoro
pip install soundfile
pip install numpy
pip install misaki[ja]  # For Japanese text processing
pip install fastapi uvicorn

# Download Silero VAD model
echo "📥 Downloading Silero VAD model..."
mkdir -p models
if [ ! -f "models/silero_vad.onnx" ]; then
    wget -q -O models/silero_vad.onnx https://github.com/snakers4/silero-vad/raw/master/files/silero_vad.onnx
    echo "✓ Silero VAD downloaded"
else
    echo "✓ Silero VAD already exists"
fi

# Download Whisper model (will be downloaded on first run by whisper-rs)
echo "📥 Whisper model will be downloaded automatically on first run"
mkdir -p models/whisper

# Check for CUDA
echo "🔍 Checking CUDA availability..."
if command -v nvidia-smi &> /dev/null; then
    nvidia-smi --query-gpu=name,driver_version,memory.total --format=csv
    echo "✓ NVIDIA GPU detected"
else
    echo "⚠️  CUDA not detected. Performance will be limited."
fi

# Build the Rust application
echo "🔨 Building AiLingual (Release mode)..."
cargo build --release

echo ""
echo "✅ Setup complete!"
echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "To run AiLingual:"
echo ""
echo "1. Start the TTS server (in one terminal):"
echo "   source .venv/bin/activate"
echo "   python tts_server.py"
echo ""
echo "2. Run AiLingual (in another terminal):"
echo "   ./target/release/ailingual"
echo ""
echo "Or use the run script:"
echo "   ./scripts/run.sh"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
