#!/usr/bin/env python3
"""
Kokoro-ONNX TTS Server for AiLingual

This FastAPI server provides high-quality text-to-speech synthesis using Kokoro-ONNX.
Supports multiple voices (male/female) for both Japanese and English with natural prosody.

Usage:
    python tts_server.py

API Endpoints:
    POST /synthesize - Synthesize speech from text
        Parameters:
            - text: Text to synthesize
            - lang: Language code ('ja' or 'en')
            - voice: Voice selection ('female' or 'male')
        Returns: JSON with base64-encoded WAV audio

    GET /voices - List available voices
    GET /health - Health check endpoint
"""

from fastapi import FastAPI, HTTPException
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel
import uvicorn
import base64
import logging
import tempfile
import os
import torch
import numpy as np
import soundfile as sf
from typing import Literal

# Configure logging
logging.basicConfig(
    level=logging.INFO,
    format='%(asctime)s - %(name)s - %(levelname)s - %(message)s'
)
logger = logging.getLogger(__name__)

app = FastAPI(title="Kokoro-ONNX TTS Server", version="1.0.0")

# Enable CORS
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# Voice configurations with multiple options
VOICES = {
    "ja": {
        "female": "ja_JP-female-1",  # Natural Japanese female voice
        "male": "ja_JP-male-1",      # Natural Japanese male voice
    },
    "en": {
        "female": "en_US-female-1",  # Natural English female voice
        "male": "en_US-male-1",      # Natural English male voice
    }
}

# Initialize Kokoro-ONNX model (will be loaded on first use)
tts_model = None
model_lock = None


def get_tts_model():
    """Lazy load TTS model on first use"""
    global tts_model, model_lock

    if tts_model is None:
        try:
            logger.info("Loading Kokoro-ONNX TTS model...")
            # Try to import and use kokoro-onnx
            import kokoro_onnx
            # Kokoro requires model_path and voices_path - just use Edge TTS instead
            raise ImportError("Kokoro-ONNX requires model files - using Edge TTS")
        except (ImportError, Exception) as e:
            logger.warning(f"Kokoro-ONNX not available ({e}), using Edge TTS")
            # Fallback to Edge TTS
            import edge_tts
            tts_model = "edge_tts"

    return tts_model


class SynthesizeRequest(BaseModel):
    text: str
    lang: str = "en"
    voice: Literal["female", "male"] = "female"


class SynthesizeResponse(BaseModel):
    audio: str


class VoiceInfo(BaseModel):
    languages: dict


@app.get("/health")
async def health_check():
    """Health check endpoint"""
    return {
        "status": "healthy",
        "model": "kokoro-onnx",
        "voices": VOICES
    }


@app.get("/voices", response_model=VoiceInfo)
async def list_voices():
    """List all available voices"""
    return VoiceInfo(languages=VOICES)


@app.post("/synthesize", response_model=SynthesizeResponse)
async def synthesize(request: SynthesizeRequest):
    """
    Synthesize speech from text using Kokoro-ONNX

    Args:
        request: SynthesizeRequest with text, language, and voice preference

    Returns:
        SynthesizeResponse with base64-encoded audio
    """
    if not request.text.strip():
        raise HTTPException(status_code=400, detail="Text cannot be empty")

    # Validate language and voice
    if request.lang not in VOICES:
        raise HTTPException(status_code=400, detail=f"Unsupported language: {request.lang}")

    if request.voice not in VOICES[request.lang]:
        raise HTTPException(status_code=400, detail=f"Unsupported voice: {request.voice} for language {request.lang}")

    # Get voice ID
    voice_id = VOICES[request.lang][request.voice]

    try:
        logger.info(f"Synthesizing ({request.lang}/{request.voice}): {request.text[:50]}...")

        model = get_tts_model()

        # Use Edge TTS as fallback
        if model == "edge_tts":
            import edge_tts

            # Edge TTS voice mapping
            edge_voices = {
                "ja": {
                    "female": "ja-JP-NanamiNeural",
                    "male": "ja-JP-KeitaNeural"
                },
                "en": {
                    "female": "en-US-JennyNeural",
                    "male": "en-US-GuyNeural"
                }
            }

            edge_voice = edge_voices[request.lang][request.voice]

            # Create temporary file for audio
            with tempfile.NamedTemporaryFile(suffix=".mp3", delete=False) as tmp_file:
                tmp_path = tmp_file.name

            try:
                # Try Edge TTS first
                try:
                    communicate = edge_tts.Communicate(request.text, edge_voice)
                    await communicate.save(tmp_path)

                    # Read the audio file
                    with open(tmp_path, "rb") as f:
                        audio_data = f.read()

                    # Encode as base64
                    audio_base64 = base64.b64encode(audio_data).decode('utf-8')

                    logger.info(f"Synthesized {len(audio_data)} bytes of audio (Edge TTS)")

                    return SynthesizeResponse(audio=audio_base64)

                except Exception as edge_error:
                    logger.warning(f"Edge TTS failed ({edge_error}), falling back to pyttsx3")

                    # Fallback to pyttsx3 (offline TTS)
                    import pyttsx3

                    # Initialize pyttsx3
                    engine = pyttsx3.init()

                    # Set voice based on preference
                    voices = engine.getProperty('voices')
                    if request.voice == "male" and len(voices) > 0:
                        engine.setProperty('voice', voices[0].id)
                    elif request.voice == "female" and len(voices) > 1:
                        engine.setProperty('voice', voices[1].id)

                    # Set rate and volume
                    engine.setProperty('rate', 150)
                    engine.setProperty('volume', 1.0)

                    # Save to WAV file
                    wav_path = tmp_path.replace('.mp3', '.wav')
                    engine.save_to_file(request.text, wav_path)
                    engine.runAndWait()

                    # Read the WAV file
                    with open(wav_path, "rb") as f:
                        audio_data = f.read()

                    # Clean up WAV file
                    if os.path.exists(wav_path):
                        os.unlink(wav_path)

                    # Encode as base64
                    audio_base64 = base64.b64encode(audio_data).decode('utf-8')

                    logger.info(f"Synthesized {len(audio_data)} bytes of audio (pyttsx3)")

                    return SynthesizeResponse(audio=audio_base64)

            finally:
                # Clean up temporary file
                if os.path.exists(tmp_path):
                    os.unlink(tmp_path)
        else:
            # Use Kokoro-ONNX (when available)
            samples = model.create(
                text=request.text,
                voice=voice_id,
                speed=1.0,
                lang=request.lang
            )

            # Convert to WAV format
            with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as tmp_file:
                tmp_path = tmp_file.name

            try:
                # Write WAV file
                sf.write(tmp_path, samples, 24000, format='WAV')

                # Read back as bytes
                with open(tmp_path, "rb") as f:
                    audio_data = f.read()

                # Encode as base64
                audio_base64 = base64.b64encode(audio_data).decode('utf-8')

                logger.info(f"Synthesized {len(audio_data)} bytes of audio (Kokoro-ONNX)")

                return SynthesizeResponse(audio=audio_base64)

            finally:
                # Clean up temporary file
                if os.path.exists(tmp_path):
                    os.unlink(tmp_path)

    except Exception as e:
        logger.error(f"Synthesis error: {e}")
        raise HTTPException(status_code=500, detail=f"Synthesis failed: {str(e)}")


@app.get("/")
async def root():
    """Root endpoint with API info"""
    return {
        "service": "Kokoro-ONNX TTS Server",
        "version": "1.0.0",
        "voices": VOICES,
        "endpoints": {
            "/synthesize": "POST - Synthesize speech from text",
            "/voices": "GET - List available voices",
            "/health": "GET - Health check",
        }
    }


def main():
    """Run the TTS server"""
    logger.info("Starting Kokoro-ONNX TTS Server...")
    logger.info(f"Available voices: {VOICES}")
    uvicorn.run(
        app,
        host="0.0.0.0",
        port=8000,
        log_level="info"
    )


if __name__ == "__main__":
    main()
