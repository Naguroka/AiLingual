# AiLingual - Project Instructions for Claude Code

## Overview

Build a local, bilingual Japanese-English voice conversation application for language practice. The app runs entirely offline using local AI models - no API costs.

**Core concept**: User speaks in Japanese or English → App transcribes, responds intelligently, and speaks back in the appropriate language. The conversation text is always displayed so the user can verify what was said/heard.

---

## Critical Requirements

### 1. Language: Rust
- Build the entire application in Rust
- Use appropriate crates for audio, GUI, and ML integration
- Prioritize performance and low latency

### 2. Continuous Listening (NO push-to-talk)
- The app must listen continuously using Voice Activity Detection (VAD)
- Automatically detect when the user starts and stops speaking
- Use Silero VAD or a similar robust VAD model
- Flow: `[Listening] → [Speech detected] → [Recording] → [Silence detected] → [Process] → [Respond] → [Back to Listening]`

### 3. Hardware Target
- NVIDIA RTX 3090 (24GB VRAM)
- AMD Ryzen 9 5950X (16 cores)
- 64GB RAM
- Assume CUDA is available

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                         AiLingual GUI                           │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │                   Conversation Display                    │   │
│  │  [User]: こんにちは、今日はどうですか？                    │   │
│  │  [AI]: こんにちは！元気ですよ。あなたは？                  │   │
│  │  [User]: I'm doing well, thanks for asking!               │   │
│  │  [AI]: Great to hear! Would you like to practice more?    │   │
│  └─────────────────────────────────────────────────────────┘   │
│  ┌─────────────────┐  ┌─────────────────┐  ┌───────────────┐   │
│  │ 🎤 Listening... │  │ 🔊 Volume: ███░░ │  │ ⚙️ Settings   │   │
│  └─────────────────┘  └─────────────────┘  └───────────────┘   │
└─────────────────────────────────────────────────────────────────┘
                              │
        ┌─────────────────────┼─────────────────────┐
        ▼                     ▼                     ▼
   ┌─────────┐          ┌─────────┐          ┌─────────┐
   │   VAD   │ ──────▶  │   STT   │ ──────▶  │   LLM   │
   │ Silero  │          │ Whisper │          │  Ollama │
   └─────────┘          └─────────┘          └─────────┘
                                                   │
                                                   ▼
                                             ┌─────────┐
                                             │   TTS   │
                                             │ Kokoro  │
                                             └─────────┘
```

---

## Component Stack

### Speech-to-Text (STT)
- **Model**: `faster-whisper` large-v3 with INT8 quantization
- **Alternative**: `whisper.cpp` (has Rust bindings via `whisper-rs`)
- **Requirements**:
  - Auto-detect language (Japanese or English)
  - Return both transcription AND detected language
  - ~3GB VRAM

### Large Language Model (LLM)
- **Backend**: Ollama (runs as local server)
- **Model**: `qwen2.5:14b-instruct` (or `qwen2.5:32b-instruct-q4_K_M` for higher quality)
- **Requirements**:
  - Communicate via Ollama's REST API (`http://localhost:11434`)
  - Maintain conversation history for context
  - System prompt for bilingual conversation partner behavior

### Text-to-Speech (TTS)
- **Primary**: Kokoro TTS (82M parameters, extremely fast)
- **Alternative**: Use a Python subprocess for Kokoro if no pure Rust option
- **Requirements**:
  - Select voice based on detected response language
  - Japanese voice for Japanese text
  - English voice for English text
  - Stream audio output while generating

### Voice Activity Detection (VAD)
- **Model**: Silero VAD
- **Requirements**:
  - Continuously monitor microphone input
  - Detect speech start (trigger recording)
  - Detect speech end (trigger processing after ~500-800ms silence)
  - Configurable sensitivity threshold

---

## GUI Requirements

### Framework
Use one of these Rust GUI frameworks (in order of preference):
1. **egui** with `eframe` - Immediate mode, easy, cross-platform
2. **iced** - Elm-inspired, native feel
3. **tauri** - If web UI preferred (HTML/CSS/JS frontend)

### Layout
```
┌────────────────────────────────────────────────────────────┐
│ [Icon] AiLingual                              [─] [□] [×]  │
├────────────────────────────────────────────────────────────┤
│                                                            │
│  ┌──────────────────────────────────────────────────────┐  │
│  │              Conversation History                     │  │
│  │  (Scrollable, shows last N messages)                 │  │
│  │                                                       │  │
│  │  🧑 User: [transcribed text]                         │  │
│  │  🤖 AI: [response text]                              │  │
│  │  ...                                                  │  │
│  └──────────────────────────────────────────────────────┘  │
│                                                            │
│  ┌──────────────────────────────────────────────────────┐  │
│  │  Status: 🎤 Listening... | 🔄 Processing... | 🔊 Speaking │
│  └──────────────────────────────────────────────────────┘  │
│                                                            │
│  ┌─────────────┐  ┌─────────────┐  ┌──────────────────┐   │
│  │ [Mic Level] │  │ [Speaker Vol]│  │ [Settings Gear] │   │
│  │ ████████░░░ │  │ ██████░░░░░ │  │       ⚙️         │   │
│  └─────────────┘  └─────────────┘  └──────────────────┘   │
└────────────────────────────────────────────────────────────┘
```

### Visual States
1. **Listening** (idle): Subtle pulsing mic icon, "Listening..." status
2. **Recording** (speech detected): Bright mic icon, audio waveform visualization, "Recording..."
3. **Processing**: Spinner, "Thinking..."
4. **Speaking**: Speaker icon animated, "Speaking..."

### Settings Panel (modal or sidebar)
- VAD sensitivity slider (0.0 - 1.0)
- Silence duration before processing (300ms - 2000ms)
- TTS voice selection (if multiple available)
- LLM model selection (dropdown of installed Ollama models)
- Audio input device selection
- Audio output device selection
- Conversation history length
- Clear conversation button

---

## System Prompt for LLM

```
You are a bilingual Japanese-English conversation partner helping the user practice languages.

RULES:
1. Detect which language the user is speaking and respond in the SAME language
2. If the user switches languages mid-conversation, follow their lead
3. Keep responses conversational and natural - 1-3 sentences typically
4. Gently correct grammar/vocabulary mistakes by using the correct form naturally in your response
5. If the user makes a mistake, you can briefly note it like "(小さな correction: X → Y)"
6. Be encouraging and supportive
7. Ask follow-up questions to keep conversation flowing
8. Adjust complexity to match the user's apparent level

You are warm, patient, and genuinely interested in helping the user improve.
```

---

## Project Structure

```
ailingual/
├── Cargo.toml
├── README.md
├── assets/
│   ├── icon.ico
│   ├── icon.png
│   └── fonts/
│       └── NotoSansCJK-Regular.ttf
├── src/
│   ├── main.rs                 # Entry point, GUI setup
│   ├── app.rs                  # Main application state and logic
│   ├── audio/
│   │   ├── mod.rs
│   │   ├── capture.rs          # Microphone input handling
│   │   ├── playback.rs         # Speaker output handling
│   │   └── vad.rs              # Voice activity detection
│   ├── ai/
│   │   ├── mod.rs
│   │   ├── stt.rs              # Speech-to-text (Whisper)
│   │   ├── llm.rs              # LLM communication (Ollama)
│   │   └── tts.rs              # Text-to-speech (Kokoro)
│   ├── ui/
│   │   ├── mod.rs
│   │   ├── conversation.rs     # Chat display widget
│   │   ├── status.rs           # Status bar widget
│   │   ├── settings.rs         # Settings panel
│   │   └── waveform.rs         # Audio visualization
│   └── config.rs               # Configuration management
├── models/                      # Downloaded model files (gitignored)
│   ├── silero_vad.onnx
│   └── whisper/
└── scripts/
    ├── setup.sh                # One-click setup script
    └── download_models.sh      # Model downloader
```

---

## Key Rust Crates to Consider

```toml
[dependencies]
# GUI
eframe = "0.28"
egui = "0.28"

# Audio
cpal = "0.15"                    # Cross-platform audio I/O
rodio = "0.18"                   # Audio playback
hound = "3.5"                    # WAV file handling

# ML / AI
whisper-rs = "0.11"              # Whisper.cpp bindings
ort = "2.0"                      # ONNX Runtime for Silero VAD
ndarray = "0.15"                 # Tensor operations

# Async / Networking
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", features = ["json"] }  # For Ollama API

# Utilities
serde = { version = "1", features = ["derive"] }
serde_json = "1"
anyhow = "1"
tracing = "0.1"
tracing-subscriber = "0.3"

# Optional: Python interop for Kokoro TTS if needed
pyo3 = { version = "0.21", features = ["auto-initialize"] }
```

---

## Implementation Notes

### Continuous Listening Loop (Critical)

```rust
// Pseudocode for the main audio processing loop
loop {
    // 1. Capture audio chunk from microphone (e.g., 30ms frames)
    let audio_chunk = microphone.read_chunk();
    
    // 2. Feed to VAD
    let speech_probability = vad.process(&audio_chunk);
    
    // 3. State machine
    match state {
        State::Listening => {
            if speech_probability > threshold {
                state = State::Recording;
                audio_buffer.clear();
                audio_buffer.push(audio_chunk);
            }
        }
        State::Recording => {
            audio_buffer.push(audio_chunk);
            
            if speech_probability < threshold {
                silence_frames += 1;
                if silence_frames > silence_threshold {
                    state = State::Processing;
                    // Spawn async task for STT → LLM → TTS pipeline
                    process_utterance(audio_buffer.clone());
                }
            } else {
                silence_frames = 0;
            }
        }
        State::Processing | State::Speaking => {
            // Optionally: detect interruption (barge-in)
            // Could cancel current TTS and start new recording
        }
    }
}
```

### Ollama API Integration

```rust
// POST to http://localhost:11434/api/chat
#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    stream: bool,
}

#[derive(Serialize, Deserialize)]
struct Message {
    role: String,  // "system", "user", "assistant"
    content: String,
}

async fn chat(client: &Client, messages: Vec<Message>) -> Result<String> {
    let response = client
        .post("http://localhost:11434/api/chat")
        .json(&ChatRequest {
            model: "qwen2.5:14b-instruct".into(),
            messages,
            stream: false,
        })
        .send()
        .await?
        .json::<ChatResponse>()
        .await?;
    
    Ok(response.message.content)
}
```

### TTS Strategy

If pure Rust Kokoro bindings don't exist, use one of these approaches:

1. **Python subprocess**: Shell out to a Python script that runs Kokoro
2. **HTTP microservice**: Run Kokoro as a local FastAPI server, call from Rust
3. **ONNX Runtime**: If Kokoro has ONNX export, use `ort` crate directly

Recommended: Create a small Python FastAPI server for TTS:

```python
# tts_server.py (runs alongside the Rust app)
from fastapi import FastAPI
from kokoro import KPipeline
import soundfile as sf
import io
import base64

app = FastAPI()
tts_ja = KPipeline(lang_code='j')
tts_en = KPipeline(lang_code='a')

@app.post("/synthesize")
async def synthesize(text: str, lang: str = "en"):
    pipeline = tts_ja if lang == "ja" else tts_en
    audio_segments = []
    for _, audio, _ in pipeline(text):
        audio_segments.append(audio.numpy())
    
    full_audio = np.concatenate(audio_segments)
    
    # Return as base64 WAV
    buffer = io.BytesIO()
    sf.write(buffer, full_audio, 24000, format='WAV')
    return {"audio": base64.b64encode(buffer.getvalue()).decode()}
```

Then call from Rust:

```rust
async fn synthesize(text: &str, lang: &str) -> Result<Vec<u8>> {
    let response = client
        .post("http://localhost:8000/synthesize")
        .query(&[("text", text), ("lang", lang)])
        .send()
        .await?
        .json::<TtsResponse>()
        .await?;
    
    Ok(base64::decode(&response.audio)?)
}
```

---

## Setup Script (setup.sh)

Create a setup script that handles all dependencies:

```bash
#!/bin/bash
set -e

echo "🚀 AiLingual Setup"
echo "=================="

# Check for Rust
if ! command -v cargo &> /dev/null; then
    echo "Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source $HOME/.cargo/env
fi

# Check for Ollama
if ! command -v ollama &> /dev/null; then
    echo "Installing Ollama..."
    curl -fsSL https://ollama.com/install.sh | sh
fi

# Pull the LLM model
echo "Pulling Qwen2.5 model (this may take a while)..."
ollama pull qwen2.5:14b-instruct

# Python environment for TTS
echo "Setting up Python TTS server..."
python3 -m venv .venv
source .venv/bin/activate
pip install torch torchaudio --index-url https://download.pytorch.org/whl/cu121
pip install kokoro soundfile misaki[ja] fastapi uvicorn

# Download Whisper model
echo "Downloading Whisper model..."
mkdir -p models/whisper
# whisper-rs will download on first run, or pre-download here

# Download Silero VAD
echo "Downloading Silero VAD..."
mkdir -p models
wget -q -O models/silero_vad.onnx https://github.com/snakers4/silero-vad/raw/master/files/silero_vad.onnx

# Build the Rust application
echo "Building AiLingual..."
cargo build --release

echo ""
echo "✅ Setup complete!"
echo ""
echo "To run AiLingual:"
echo "  1. Start the TTS server: source .venv/bin/activate && python tts_server.py"
echo "  2. In another terminal: ./target/release/ailingual"
```

---

## Icon

The app icon is provided at: `assets/icon.ico` and `assets/icon.png`

Use the icon files from the project folder (they have already been created - look for `ailingual_icon.ico` and `ailingual_icon_512x512.png`).

---

## Testing Checklist

Before considering the app complete, verify:

- [ ] App launches with GUI displaying correctly
- [ ] Microphone input is captured (show live level meter)
- [ ] VAD correctly detects speech start/end
- [ ] Continuous listening works without button press
- [ ] Japanese speech is transcribed correctly
- [ ] English speech is transcribed correctly  
- [ ] Mixed Japanese/English is handled
- [ ] LLM responds appropriately in detected language
- [ ] TTS speaks the response audibly
- [ ] Japanese TTS sounds natural
- [ ] English TTS sounds natural
- [ ] Conversation history displays correctly with both languages
- [ ] Settings panel opens and saves preferences
- [ ] App recovers gracefully from errors (model not loaded, etc.)

---

## Error Handling

The app should gracefully handle:

1. **Ollama not running**: Show "Please start Ollama" message with instructions
2. **Model not downloaded**: Prompt to download, show progress
3. **No microphone**: Show device selection, allow retry
4. **No speakers**: Still show text, offer to save audio
5. **GPU OOM**: Fall back to smaller model or CPU inference
6. **Network timeout to Ollama**: Retry with backoff

---

## Nice-to-Have Features (if time permits)

1. **Conversation export**: Save chat history to text/JSON file
2. **Vocabulary highlighting**: Highlight new/difficult words
3. **Pronunciation feedback**: Compare user audio to TTS output
4. **Lesson mode**: Structured conversation topics
5. **Statistics**: Track practice time, words learned
6. **Hotkey**: Global hotkey to pause/resume listening
7. **Barge-in**: Detect if user starts speaking while AI is talking, interrupt TTS

---

## Summary

Build a Rust application that:
1. **Continuously listens** using Silero VAD (no push-to-talk)
2. **Transcribes speech** using Whisper (auto-detects Japanese/English)
3. **Generates responses** using Qwen2.5 via Ollama
4. **Speaks responses** using Kokoro TTS (matching detected language)
5. **Displays conversation** in a clean GUI with both user and AI text visible

The user should be able to have a natural, flowing conversation in Japanese, English, or a mix of both, with the AI responding appropriately and helping them practice.

Good luck! 🎌🗣️
