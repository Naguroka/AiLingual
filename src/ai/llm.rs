use anyhow::{Result, Context};
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    stream: bool,
}

#[derive(Deserialize)]
struct ChatResponse {
    message: Message,
}

pub struct LanguageModel {
    client: Client,
    base_url: String,
    model: String,
    system_prompt: String,
}

// SAFETY: LanguageModel is always wrapped in Arc<Mutex<>> when shared across threads.
// The reqwest::Client is thread-safe and all fields are Send.
unsafe impl Send for LanguageModel {}

impl LanguageModel {
    pub fn new(base_url: String, model: String) -> Self {
        let system_prompt = r#"You are a bilingual Japanese-English conversation partner helping the user practice languages.

RULES:
1. Detect which language the user is speaking and respond in the SAME language
2. If the user switches languages mid-conversation, follow their lead
3. Keep responses conversational and natural - 1-3 sentences typically
4. Gently correct grammar/vocabulary mistakes by using the correct form naturally in your response
5. If the user makes a mistake, you can briefly note it like "(小さな correction: X → Y)"
6. Be encouraging and supportive
7. Ask follow-up questions to keep conversation flowing
8. Adjust complexity to match the user's apparent level

You are warm, patient, and genuinely interested in helping the user improve."#.to_string();

        Self {
            client: Client::new(),
            base_url,
            model,
            system_prompt,
        }
    }

    pub async fn chat(&self, conversation_history: &[Message]) -> Result<String> {
        let mut messages = vec![Message {
            role: "system".to_string(),
            content: self.system_prompt.clone(),
        }];

        messages.extend_from_slice(conversation_history);

        let request = ChatRequest {
            model: self.model.clone(),
            messages,
            stream: false,
        };

        tracing::debug!("Sending request to Ollama: {:?}", request);

        let url = format!("{}/api/chat", self.base_url);
        let response = self
            .client
            .post(&url)
            .json(&request)
            .send()
            .await
            .context("Failed to send request to Ollama")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(anyhow::anyhow!(
                "Ollama API error {}: {}",
                status,
                body
            ));
        }

        let chat_response: ChatResponse = response
            .json()
            .await
            .context("Failed to parse Ollama response")?;

        tracing::info!("LLM response: {}", chat_response.message.content);

        Ok(chat_response.message.content)
    }

    pub async fn check_connection(&self) -> Result<bool> {
        let url = format!("{}/api/tags", self.base_url);
        match self.client.get(&url).send().await {
            Ok(response) => Ok(response.status().is_success()),
            Err(_) => Ok(false),
        }
    }

    pub async fn list_models(&self) -> Result<Vec<String>> {
        let url = format!("{}/api/tags", self.base_url);
        let response = self.client.get(&url).send().await?;

        #[derive(Deserialize)]
        struct TagsResponse {
            models: Vec<ModelInfo>,
        }

        #[derive(Deserialize)]
        struct ModelInfo {
            name: String,
        }

        let tags: TagsResponse = response.json().await?;
        Ok(tags.models.into_iter().map(|m| m.name).collect())
    }

    pub fn set_system_prompt(&mut self, prompt: String) {
        self.system_prompt = prompt;
    }

    pub fn set_model(&mut self, model: String) {
        self.model = model;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_ollama_connection() {
        let llm = LanguageModel::new(
            "http://localhost:11434".to_string(),
            "qwen2.5:14b-instruct".to_string(),
        );

        match llm.check_connection().await {
            Ok(connected) => println!("Ollama connected: {}", connected),
            Err(e) => println!("Connection check failed: {}", e),
        }
    }
}
