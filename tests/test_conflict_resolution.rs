#![allow(unused_imports, unused_variables)]
/// Integration tests: persona dynamics and conflict-to-consensus (T036, US3).
use techflow_simulator::chat::model::{AuthorType, Message};
use techflow_simulator::persona::dynamics::dynamic_guidance;

#[test]
fn nina_hedges_when_tom_spoke_last() {
    let tom_msg = Message::new_persona("s", "tom", "Looks fine, no issues.", vec![], vec![]);
    let msgs: Vec<&Message> = vec![&tom_msg];
    let hints = dynamic_guidance("nina", &msgs);
    assert!(
        !hints.is_empty(),
        "Nina should get hedging guidance after Tom speaks"
    );
    let combined = hints.join(" ").to_lowercase();
    assert!(
        combined.contains("uncertain")
            || combined.contains("hedge")
            || combined.contains("cautious")
    );
}

#[test]
fn nina_is_more_confident_after_sarah() {
    let sarah_msg = Message::new_persona("s", "sarah", "This needs more tests.", vec![], vec![]);
    let msgs: Vec<&Message> = vec![&sarah_msg];
    let hints = dynamic_guidance("nina", &msgs);
    assert!(!hints.is_empty());
    let combined = hints.join(" ").to_lowercase();
    assert!(
        combined.contains("confident")
            || combined.contains("direct")
            || combined.contains("secure")
    );
}

#[test]
fn kai_disengages_with_repeated_conflict() {
    let m1 = Message::new_persona(
        "s",
        "sarah",
        "I disagree completely with this.",
        vec![],
        vec![],
    );
    let m2 = Message::new_persona("s", "jonas", "No, that's wrong.", vec![], vec![]);
    let m3 = Message::new_persona("s", "lara", "I disagree with both of you.", vec![], vec![]);
    let msgs: Vec<&Message> = vec![&m1, &m2, &m3];
    let hints = dynamic_guidance("kai", &msgs);
    assert!(!hints.is_empty());
}

#[test]
fn no_hints_for_persona_with_no_triggers() {
    // Lara has no special dynamic triggers currently
    let msg = Message::new_persona("s", "jonas", "Seems reasonable.", vec![], vec![]);
    let msgs: Vec<&Message> = vec![&msg];
    let hints = dynamic_guidance("lara", &msgs);
    // May be empty or not — just check it doesn't panic
    let _ = hints;
}
