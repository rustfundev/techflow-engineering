#![allow(unused_imports, unused_variables)]
/// T070: Unit tests for ScrollState auto-scroll, pinned-scroll, and offset clamp.
/// T071: Integration tests for scroll state during new message arrival.
///
/// These tests are written BEFORE the implementation (TDD) and must fail initially.
/// Reference: contracts/scroll-ui-contract.md
use techflow_simulator::app::state::{AppState, ScrollState};
use techflow_simulator::chat::model::Message;

// ─── T070: Unit tests for ScrollState ────────────────────────────────────────

#[test]
fn scroll_state_defaults_to_unpinned_at_zero() {
    let scroll = ScrollState::default();
    assert_eq!(scroll.offset, 0, "offset must start at 0");
    assert!(!scroll.pinned, "pinned must default to false");
}

#[test]
fn scroll_up_pins_and_decrements_offset() {
    let mut scroll = ScrollState::default();
    scroll.offset = 5;
    scroll.scroll_up(1);
    assert_eq!(scroll.offset, 4);
    assert!(scroll.pinned, "scrolling up must set pinned = true");
}

#[test]
fn scroll_up_clamps_at_zero() {
    let mut scroll = ScrollState::default();
    scroll.offset = 0;
    scroll.scroll_up(10);
    assert_eq!(scroll.offset, 0, "offset must not go below 0");
    assert!(scroll.pinned);
}

#[test]
fn scroll_down_decrements_and_unpins_at_max() {
    let mut scroll = ScrollState {
        offset: 5,
        pinned: true,
    };
    scroll.scroll_down(1, 5); // max = 5 (already at max)
    assert!(!scroll.pinned, "reaching max must unpin");
}

#[test]
fn scroll_down_does_not_exceed_max() {
    let mut scroll = ScrollState {
        offset: 3,
        pinned: true,
    };
    scroll.scroll_down(10, 5);
    assert_eq!(scroll.offset, 5, "offset must clamp to max");
    assert!(!scroll.pinned, "must unpin when at max");
}

#[test]
fn jump_to_top_pins() {
    let mut scroll = ScrollState {
        offset: 10,
        pinned: false,
    };
    scroll.jump_to_top();
    assert_eq!(scroll.offset, 0);
    assert!(scroll.pinned);
}

#[test]
fn jump_to_bottom_unpins() {
    let mut scroll = ScrollState {
        offset: 0,
        pinned: true,
    };
    scroll.jump_to_bottom(20);
    assert_eq!(scroll.offset, 20);
    assert!(!scroll.pinned, "jumping to bottom must unpin");
}

#[test]
fn auto_scroll_updates_offset_when_not_pinned() {
    let mut scroll = ScrollState::default();
    // Simulate 10 messages existing with 5 visible rows
    scroll.on_new_message(10, 5);
    assert_eq!(scroll.offset, 5, "should scroll to show newest (10 - 5)");
    assert!(!scroll.pinned);
}

#[test]
fn auto_scroll_does_not_update_when_pinned() {
    let mut scroll = ScrollState {
        offset: 2,
        pinned: true,
    };
    scroll.on_new_message(10, 5);
    assert_eq!(
        scroll.offset, 2,
        "pinned scroll must not change on new message"
    );
}

#[test]
fn auto_scroll_stays_at_zero_when_fewer_messages_than_viewport() {
    let mut scroll = ScrollState::default();
    scroll.on_new_message(3, 10); // 3 messages, 10 visible rows
    assert_eq!(
        scroll.offset, 0,
        "no scroll needed when messages fit in viewport"
    );
}

// ─── T071: Integration tests — scroll state during message arrival ─────────────

#[test]
fn app_state_exposes_scroll_state() {
    let state = AppState::new();
    // scroll field must be accessible
    assert_eq!(state.scroll.offset, 0);
    assert!(!state.scroll.pinned);
}

#[test]
fn scroll_auto_advances_when_message_pushed_and_not_pinned() {
    let mut state = AppState::new();
    let session = state.session_id.to_string();
    // Push enough messages to overflow a small viewport (assume 5 visible for test)
    for i in 0..10 {
        let msg = Message::new_operator(&session, format!("msg {}", i));
        state.push_message(msg);
    }
    // Simulate viewport update — caller provides visible_rows
    state.scroll.on_new_message(state.messages.len(), 5);
    assert_eq!(
        state.scroll.offset, 5,
        "auto-scroll must show latest messages"
    );
    assert!(!state.scroll.pinned);
}

#[test]
fn scroll_stays_pinned_when_operator_scrolled_up() {
    let mut state = AppState::new();
    let session = state.session_id.to_string();
    for i in 0..8 {
        let msg = Message::new_operator(&session, format!("msg {}", i));
        state.push_message(msg);
    }
    // Operator scrolls up
    state.scroll.scroll_up(3);
    let pinned_offset = state.scroll.offset;

    // New message arrives
    let new_msg = Message::new_operator(&session, "new msg");
    state.push_message(new_msg);
    state.scroll.on_new_message(state.messages.len(), 5);

    assert_eq!(
        state.scroll.offset, pinned_offset,
        "pinned scroll must not move when new message arrives"
    );
    assert!(state.scroll.pinned);
}
