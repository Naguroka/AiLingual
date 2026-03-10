use anyhow::{Result, Context};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use hound::WavWriter;
use std::io::Cursor;

#[derive(Debug, Clone)]
pub struct TranscriptionResult {
    pub text: String,
    pub language: String,
    pub confidence: f32,
}

#[derive(Serialize)]
struct TranscribeRequest {
    audio: String,  // base64-encoded WAV
}

#[derive(Deserialize)]
struct TranscribeResponse {
    text: String,
    language: String,
    confidence: f32,
}

pub struct SpeechToText {
    client: Client,
    server_url: String,
}

// SAFETY: SpeechToText is always wrapped in Arc<Mutex<>> when shared across threads.
// The reqwest::Client is thread-safe and all fields are Send.
unsafe impl Send for SpeechToText {}

impl SpeechToText {
    pub fn new(server_url: String) -> Result<Self> {
        tracing::info!("Initializing STT client for {}", server_url);

        Ok(Self {
            client: Client::new(),
            server_url,
        })
    }

    pub async fn transcribe(&self, audio: &[f32]) -> Result<TranscriptionResult> {
        tracing::debug!("Transcribing {} audio samples", audio.len());

        // Convert audio to WAV format
        let wav_data = self.samples_to_wav(audio, 16000)?;

        // Encode as base64
        let audio_base64 = base64::encode(&wav_data);

        let request = TranscribeRequest {
            audio: audio_base64,
        };

        let url = format!("{}/transcribe", self.server_url);
        let response = self
            .client
            .post(&url)
            .json(&request)
            .send()
            .await
            .context("Failed to send STT request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(anyhow::anyhow!("STT API error {}: {}", status, body));
        }

        let stt_response: TranscribeResponse = response
            .json()
            .await
            .context("Failed to parse STT response")?;

        tracing::info!("Transcribed ({}): {}", stt_response.language, stt_response.text);

        Ok(TranscriptionResult {
            text: stt_response.text,
            language: stt_response.language,
            confidence: stt_response.confidence,
        })
    }

    fn samples_to_wav(&self, samples: &[f32], sample_rate: u32) -> Result<Vec<u8>> {
        use hound::WavSpec;

        let spec = WavSpec {
            channels: 1,
            sample_rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };

        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = WavWriter::new(&mut cursor, spec)?;

            for &sample in samples {
                let sample_i16 = (sample * i16::MAX as f32) as i16;
                writer.write_sample(sample_i16)?;
            }

            writer.finalize()?;
        }

        Ok(cursor.into_inner())
    }

    pub fn convert_to_16khz(&self, audio: &[f32], original_sample_rate: u32) -> Vec<f32> {
        if original_sample_rate == 16000 {
            return audio.to_vec();
        }

        // Simple linear interpolation resampling
        let ratio = original_sample_rate as f64 / 16000.0;
        let new_length = (audio.len() as f64 / ratio) as usize;
        let mut resampled = Vec::with_capacity(new_length);

        for i in 0..new_length {
            let src_index = (i as f64 * ratio) as usize;
            if src_index < audio.len() {
                resampled.push(audio[src_index]);
            }
        }

        resampled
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
    async fn test_stt_connection() {
        let stt = SpeechToText::new("http://localhost:8001".to_string()).unwrap();

        match stt.check_connection().await {
            Ok(connected) => println!("STT connected: {}", connected),
            Err(e) => println!("STT connection check failed: {}", e),
        }
    }
}
