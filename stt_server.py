#!/usr/bin/env python3
"""
Speech-to-Text Server for AiLingual using Whisper

This FastAPI server provides speech-to-text transcription with automatic language detection.
Supports Japanese and English.

Usage:
    python stt_server.py

API Endpoints:
    POST /transcribe - Transcribe audio to text
        Parameters:
            - audio: Base64-encoded WAV audio data
        Returns: JSON with transcription text and detected language

    GET /health - Health check endpoint
"""

from fastapi import FastAPI, HTTPException
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel
import uvicorn
import base64
import io
import numpy as np
import soundfile as sf
import logging
import tempfile
import os

# Configure logging
logging.basicConfig(
    level=logging.INFO,
    format='%(asctime)s - %(name)s - %(levelname)s - %(message)s'
)
logger = logging.getLogger(__name__)

app = FastAPI(title="Whisper STT Server", version="1.0.0")

# Enable CORS
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# Global Whisper model
whisper_model = None


class TranscribeRequest(BaseModel):
    audio: str  # base64-encoded WAV


class TranscribeResponse(BaseModel):
    text: str
    language: str
    confidence: float = 1.0


def initialize_whisper():
    """Initialize Whisper model"""
    global whisper_model

    try:
        logger.info("Initializing Whisper model...")

        # Try faster-whisper first (faster inference)
        try:
            from faster_whisper import WhisperModel

            logger.info("Loading faster-whisper large-v3 model...")
            # Use CPU for compatibility, GPU if available
            whisper_model = WhisperModel(
                "large-v3",
                device="cpu",  # Change to "cuda" if you have GPU
                compute_type="int8"
            )
            logger.info("faster-whisper model loaded successfully")
            return

        except ImportError:
            logger.warning("faster-whisper not available, falling back to openai-whisper")

        # Fallback to standard whisper
        import whisper

        logger.info("Loading OpenAI Whisper base model...")
        whisper_model = whisper.load_model("base")
        logger.info("Whisper model loaded successfully")

    except Exception as e:
        logger.error(f"Failed to initialize Whisper model: {e}")
        logger.error("Make sure to install: pip install openai-whisper OR pip install faster-whisper")
        raise


@app.on_event("startup")
async def startup_event():
    """Initialize Whisper on server startup"""
    initialize_whisper()


@app.get("/health")
async def health_check():
    """Health check endpoint"""
    if whisper_model is None:
        raise HTTPException(status_code=503, detail="Whisper model not initialized")
    return {"status": "healthy", "model": "whisper"}


@app.post("/transcribe", response_model=TranscribeResponse)
async def transcribe(request: TranscribeRequest):
    """
    Transcribe audio to text

    Args:
        request: TranscribeRequest with base64-encoded WAV audio

    Returns:
        TranscribeResponse with transcription and detected language
    """
    if whisper_model is None:
        raise HTTPException(status_code=503, detail="Whisper model not initialized")

    try:
        # Decode base64 audio
        audio_bytes = base64.b64decode(request.audio)

        # Load audio from bytes
        audio_data, sample_rate = sf.read(io.BytesIO(audio_bytes))

        # Ensure mono
        if len(audio_data.shape) > 1:
            audio_data = audio_data.mean(axis=1)

        # Normalize to float32
        audio_data = audio_data.astype(np.float32)

        logger.info(f"Transcribing audio: {len(audio_data)} samples at {sample_rate}Hz")

        # Transcribe based on model type
        if hasattr(whisper_model, 'transcribe') and callable(getattr(whisper_model, 'transcribe', None)):
            # faster-whisper
            segments, info = whisper_model.transcribe(
                audio_data,
                language=None,  # Auto-detect
                task="transcribe"
            )

            # Collect all segments
            text = " ".join([segment.text for segment in segments]).strip()
            language = info.language

        else:
            # OpenAI whisper - save to temp file
            with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as tmp:
                tmp_path = tmp.name
                sf.write(tmp_path, audio_data, sample_rate)

            try:
                result = whisper_model.transcribe(tmp_path, language=None)
                text = result["text"].strip()
                language = result.get("language", "unknown")
            finally:
                os.unlink(tmp_path)

        # Map language codes
        language_map = {
            "ja": "ja",
            "japanese": "ja",
            "en": "en",
            "english": "en"
        }
        language = language_map.get(language.lower(), language)

        logger.info(f"Transcribed ({language}): {text[:100]}...")

        return TranscribeResponse(
            text=text,
            language=language,
            confidence=1.0
        )

    except Exception as e:
        logger.error(f"Transcription error: {e}")
        raise HTTPException(status_code=500, detail=f"Transcription failed: {str(e)}")


@app.get("/")
async def root():
    """Root endpoint with API info"""
    return {
        "service": "Whisper STT Server",
        "version": "1.0.0",
        "endpoints": {
            "/transcribe": "POST - Transcribe audio to text",
            "/health": "GET - Health check",
        }
    }


def main():
    """Run the STT server"""
    logger.info("Starting Whisper STT Server...")
    uvicorn.run(
        app,
        host="0.0.0.0",
        port=8001,
        log_level="info"
    )


if __name__ == "__main__":
    main()
