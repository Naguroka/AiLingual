use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use reqwest::Client;

#[derive(Serialize)]
struct VadRequest {
    audio: String,  // base64-encoded float32 samples
    sample_rate: u32,
}

#[derive(Deserialize)]
struct VadResponse {
    speech_probability: f32,
    is_speech: bool,
}

pub struct VoiceActivityDetector {
    client: Client,
    server_url: String,
    threshold: f32,
    sample_rate: u32,
    window_size_samples: usize,
}

impl VoiceActivityDetector {
    pub fn new(server_url: String, threshold: f32, sample_rate: u32) -> Result<Self> {
        tracing::info!("Initializing VAD client for {}", server_url);

        // Window size for 16kHz: 512 samples (32ms)
        let window_size_samples = match sample_rate {
            8000 => 256,
            16000 => 512,
            _ => 512,
        };

        Ok(Self {
            client: Client::new(),
            server_url,
            threshold,
            sample_rate,
            window_size_samples,
        })
    }

    pub async fn process_chunk(&self, audio: &[f32]) -> Result<f32> {
        // Convert audio to base64
        let audio_bytes: &[u8] = unsafe {
            std::slice::from_raw_parts(
                audio.as_ptr() as *const u8,
                audio.len() * std::mem::size_of::<f32>()
            )
        };
        let audio_base64 = base64::encode(audio_bytes);

        let request = VadRequest {
            audio: audio_base64,
            sample_rate: self.sample_rate,
        };

        let url = format!("{}/detect", self.server_url);
        let response = self
            .client
            .post(&url)
            .json(&request)
            .send()
            .await
            .context("Failed to send VAD request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(anyhow::anyhow!("VAD API error {}: {}", status, body));
        }

        let vad_response: VadResponse = response
            .json()
            .await
            .context("Failed to parse VAD response")?;

        Ok(vad_response.speech_probability)
    }

    pub async fn is_speech(&self, audio: &[f32]) -> Result<bool> {
        let prob = self.process_chunk(audio).await?;
        Ok(prob >= self.threshold)
    }

    pub fn window_size(&self) -> usize {
        self.window_size_samples
    }

    pub fn set_threshold(&mut self, threshold: f32) {
        self.threshold = threshold.clamp(0.0, 1.0);
    }

    pub fn threshold(&self) -> f32 {
        self.threshold
    }

    pub async fn check_connection(&self) -> Result<bool> {
        let url = format!("{}/health", self.server_url);
        match self.client.get(&url).send().await {
            Ok(response) => Ok(response.status().is_success()),
            Err(_) => Ok(false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_vad_connection() {
        let vad = VoiceActivityDetector::new(
            "http://localhost:8002".to_string(),
            0.5,
            16000
        ).unwrap();

        match vad.check_connection().await {
            Ok(connected) => println!("VAD connected: {}", connected),
            Err(e) => println!("VAD connection check failed: {}", e),
        }
    }
}
