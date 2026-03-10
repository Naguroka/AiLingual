@echo off
echo ========================================
echo Installing AiLingual Dependencies
echo ========================================
echo.

cd /d "%~dp0"

REM Activate virtual environment
call .venv\Scripts\activate.bat

echo Installing core dependencies...
pip install torch torchaudio --upgrade

echo.
echo Installing web server...
pip install fastapi "uvicorn[standard]"

echo.
echo Installing audio processing...
pip install soundfile numpy

echo.
echo Installing speech-to-text (Whisper)...
pip install openai-whisper faster-whisper

echo.
echo Installing text-to-speech (Edge TTS - Microsoft's free TTS)...
pip install edge-tts pyttsx3

echo.
echo ========================================
echo Installation complete!
echo ========================================
echo.
echo Next steps:
echo 1. Install Ollama from: https://ollama.com/download/windows
echo 2. Run: ollama pull qwen2.5:14b-instruct
echo 3. Run: cargo build --release
echo 4. Run: start_ailingual.bat
echo.
pause
