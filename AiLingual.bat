@echo off
REM AiLingual - One-Click Launcher
REM This script starts all required services and launches the application

setlocal enabledelayedexpansion

cd /d "%~dp0"

echo ========================================
echo    AiLingual - Starting Application
echo ========================================
echo.

REM Check if Ollama is installed
where ollama >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo [ERROR] Ollama is not installed!
    echo Please run scripts\setup.bat first.
    echo.
    pause
    exit /b 1
)

REM Check if Python venv exists
if not exist ".venv\Scripts\python.exe" (
    echo [ERROR] Python environment not found!
    echo Please run scripts\setup.bat first.
    echo.
    pause
    exit /b 1
)

REM Check if executable exists
if not exist "target\release\ailingual.exe" (
    echo [ERROR] Application not built!
    echo Please run: cargo build --release
    echo.
    pause
    exit /b 1
)

REM Check if Ollama service is running
echo [1/4] Checking Ollama service...
tasklist /FI "IMAGENAME eq ollama.exe" 2>NUL | find /I /N "ollama.exe">NUL
if "%ERRORLEVEL%"=="1" (
    echo Starting Ollama service...
    start /B "" "ollama" serve
    timeout /t 3 /nobreak >nul
) else (
    echo Ollama already running
)

REM Wait for Ollama to be ready
echo Waiting for Ollama to be ready...
:WAIT_OLLAMA
timeout /t 1 /nobreak >nul
curl -s http://localhost:11434/api/tags >nul 2>&1
if %ERRORLEVEL% NEQ 0 goto WAIT_OLLAMA
echo Ollama is ready!

REM Check if model is downloaded
echo.
echo [2/4] Checking LLM model...
ollama list | find "qwen2.5:14b-instruct" >nul
if %ERRORLEVEL% NEQ 0 (
    echo Model not found. Downloading qwen2.5:14b-instruct...
    echo This may take a while on first run.
    ollama pull qwen2.5:14b-instruct
)

REM Check if TTS server is running
echo.
echo [3/4] Checking TTS server...
curl -s http://localhost:8000/health >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo Starting TTS server...
    start "AiLingual TTS Server" /MIN cmd /k "call .venv\Scripts\activate.bat && python tts_server.py"

    REM Wait for TTS server to be ready
    echo Waiting for TTS server...
    :WAIT_TTS
    timeout /t 1 /nobreak >nul
    curl -s http://localhost:8000/health >nul 2>&1
    if %ERRORLEVEL% NEQ 0 goto WAIT_TTS
    echo TTS server is ready!
) else (
    echo TTS server already running
)

REM Check if Silero VAD model exists
if not exist "models\silero_vad.onnx" (
    echo.
    echo [WARNING] Silero VAD model not found!
    echo Downloading...
    mkdir models 2>nul
    curl -L -o models\silero_vad.onnx https://github.com/snakers4/silero-vad/raw/master/files/silero_vad.onnx
)

echo.
echo [4/4] Launching AiLingual...
echo ========================================
echo.

REM Launch the application
start "AiLingual" target\release\ailingual.exe

echo Application started!
echo.
echo Press any key to exit this launcher (app will continue running)
pause >nul
