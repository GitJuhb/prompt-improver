use anyhow::{Result, anyhow};
use garde::Validate;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use crate::config::Config;

#[derive(Debug, Serialize)]
struct ApiRequest {
    model: String,
    messages: Vec<Message>,
    max_tokens: u32,
    temperature: f32,
    system: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct ApiResponse {
    content: Vec<Content>,
    usage: Usage,
}

#[derive(Debug, Deserialize)]
struct Content {
    text: String,
}

#[derive(Debug, Deserialize)]
struct Usage {
    input_tokens: u32,
    output_tokens: u32,
}

#[derive(Debug, Clone, Validate)]
pub struct PromptRequest {
    #[garde(length(min = 1, max = 100000))]
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct ImprovedPrompt {
    pub improved: String,
    pub input_tokens: u32,
    pub output_tokens: u32,
}

#[derive(Clone)]
pub struct AnthropicClient {
    client: Client,
    config: Config,
}

impl AnthropicClient {
    pub fn new(config: Config) -> Result<Self> {
        // Validate API key format
        if !config.api_key.starts_with("sk-ant-api") {
            return Err(anyhow!("Invalid API key format. Should start with 'sk-ant-api'"));
        }
        
        if config.api_key.contains(|c: char| c.is_control() || c == '\n' || c == '\r') {
            return Err(anyhow!("API key contains invalid characters (newlines/control chars)"));
        }
        
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()?;
        
        Ok(Self { client, config })
    }

    pub async fn improve_prompt(&self, prompt: &str) -> Result<ImprovedPrompt> {
        // Validate input
        let request = PromptRequest {
            text: prompt.to_string(),
        };
        request.validate()?;

        // Build API request
        let api_request = ApiRequest {
            model: self.config.model.clone(),
            messages: vec![
                Message {
                    role: "user".to_string(),
                    content: prompt.to_string(),
                }
            ],
            max_tokens: self.config.max_tokens,
            temperature: self.config.temperature,
            system: self.config.system_prompt.clone(),
        };

        // Make API call
        let response = self.client
            .post(&self.config.api_url)
            .header("x-api-key", &self.config.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&api_request)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(anyhow!("API error: {}", error_text));
        }

        let api_response: ApiResponse = response.json().await?;
        
        let improved_text = api_response
            .content
            .first()
            .ok_or_else(|| anyhow!("No response content"))?
            .text
            .clone();

        Ok(ImprovedPrompt {
            improved: improved_text,
            input_tokens: api_response.usage.input_tokens,
            output_tokens: api_response.usage.output_tokens,
        })
    }

}