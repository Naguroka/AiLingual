use anyhow::{Result, Context};
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct SynthesizeRequest {
    text: String,
    lang: String,
    voice: String,  // "female" or "male"
}

#[derive(Deserialize)]
struct SynthesizeResponse {
    audio: String, // base64-encoded WAV data
}

pub struct TextToSpeech {
    client: Client,
    server_url: String,
    preferred_voice: String,  // "female" or "male"
}

// SAFETY: TextToSpeech is always wrapped in Arc<Mutex<>> when shared across threads.
// The reqwest::Client is thread-safe and all fields are Send.
unsafe impl Send for TextToSpeech {}

impl TextToSpeech {
    pub fn new(server_url: String) -> Self {
        Self {
            client: Client::new(),
            server_url,
            preferred_voice: "female".to_string(),  // Default to female voice
        }
    }

    pub fn set_voice(&mut self, voice: &str) {
        self.preferred_voice = voice.to_string();
    }

    pub fn get_voice(&self) -> &str {
        &self.preferred_voice
    }

    pub async fn synthesize(&self, text: &str, language: &str) -> Result<Vec<u8>> {
        tracing::debug!("Synthesizing speech for text ({}): {}", language, text);

        let lang_code = match language {
            "ja" | "japanese" => "ja",
            "en" | "english" => "en",
            _ => "en", // Default to English
        };

        let url = format!("{}/synthesize", self.server_url);
        let request = SynthesizeRequest {
            text: text.to_string(),
            lang: lang_code.to_string(),
            voice: self.preferred_voice.clone(),
        };

        let response = self
            .client
            .post(&url)
            .json(&request)
            .send()
            .await
            .context("Failed to send TTS request")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(anyhow::anyhow!(
                "TTS API error {}: {}",
                status,
                body
            ));
        }

        let tts_response: SynthesizeResponse = response
            .json()
            .await
            .context("Failed to parse TTS response")?;

        let audio_data = base64::decode(&tts_response.audio)
            .context("Failed to decode base64 audio")?;

        tracing::info!("Synthesized {} bytes of audio", audio_data.len());

        Ok(audio_data)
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
    async fn test_tts_connection() {
        let tts = TextToSpeech::new("http://localhost:8000".to_string());

        match tts.check_connection().await {
            Ok(connected) => println!("TTS server connected: {}", connected),
            Err(e) => println!("TTS connection check failed: {}", e),
        }
    }
}
