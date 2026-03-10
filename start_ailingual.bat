@echo off
REM ========================================
REM AiLingual - Complete Startup Script
REM ========================================
REM This script starts all AI services and the main application

setlocal enabledelayedexpansion

cd /d "%~dp0"

echo.
echo ========================================
echo    AiLingual - AI Language Practice
echo ========================================
echo.

REM Step 1: Check Python environment
if not exist ".venv\Scripts\python.exe" (
    echo [ERROR] Python environment not found!
    echo Please run: python -m venv .venv
    echo Then: .venv\Scripts\pip install -r requirements.txt
    pause
    exit /b 1
)

REM Step 2: Check if executable exists
if not exist "target\release\ailingual.exe" (
    echo [ERROR] AiLingual executable not found!
    echo Please build it first: cargo build --release
    pause
    exit /b 1
)

REM Step 3: Start Ollama service
echo [1/5] Checking Ollama...
tasklist /FI "IMAGENAME eq ollama.exe" 2>NUL | find /I /N "ollama.exe">NUL
if "%ERRORLEVEL%"=="1" (
    echo Starting Ollama service...
    start /B "" "ollama" serve
    timeout /t 3 /nobreak >nul
) else (
    echo Ollama already running
)

REM Wait for Ollama
:WAIT_OLLAMA
curl -s http://localhost:11434/api/tags >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    timeout /t 1 /nobreak >nul
    goto WAIT_OLLAMA
)
echo Ollama ready!

REM Step 4: Check model
echo [2/5] Checking LLM model...
ollama list | find "qwen2.5:14b-instruct" >nul
if %ERRORLEVEL% NEQ 0 (
    echo Downloading qwen2.5:14b-instruct ^(this may take a while^)
    ollama pull qwen2.5:14b-instruct
)

REM Step 5: Start TTS server (port 8000)
echo [3/5] Starting TTS Server (port 8000)...
curl -s http://localhost:8000/health >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    start "TTS Server" /MIN cmd /k "call .venv\Scripts\activate.bat && python tts_server.py"
    :WAIT_TTS
    timeout /t 1 /nobreak >nul
    curl -s http://localhost:8000/health >nul 2>&1
    if %ERRORLEVEL% NEQ 0 goto WAIT_TTS
)
echo TTS Server ready!

REM Step 6: Start STT server (port 8001)
echo [4/5] Starting STT Server (port 8001)...
curl -s http://localhost:8001/health >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    start "STT Server" /MIN cmd /k "call .venv\Scripts\activate.bat && python stt_server.py"
    :WAIT_STT
    timeout /t 1 /nobreak >nul
    curl -s http://localhost:8001/health >nul 2>&1
    if %ERRORLEVEL% NEQ 0 goto WAIT_STT
)
echo STT Server ready!

REM Step 7: Start VAD server (port 8002)
echo [5/5] Starting VAD Server (port 8002)...
curl -s http://localhost:8002/health >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    start "VAD Server" /MIN cmd /k "call .venv\Scripts\activate.bat && python vad_server.py"
    :WAIT_VAD
    timeout /t 1 /nobreak >nul
    curl -s http://localhost:8002/health >nul 2>&1
    if %ERRORLEVEL% NEQ 0 goto WAIT_VAD
)
echo VAD Server ready!

echo.
echo ========================================
echo All services started successfully!
echo ========================================
echo.
echo Services running:
echo - Ollama (LLM):         http://localhost:11434
echo - TTS Server (Kokoro): http://localhost:8000
echo - STT Server (Whisper):http://localhost:8001
echo - VAD Server (Silero): http://localhost:8002
echo.
echo Launching AiLingual GUI...
echo.

REM Launch the main application
start "AiLingual" target\release\ailingual.exe

echo AiLingual is now running!
echo Close this window to keep services running.
echo.
pause
