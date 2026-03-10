# AiLingual

A low latency, real time AI language translation and text to speech system. It uses a high performance Rust backend for audio streaming through WebSockets, with Python inference servers for Speech to Text, Language Generation, and Text to Speech processing.

## Features

- Real time, bidirectional audio streaming via WebSockets
- High performance Rust engine for managing audio buffers and network communication
- Python inference services for modular AI processing
- Integrated VAD (Voice Activity Detection) to control processing cycles
- Local processing pipeline (STT -> LLM Translation -> TTS)

## Tech Stack

- Rust (backend server, WebSocket handling, audio streaming)
- Python (AI inference services)
- PyTorch
- Whisper (Speech to Text)
- Bark / XTTS / custom models (Text to Speech)
- React / JS (client interface)

## Prerequisites

- Rust toolchain (Cargo)
- Python 3.10+
- CUDA compatible GPU
- Appropriate AI models downloaded to the `models/` directory

## Installation

1. Clone this repository:
```bash
git clone https://github.com/Naguroka/AiLingual.git
cd AiLingual
```

2. Set up the Rust backend:
```bash
cd backend
cargo build --release
```

3. Set up the Python inference servers:
```bash
cd ../inference
python -m venv .venv
source .venv/bin/activate  # or .venv\Scripts\activate on Windows
pip install -r requirements.txt
```

## Usage

1. Start the Python inference services:
```bash
cd inference
python server.py
```

2. Start the Rust WebSocket backend:
```bash
cd backend
cargo run --release
```

3. Connect via the frontend client to begin real time translation.

## Architecture

The system is decoupled to maximize performance. The Rust backend handles raw audio I/O and client connections with minimal overhead, while offloading heavy tensor computations to specialized, persistent Python workers over local networking.
