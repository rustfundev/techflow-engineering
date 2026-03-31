#![allow(dead_code, unused_imports)]
pub mod client;
pub mod prompts;
pub mod retry;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum LlmError {
    #[error("API request failed: {0}")]
    ApiError(String),

    #[error("Rate limited — will retry")]
    RateLimited,

    #[error("Timeout after {secs}s")]
    Timeout { secs: u64 },

    #[error("Context window exceeded")]
    ContextTooLarge,

    #[error("Response parse error: {0}")]
    ParseError(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),
}

impl LlmError {
    /// True for transient errors that warrant a retry.
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            LlmError::RateLimited | LlmError::Timeout { .. } | LlmError::ApiError(_)
        )
    }
}
