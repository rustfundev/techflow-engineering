/// Unit tests: async state integrity (T046, US4, FR-032).
/// Verifies that message push is serialized and ordering is preserved.
use techflow_simulator::app::state::AppState;
use techflow_simulator::chat::model::Message;

#[test]
fn messages_pushed_are_sequenced_monotonically() {
    let mut state = AppState::new();
    let session = state.session_id.to_string();

    for i in 0..10 {
        let msg = Message::new_operator(&session, format!("Q{}", i));
        state.push_message(msg);
    }

    let msgs = state.messages_slice();
    assert_eq!(msgs.len(), 10);
    for (i, m) in msgs.iter().enumerate() {
        assert_eq!(
            m.sequence, i as u64,
            "Sequence must be monotonically increasing"
        );
    }
}

#[test]
fn no_duplicate_message_ids() {
    let mut state = AppState::new();
    let session = state.session_id.to_string();

    for i in 0..20 {
        let msg = Message::new_operator(&session, format!("msg {}", i));
        state.push_message(msg);
    }

    let msgs = state.messages_slice();
    let mut ids: Vec<String> = msgs.iter().map(|m| m.id.0.clone()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(
        ids.len(),
        20,
        "All message IDs must be unique (no duplicates)"
    );
}

#[test]
fn recent_messages_returns_last_n() {
    let mut state = AppState::new();
    let session = state.session_id.to_string();

    for i in 0..15 {
        let msg = Message::new_operator(&session, format!("msg {}", i));
        state.push_message(msg);
    }

    let recent = state.recent_messages(5);
    assert_eq!(recent.len(), 5);
    // Should be the last 5 messages
    assert_eq!(recent[4].content, "msg 14");
    assert_eq!(recent[0].content, "msg 10");
}
