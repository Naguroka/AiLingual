@echo off
REM Run script for AiLingual (Windows)

echo ========================================
echo Starting AiLingual
echo ========================================
echo.

REM Check if TTS server is running
curl -s http://localhost:8000/health >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo Starting TTS server...
    start "TTS Server" cmd /k "call .venv\Scripts\activate.bat && python tts_server.py"
    timeout /t 5 >nul
) else (
    echo [OK] TTS server already running
)

REM Check if Ollama is running
curl -s http://localhost:11434/api/tags >nul 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo Starting Ollama...
    start "Ollama" cmd /k "ollama serve"
    timeout /t 3 >nul
) else (
    echo [OK] Ollama already running
)

REM Run the application
echo.
echo Launching AiLingual...
target\release\ailingual.exe

echo.
echo AiLingual closed.
pause
