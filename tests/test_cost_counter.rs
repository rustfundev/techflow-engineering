use rust_decimal::Decimal;
use std::str::FromStr;
/// Integration tests: token cost counter updates (T045, US4).
use techflow_simulator::chat::cost::SessionCost;
use techflow_simulator::llm::client::TokenUsage;

#[test]
fn cost_counter_updates_after_each_entry() {
    let mut cost = SessionCost::default();
    assert_eq!(cost.total_cost_usd, Decimal::ZERO);
    assert!(cost.entries.is_empty());

    let usage1 = TokenUsage {
        input_tokens: 200,
        output_tokens: 100,
        cost_usd: Decimal::from_str("0.0025").unwrap(),
    };
    cost.record("session-1", "msg-1", &usage1);
    assert_eq!(cost.entries.len(), 1);
    assert_eq!(cost.total_cost_usd, Decimal::from_str("0.0025").unwrap());

    let usage2 = TokenUsage {
        input_tokens: 300,
        output_tokens: 150,
        cost_usd: Decimal::from_str("0.005").unwrap(),
    };
    cost.record("session-1", "msg-2", &usage2);
    assert_eq!(cost.entries.len(), 2);
    assert_eq!(cost.total_cost_usd, Decimal::from_str("0.0075").unwrap());
}

#[test]
fn display_shows_formatted_dollar_amount() {
    let mut cost = SessionCost::default();
    let usage = TokenUsage {
        input_tokens: 1000,
        output_tokens: 500,
        cost_usd: Decimal::from_str("0.0125").unwrap(),
    };
    cost.record("s", "m", &usage);
    let display = cost.display();
    assert!(display.starts_with('$'), "Cost display must start with $");
    assert!(display.contains("1000"), "Should mention input token count");
    assert!(display.contains("500"), "Should mention output token count");
}
