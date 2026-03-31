#![allow(dead_code, unused_imports)]
use crate::llm::LlmError;
use std::time::Duration;
use tracing::warn;

/// Retry policy for transient LLM failures.
pub struct RetryPolicy {
    pub max_retries: u32,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            base_delay_ms: 500,
            max_delay_ms: 10_000,
        }
    }
}

impl RetryPolicy {
    pub fn new(max_retries: u32) -> Self {
        Self {
            max_retries,
            ..Default::default()
        }
    }

    /// Execute an async operation with exponential backoff retry on transient errors.
    pub async fn execute<F, Fut, T>(&self, operation_name: &str, mut f: F) -> Result<T, LlmError>
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = Result<T, LlmError>>,
    {
        let mut attempt = 0u32;
        loop {
            match f().await {
                Ok(result) => return Ok(result),
                Err(e) if e.is_retryable() && attempt < self.max_retries => {
                    attempt += 1;
                    let delay = self.backoff_delay(attempt);
                    warn!(
                        operation = operation_name,
                        attempt = attempt,
                        delay_ms = delay.as_millis(),
                        error = %e,
                        "Transient LLM error — retrying"
                    );
                    tokio::time::sleep(delay).await;
                }
                Err(e) => {
                    if attempt > 0 {
                        warn!(
                            operation = operation_name,
                            attempts = attempt + 1,
                            "Retry budget exhausted for {}",
                            operation_name
                        );
                    }
                    return Err(e);
                }
            }
        }
    }

    fn backoff_delay(&self, attempt: u32) -> Duration {
        let ms = self.base_delay_ms * (2u64.pow(attempt - 1));
        let clamped = ms.min(self.max_delay_ms);
        Duration::from_millis(clamped)
    }
}

/// Produce a user-friendly error message for a terminal LLM failure.
pub fn user_facing_error_message(error: &LlmError, persona_name: &str) -> String {
    match error {
        LlmError::RateLimited => format!(
            "[{}] Request was rate limited. Please wait a moment and try again.",
            persona_name
        ),
        LlmError::Timeout { secs } => format!(
            "[{}] Request timed out after {}s. The LLM provider may be under load.",
            persona_name, secs
        ),
        LlmError::ApiError(msg) => format!(
            "[{}] API error: {}. Please check your API key and connection.",
            persona_name, msg
        ),
        LlmError::ContextTooLarge => format!(
            "[{}] Conversation too long for context window. Consider starting a new session.",
            persona_name
        ),
        _ => format!("[{}] An error occurred: {}", persona_name, error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;

    #[tokio::test]
    async fn retries_on_rate_limit() {
        let call_count = Arc::new(AtomicU32::new(0));
        let count_clone = call_count.clone();

        let policy = RetryPolicy {
            max_retries: 2,
            base_delay_ms: 1, // fast for tests
            max_delay_ms: 10,
        };

        let result = policy
            .execute("test_op", || {
                let count = count_clone.clone();
                async move {
                    let n = count.fetch_add(1, Ordering::SeqCst);
                    if n < 2 {
                        Err(LlmError::RateLimited)
                    } else {
                        Ok("success")
                    }
                }
            })
            .await;

        assert!(result.is_ok());
        assert_eq!(call_count.load(Ordering::SeqCst), 3); // initial + 2 retries
    }

    #[tokio::test]
    async fn exhausts_retries_and_returns_error() {
        let policy = RetryPolicy {
            max_retries: 1,
            base_delay_ms: 1,
            max_delay_ms: 10,
        };

        let result: Result<(), LlmError> = policy
            .execute("fail_op", || async { Err(LlmError::RateLimited) })
            .await;

        assert!(result.is_err());
    }
}
