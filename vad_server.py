#!/usr/bin/env python3
"""
Voice Activity Detection Server for AiLingual using Silero VAD

This FastAPI server provides voice activity detection to determine if audio contains speech.

Usage:
    python vad_server.py

API Endpoints:
    POST /detect - Detect voice activity in audio
        Parameters:
            - audio: Base64-encoded audio samples (float32)
            - sample_rate: Sample rate (default: 16000)
        Returns: JSON with speech probability

    GET /health - Health check endpoint
"""

from fastapi import FastAPI, HTTPException
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel
import uvicorn
import base64
import numpy as np
import logging
import torch

# Configure logging
logging.basicConfig(
    level=logging.INFO,
    format='%(asctime)s - %(name)s - %(levelname)s - %(message)s'
)
logger = logging.getLogger(__name__)

app = FastAPI(title="Silero VAD Server", version="1.0.0")

# Enable CORS
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# Global VAD model
vad_model = None
vad_utils = None


class VadRequest(BaseModel):
    audio: str  # base64-encoded float32 samples
    sample_rate: int = 16000


class VadResponse(BaseModel):
    speech_probability: float
    is_speech: bool


def initialize_vad():
    """Initialize Silero VAD model"""
    global vad_model, vad_utils

    try:
        logger.info("Initializing Silero VAD model...")

        # Load Silero VAD
        model, utils = torch.hub.load(
            repo_or_dir='snakers4/silero-vad',
            model='silero_vad',
            force_reload=False,
            onnx=False
        )

        vad_model = model
        vad_utils = utils

        logger.info("Silero VAD model loaded successfully")

    except Exception as e:
        logger.error(f"Failed to initialize VAD model: {e}")
        logger.error("Make sure torch is installed: pip install torch")
        raise


@app.on_event("startup")
async def startup_event():
    """Initialize VAD on server startup"""
    initialize_vad()


@app.get("/health")
async def health_check():
    """Health check endpoint"""
    if vad_model is None:
        raise HTTPException(status_code=503, detail="VAD model not initialized")
    return {"status": "healthy", "model": "silero-vad"}


@app.post("/detect", response_model=VadResponse)
async def detect_voice_activity(request: VadRequest):
    """
    Detect voice activity in audio

    Args:
        request: VadRequest with base64-encoded audio

    Returns:
        VadResponse with speech probability
    """
    if vad_model is None:
        raise HTTPException(status_code=503, detail="VAD model not initialized")

    try:
        # Decode base64 audio
        audio_bytes = base64.b64decode(request.audio)

        # Convert bytes to float32 numpy array
        audio_data = np.frombuffer(audio_bytes, dtype=np.float32)

        # Convert to torch tensor
        audio_tensor = torch.from_numpy(audio_data)

        logger.debug(f"Processing {len(audio_data)} samples at {request.sample_rate}Hz")

        # Get speech probability
        speech_prob = vad_model(audio_tensor, request.sample_rate).item()

        # Default threshold
        is_speech = speech_prob >= 0.5

        logger.debug(f"Speech probability: {speech_prob:.3f}")

        return VadResponse(
            speech_probability=speech_prob,
            is_speech=is_speech
        )

    except Exception as e:
        logger.error(f"VAD detection error: {e}")
        raise HTTPException(status_code=500, detail=f"Detection failed: {str(e)}")


@app.get("/")
async def root():
    """Root endpoint with API info"""
    return {
        "service": "Silero VAD Server",
        "version": "1.0.0",
        "endpoints": {
            "/detect": "POST - Detect voice activity",
            "/health": "GET - Health check",
        }
    }


def main():
    """Run the VAD server"""
    logger.info("Starting Silero VAD Server...")
    uvicorn.run(
        app,
        host="0.0.0.0",
        port=8002,
        log_level="info"
    )


if __name__ == "__main__":
    main()
