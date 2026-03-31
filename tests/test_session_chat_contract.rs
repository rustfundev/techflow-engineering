#![allow(unused_imports, unused_variables)]
use rust_decimal::Decimal;
use std::str::FromStr;
/// Contract tests: session chat behavior and operator intervention (T044, US4).
use techflow_simulator::app::state::{AppState, SessionStatus, TurnState};
use techflow_simulator::chat::cost::SessionCost;
use techflow_simulator::chat::model::Message;
use techflow_simulator::llm::client::TokenUsage;

#[test]
fn new_session_starts_in_initializing_state() {
    let state = AppState::new();
    assert_eq!(state.status, SessionStatus::Initializing);
    assert_eq!(state.turn_state, TurnState::Idle);
}

#[test]
fn session_cost_starts_at_zero() {
    let state = AppState::new();
    assert_eq!(state.cost.total_cost_usd, Decimal::ZERO);
}

#[test]
fn messages_are_sequenced_in_order() {
    let mut state = AppState::new();
    let m1 = Message::new_operator(&state.session_id.to_string(), "Q1");
    let m2 = Message::new_operator(&state.session_id.to_string(), "Q2");
    let id1 = state.push_message(m1);
    let id2 = state.push_message(m2);

    let msgs = state.messages_slice();
    assert_eq!(msgs[0].sequence, 0);
    assert_eq!(msgs[1].sequence, 1);
}

#[test]
fn cost_ledger_accumulates_correctly() {
    let mut cost = SessionCost::default();
    let usage = TokenUsage {
        input_tokens: 100,
        output_tokens: 50,
        cost_usd: Decimal::from_str("0.001").unwrap(),
    };
    cost.record("s", "m1", &usage);
    cost.record("s", "m2", &usage);

    assert_eq!(cost.total_input_tokens, 200);
    assert_eq!(cost.total_cost_usd, Decimal::from_str("0.002").unwrap());
    assert_eq!(cost.entries.len(), 2);
    assert!(cost.display().starts_with('$'));
}

#[test]
fn turn_state_transitions_correctly() {
    let mut state = AppState::new();
    assert_eq!(state.turn_state, TurnState::Idle);

    state.turn_state = TurnState::Generating {
        persona_name: "Sarah".into(),
    };
    assert!(matches!(state.turn_state, TurnState::Generating { .. }));

    state.turn_state = TurnState::Idle;
    assert_eq!(state.turn_state, TurnState::Idle);
}
