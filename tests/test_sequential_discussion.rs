/// Contract tests: sequential persona discussion behavior (T016).
/// Verifies that the orchestrator message model supports the sequential discussion contract
/// defined in contracts/session-chat-contract.md.
use techflow_simulator::chat::model::{AuthorType, Message, MessageStatus};

#[test]
fn operator_message_has_correct_author_type() {
    let msg = Message::new_operator("session-1", "Where is auth handled?");
    assert_eq!(msg.author_type, AuthorType::Operator);
    assert_eq!(msg.author_id, "Operator");
    assert_eq!(msg.status, MessageStatus::Persisted);
}

#[test]
fn persona_message_carries_references_to_prior_turns() {
    let op_msg = Message::new_operator("session-1", "Question");
    let persona_msg = Message::new_persona(
        "session-1",
        "Sarah",
        "I see the auth is in src/auth.rs",
        vec![op_msg.id.clone()],
        vec![],
    );
    assert_eq!(persona_msg.author_type, AuthorType::Persona);
    assert_eq!(persona_msg.author_id, "Sarah");
    assert!(
        !persona_msg.references.is_empty(),
        "Persona message must reference prior messages"
    );
    assert_eq!(persona_msg.references[0], op_msg.id);
}

#[test]
fn system_message_has_correct_author_type() {
    let msg = Message::new_system("session-1", "Loading…");
    assert_eq!(msg.author_type, AuthorType::System);
}

#[test]
fn messages_have_unique_ids() {
    let m1 = Message::new_operator("s", "Q1");
    let m2 = Message::new_operator("s", "Q2");
    assert_ne!(m1.id, m2.id);
}
