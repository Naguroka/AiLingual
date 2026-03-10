use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    // VAD settings
    pub vad_threshold: f32,
    pub silence_duration_ms: u32,

    // Audio settings
    pub input_device: Option<String>,
    pub output_device: Option<String>,
    pub sample_rate: u32,

    // AI settings
    pub ollama_url: String,
    pub llm_model: String,
    pub stt_server_url: String,
    pub tts_server_url: String,
    pub vad_server_url: String,
    pub preferred_voice: String,  // "female" or "male"

    // UI settings
    pub conversation_history_length: usize,
    pub show_timestamps: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            vad_threshold: 0.5,
            silence_duration_ms: 800,
            input_device: None,
            output_device: None,
            sample_rate: 16000,
            ollama_url: "http://localhost:11434".to_string(),
            llm_model: "qwen2.5:14b-instruct".to_string(),
            stt_server_url: "http://localhost:8001".to_string(),
            tts_server_url: "http://localhost:8000".to_string(),
            vad_server_url: "http://localhost:8002".to_string(),
            preferred_voice: "female".to_string(),
            conversation_history_length: 50,
            show_timestamps: false,
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;
        if path.exists() {
            let contents = std::fs::read_to_string(&path)?;
            Ok(serde_json::from_str(&contents)?)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let contents = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, contents)?;
        Ok(())
    }

    fn config_path() -> Result<PathBuf> {
        let mut path = dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("Failed to get config directory"))?;
        path.push("ailingual");
        path.push("config.json");
        Ok(path)
    }
}
