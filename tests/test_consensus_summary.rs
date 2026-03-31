#![allow(unused_imports)]
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
/// Integration tests: operator-triggered consensus summary command (T060, FR-009).
/// Verifies that the input handler correctly maps /summary to ConsensusSummary mode
/// and that the consensus prompt builder produces a non-empty prompt.
use techflow_simulator::chat::consensus::ConsensusSnapshot;
use techflow_simulator::chat::model::Message;
use techflow_simulator::llm::prompts::PromptMode;

use techflow_simulator::tui::input::{handle_key_event, infer_prompt_mode, InputAction};
use techflow_simulator::tui::render::InputState;

#[test]
fn slash_summary_input_triggers_request_summary_action() {
    let mut input = InputState::default();
    // Type /summary
    for c in "/summary".chars() {
        input.insert_char(c);
    }
    let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
    let action = handle_key_event(enter, &mut input);
    assert_eq!(action, InputAction::RequestSummary);
}

#[test]
fn consensus_maps_to_summary_mode() {
    assert_eq!(infer_prompt_mode("/summary"), PromptMode::ConsensusSummary);
    assert_eq!(
        infer_prompt_mode("can you summarise what we agreed"),
        PromptMode::ConsensusSummary
    );
}

#[test]
fn consensus_snapshot_prompt_includes_all_messages() {
    let m1 = Message::new_operator("s", "How does auth work?");
    let m2 = Message::new_persona("s", "Sarah", "I see it in src/auth.rs", vec![], vec![]);
    let m3 = Message::new_persona(
        "s",
        "Kai",
        "Agreed, line 42 is the main entry",
        vec![],
        vec![],
    );

    let msgs: Vec<&Message> = vec![&m1, &m2, &m3];
    let prompt = ConsensusSnapshot::build_summary_prompt(&msgs);

    assert!(prompt.contains("Operator") || prompt.contains("How does auth work"));
    assert!(prompt.contains("Sarah"));
    assert!(prompt.contains("Kai"));
    assert!(
        prompt.to_lowercase().contains("consensus") || prompt.to_lowercase().contains("summary")
    );
}

#[test]
fn empty_consensus_snapshot_has_no_disagreements() {
    let snapshot = ConsensusSnapshot::new("session-1");
    assert!(!snapshot.has_unresolved_disagreements());
}
