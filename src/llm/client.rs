#![allow(dead_code, unused_imports)]
use crate::llm::LlmError;
use openrouter_rs::api::chat::{ChatCompletionRequest, Message as OMessage};
use openrouter_rs::types::Role;
use openrouter_rs::OpenRouterClient;
use rust_decimal::Decimal;
use std::str::FromStr;

/// Token usage returned by the LLM provider.
#[derive(Debug, Clone, Default)]
pub struct TokenUsage {
    pub input_tokens: u32,
    pub output_tokens: u32,
    /// Dollar cost as decimal.
    pub cost_usd: Decimal,
}

/// A completed LLM response.
#[derive(Debug, Clone)]
pub struct LlmResponse {
    pub content: String,
    pub usage: TokenUsage,
}

/// Wrapper around `openrouter-rs` for the simulator.
pub struct LlmClient {
    inner: OpenRouterClient,
    model: String,
    timeout_secs: u64,
}

impl LlmClient {
    /// Construct a new client.
    pub fn new(api_key: &str, model: &str, timeout_secs: u64) -> Result<Self, LlmError> {
        let inner = OpenRouterClient::builder()
            .api_key(api_key)
            .http_referer("https://github.com/techflow-simulator")
            .x_title("TechFlow Dev Team Simulator")
            .build()
            .map_err(|e| LlmError::ConfigError(e.to_string()))?;
        Ok(Self {
            inner,
            model: model.to_string(),
            timeout_secs,
        })
    }

    /// Send a single chat completion request.
    /// `system_prompt` is the persona system prompt.
    /// `conversation` is the ordered history of messages as (role, content) pairs.
    pub async fn complete(
        &self,
        system_prompt: &str,
        conversation: &[(&str, &str)],
    ) -> Result<LlmResponse, LlmError> {
        let mut messages: Vec<OMessage> = vec![OMessage::new(Role::System, system_prompt)];
        for (role, content) in conversation {
            let r = match *role {
                "user" => Role::User,
                "assistant" => Role::Assistant,
                _ => Role::User,
            };
            messages.push(OMessage::new(r, *content));
        }

        let request = ChatCompletionRequest::builder()
            .model(&self.model)
            .messages(messages)
            .build()
            .map_err(|e| LlmError::ConfigError(e.to_string()))?;

        // Apply timeout around the API call
        let result = tokio::time::timeout(
            std::time::Duration::from_secs(self.timeout_secs),
            self.inner.chat().create(&request),
        )
        .await;

        match result {
            Err(_) => Err(LlmError::Timeout {
                secs: self.timeout_secs,
            }),
            Ok(Err(e)) => {
                let msg = e.to_string();
                if msg.contains("429") || msg.to_lowercase().contains("rate") {
                    Err(LlmError::RateLimited)
                } else {
                    Err(LlmError::ApiError(msg))
                }
            }
            Ok(Ok(response)) => {
                let content = response
                    .choices
                    .first()
                    .and_then(|c| c.content())
                    .map(|s| s.to_string())
                    .unwrap_or_default();

                let (input_tokens, output_tokens) = response
                    .usage
                    .map(|u| (u.prompt_tokens, u.completion_tokens))
                    .unwrap_or((0, 0));

                let cost_usd = estimate_cost(input_tokens, output_tokens, &self.model);

                Ok(LlmResponse {
                    content,
                    usage: TokenUsage {
                        input_tokens,
                        output_tokens,
                        cost_usd,
                    },
                })
            }
        }
    }
}

/// Simple cost estimation based on model tier.
/// In production this would come from OpenRouter's usage metadata.
fn estimate_cost(input_tokens: u32, output_tokens: u32, model: &str) -> Decimal {
    // Rough USD pricing per 1M tokens
    let (input_rate, output_rate) = if model.contains("gpt-4") {
        (10.0_f64, 30.0_f64)
    } else if model.contains("claude-3.5") || model.contains("claude-3-5") {
        (3.0_f64, 15.0_f64)
    } else if model.contains("claude-3") {
        (15.0_f64, 75.0_f64)
    } else {
        // Default / haiku tier
        (0.25_f64, 1.25_f64)
    };

    let input_cost = (input_tokens as f64 / 1_000_000.0) * input_rate;
    let output_cost = (output_tokens as f64 / 1_000_000.0) * output_rate;
    let total = input_cost + output_cost;

    Decimal::from_str(&format!("{:.8}", total)).unwrap_or(Decimal::ZERO)
}
