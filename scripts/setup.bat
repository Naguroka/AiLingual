@echo off
echo ========================================
echo AiLingual Setup (Windows)
echo ========================================
echo.

REM Check for Rust
where cargo >nul 2>nul
if %ERRORLEVEL% NEQ 0 (
    echo Installing Rust...
    echo Please download and install Rust from: https://rustup.rs/
    echo After installation, restart this script.
    pause
    exit /b 1
) else (
    echo [OK] Rust found
)

REM Check for Ollama
where ollama >nul 2>nul
if %ERRORLEVEL% NEQ 0 (
    echo Installing Ollama...
    echo Please download and install Ollama from: https://ollama.com/download/windows
    echo After installation, restart this script.
    pause
    exit /b 1
) else (
    echo [OK] Ollama found
)

REM Start Ollama service
echo Starting Ollama service...
start /B ollama serve
timeout /t 3 >nul

REM Pull LLM model
echo Pulling Qwen2.5 model (this may take a while)...
ollama pull qwen2.5:14b-instruct

REM Check for Python
where python >nul 2>nul
if %ERRORLEVEL% NEQ 0 (
    echo Python 3 is required but not found.
    echo Please install Python 3.8 or later from: https://www.python.org/downloads/
    pause
    exit /b 1
) else (
    echo [OK] Python found
)

REM Create Python virtual environment
echo Setting up Python environment...
if not exist ".venv" (
    python -m venv .venv
)

call .venv\Scripts\activate.bat

REM Install Python dependencies
echo Installing Python packages...
python -m pip install --upgrade pip

REM Install PyTorch with CUDA support
echo Installing PyTorch (CUDA 12.1)...
pip install torch torchaudio --index-url https://download.pytorch.org/whl/cu121

REM Install Kokoro TTS
echo Installing Kokoro TTS...
pip install kokoro soundfile numpy misaki[ja] fastapi uvicorn

REM Download Silero VAD model
echo Downloading Silero VAD model...
if not exist "models" mkdir models
if not exist "models\silero_vad.onnx" (
    curl -L -o models\silero_vad.onnx https://github.com/snakers4/silero-vad/raw/master/files/silero_vad.onnx
    echo [OK] Silero VAD downloaded
) else (
    echo [OK] Silero VAD already exists
)

REM Create Whisper model directory
if not exist "models\whisper" mkdir models\whisper

REM Check for NVIDIA GPU
echo Checking NVIDIA GPU...
where nvidia-smi >nul 2>nul
if %ERRORLEVEL% EQU 0 (
    nvidia-smi --query-gpu=name,driver_version,memory.total --format=csv
    echo [OK] NVIDIA GPU detected
) else (
    echo [WARNING] CUDA not detected. Performance may be limited.
)

REM Build the Rust application
echo Building AiLingual (Release mode)...
cargo build --release

echo.
echo ========================================
echo Setup complete!
echo ========================================
echo.
echo To run AiLingual:
echo.
echo 1. Start the TTS server (in one terminal):
echo    .venv\Scripts\activate.bat
echo    python tts_server.py
echo.
echo 2. Run AiLingual (in another terminal):
echo    target\release\ailingual.exe
echo.
echo Or use the run script:
echo    scripts\run.bat
echo ========================================
pause
