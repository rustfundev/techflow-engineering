#![allow(dead_code, unused_imports)]
use crate::llm::client::TokenUsage;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

/// Per-response token and dollar cost entry.
#[derive(Debug, Clone)]
pub struct CostLedgerEntry {
    pub entry_id: String,
    pub session_id: String,
    pub message_id: String,
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub cost_usd: Decimal,
    pub recorded_at: DateTime<Utc>,
}

/// Cumulative session cost tracker.
#[derive(Debug, Clone, Default)]
pub struct SessionCost {
    pub total_cost_usd: Decimal,
    pub total_input_tokens: u32,
    pub total_output_tokens: u32,
    pub entries: Vec<CostLedgerEntry>,
}

impl SessionCost {
    /// Record a new cost entry from token usage.
    pub fn record(&mut self, session_id: &str, message_id: &str, usage: &TokenUsage) {
        let entry = CostLedgerEntry {
            entry_id: Uuid::new_v4().to_string(),
            session_id: session_id.to_string(),
            message_id: message_id.to_string(),
            input_tokens: usage.input_tokens,
            output_tokens: usage.output_tokens,
            cost_usd: usage.cost_usd,
            recorded_at: Utc::now(),
        };
        self.total_cost_usd += usage.cost_usd;
        self.total_input_tokens += usage.input_tokens;
        self.total_output_tokens += usage.output_tokens;
        self.entries.push(entry);
    }

    /// Formatted display string for the TUI cost counter.
    pub fn display(&self) -> String {
        format!(
            "${:.4} ({} in / {} out tokens)",
            self.total_cost_usd, self.total_input_tokens, self.total_output_tokens
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;
    use std::str::FromStr;

    #[test]
    fn accumulates_cost_correctly() {
        let mut cost = SessionCost::default();
        let usage = TokenUsage {
            input_tokens: 100,
            output_tokens: 50,
            cost_usd: Decimal::from_str("0.001").unwrap(),
        };
        cost.record("session1", "msg1", &usage);
        cost.record("session1", "msg2", &usage);

        assert_eq!(cost.total_input_tokens, 200);
        assert_eq!(cost.total_output_tokens, 100);
        assert_eq!(cost.total_cost_usd, Decimal::from_str("0.002").unwrap());
        assert_eq!(cost.entries.len(), 2);
    }

    #[test]
    fn display_includes_dollar_sign() {
        let cost = SessionCost::default();
        assert!(cost.display().starts_with('$'));
    }
}
