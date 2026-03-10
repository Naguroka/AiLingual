# AiLingual - Quick Start Guide

## Current Setup Status

✅ All source code completed (Rust + Python)
✅ Icon files integrated
✅ Python servers created (STT, TTS, VAD)
✅ Startup script ready
⏳ Building executable...
⏳ Installing Python packages...

## Final Setup Steps

### 1. Complete Python Package Installation

Wait for the current installation to finish, then run:

```batch
cd "C:\Users\nagur\OneDrive\Desktop\Coding\Multi Lang Projects\AiLingual"
.venv\Scripts\activate
pip install -r requirements.txt
```

This will install:
- PyTorch & TorchAudio
- FastAPI & Uvicorn
- Whisper (for STT)
- Kokoro (for TTS)
- Silero VAD dependencies

### 2. Install Ollama

Download and install from: https://ollama.com/download/windows

After installation:
```batch
ollama serve
ollama pull qwen2.5:14b-instruct
```

### 3. Wait for Rust Build to Complete

The build is currently running in the background. Once complete, you'll have:
```
target\release\ailingual.exe
```

If the build fails, run:
```batch
cargo build --release
```

### 4. Run AiLingual!

**Option 1: Use the startup script (RECOMMENDED)**

Just double-click:
```
start_ailingual.bat
```

This will:
- Start Ollama
- Start all AI servers (TTS, STT, VAD)
- Launch the AiLingual GUI

**Option 2: Manual startup**

Terminal 1:
```batch
ollama serve
```

Terminal 2:
```batch
.venv\Scripts\activate
python tts_server.py
```

Terminal 3:
```batch
.venv\Scripts\activate
python stt_server.py
```

Terminal 4:
```batch
.venv\Scripts\activate
python vad_server.py
```

Terminal 5:
```batch
target\release\ailingual.exe
```

## Architecture

```
┌─────────────────────────┐
│  ailingual.exe (Rust)   │
│  ┌───────────────────┐  │
│  │  GUI (egui)       │  │
│  │  Audio I/O        │  │
│  │  HTTP Clients     │  │
│  └───────────────────┘  │
└─────────────────────────┘
         │ │ │ │
    ┌────┘ │ │ └────┐
    ▼      ▼ ▼      ▼
┌───────┐ ┌──────┐ ┌───────┐
│  TTS  │ │ STT  │ │  VAD  │
│:8000  │ │:8001 │ │:8002  │
└───────┘ └──────┘ └───────┘
            │
            ▼
       ┌─────────┐
       │ Ollama  │
       │  :11434 │
       └─────────┘
```

## Ports Used

- **8000**: TTS Server (Kokoro)
- **8001**: STT Server (Whisper)
- **8002**: VAD Server (Silero)
- **11434**: Ollama (Qwen2.5 LLM)

## Troubleshooting

### Build Fails
If Rust build fails, check the error and ensure all dependencies in Cargo.toml are correct.

### Python Package Installation Fails
- Make sure you have Python 3.8+ installed
- Try installing packages one by one:
  ```batch
  pip install torch torchaudio
  pip install fastapi uvicorn
  pip install soundfile numpy
  pip install kokoro
  pip install openai-whisper
  ```

### Servers Won't Start
- Make sure the ports (8000, 8001, 8002, 11434) are not in use
- Check firewall settings
- Try running servers manually to see error messages

### No Audio Detected
- Check microphone permissions in Windows Settings
- Select correct audio device in AiLingual settings
- Check microphone level in Windows

## Files Created

### Python Servers
- `tts_server.py` - Text-to-Speech (Kokoro)
- `stt_server.py` - Speech-to-Text (Whisper)
- `vad_server.py` - Voice Activity Detection (Silero)

### Rust Application
- `src/` - All Rust source code
- `target/release/ailingual.exe` - Compiled executable (after build)

### Scripts
- `start_ailingual.bat` - One-click startup (RECOMMENDED)
- `AiLingual.bat` - Alternative launcher

### Configuration
- `requirements.txt` - Python dependencies
- `Cargo.toml` - Rust dependencies
- Config stored in: `%APPDATA%\ailingual\config.json`

## Next Steps After Setup

1. Run `start_ailingual.bat`
2. Wait for all services to start (about 30 seconds first time)
3. The GUI will open automatically
4. Start speaking in Japanese or English!
5. The app will:
   - Detect when you start/stop speaking
   - Transcribe your speech
   - Generate an AI response
   - Speak the response back to you

## Performance Tips

- First run will download Whisper models (~3GB)
- GPU acceleration requires CUDA-enabled PyTorch
- Expect 2-3 second latency for full pipeline
- Close other applications for better performance

---

**Need help?** Check the main [README.md](README.md) for more details.
