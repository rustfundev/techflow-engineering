#![allow(dead_code, unused_imports)]
use crate::chat::model::Message;

/// Persona dynamics: models interpersonal effects that emerge from trait interactions.
/// Injected as additional context into the prompt for affected personas.
/// Returns additional dynamic guidance for a persona based on who spoke last.
pub fn dynamic_guidance(persona_name: &str, recent_messages: &[&Message]) -> Vec<String> {
    let last_author = recent_messages
        .iter()
        .rev()
        .find(|m| m.author_type == crate::chat::model::AuthorType::Persona)
        .map(|m| m.author_id.to_lowercase());

    let mut hints: Vec<String> = Vec::new();

    match persona_name.to_lowercase().as_str() {
        "nina" => {
            // Nina's confidence is eroded when Tom spoke recently
            if last_author.as_deref() == Some("tom") {
                hints.push(
                    "Tom just spoke. You are feeling uncertain — his reviews have been \
                     inconsistent and sometimes incorrect. Hedge more than usual. \
                     Qualify your statements with 'I think' or 'I'm not sure, but…'."
                        .into(),
                );
            }
            // Nina is more confident when a senior or the operator spoke last
            if last_author.as_deref() == Some("sarah")
                || last_author.as_deref() == Some("kai")
                || recent_messages
                    .iter()
                    .rev()
                    .find(|m| m.author_type == crate::chat::model::AuthorType::Operator)
                    .is_some()
            {
                hints.push(
                    "A trusted senior or the operator spoke recently. \
                     You feel more secure — be more direct and confident than usual."
                        .into(),
                );
            }
        }
        "kai" => {
            // Kai disengages when there is repeated unresolved conflict
            let unresolved_conflicts = recent_messages
                .iter()
                .filter(|m| {
                    m.content.to_lowercase().contains("disagree")
                        || m.content.to_lowercase().contains("no,")
                        || m.content.to_lowercase().contains("that's wrong")
                })
                .count();
            if unresolved_conflicts >= 3 {
                hints.push(
                    "This discussion has had repeated unresolved disagreements. \
                     You are starting to disengage. Keep your response very brief and \
                     suggest the team make a decision and move on."
                        .into(),
                );
            }
        }
        "sarah" => {
            // Sarah creates friction when she detects low-quality proposals
            if recent_messages.iter().any(|m| {
                m.author_id.to_lowercase() == "andreas"
                    && (m.content.len() < 100 || m.content.to_lowercase().contains("i think maybe"))
            }) {
                hints.push(
                    "Andreas just made a shallow or uncertain proposal. \
                     Call it out constructively but firmly — push for higher quality."
                        .into(),
                );
            }
        }
        "jonas" => {
            // Jonas flags extra risks when there's timeline pressure
            if recent_messages.iter().any(|m| {
                m.content.to_lowercase().contains("quickly")
                    || m.content.to_lowercase().contains("fast")
                    || m.content.to_lowercase().contains("asap")
                    || m.content.to_lowercase().contains("rush")
            }) {
                hints.push(
                    "There's been pressure for speed in this discussion. \
                     You are more cautious than usual — emphasise risks and \
                     argue explicitly for a conservative timeline."
                        .into(),
                );
            }
        }
        _ => {}
    }

    hints
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat::model::{AuthorType, Message};
    use chrono::Utc;

    fn persona_msg(author: &str, content: &str) -> Message {
        Message {
            id: crate::chat::model::MessageId(uuid::Uuid::new_v4().to_string()),
            session_id: "test-session".into(),
            author_type: AuthorType::Persona,
            author_id: author.to_string(),
            content: content.to_string(),
            created_at: Utc::now(),
            references: vec![],
            grounding_refs: vec![],
            sequence: 0,
            status: crate::chat::model::MessageStatus::Persisted,
        }
    }

    #[test]
    fn nina_gets_hedging_hint_after_tom() {
        let tom_msg = persona_msg("tom", "Looks fine to me.");
        let msgs: Vec<&Message> = vec![&tom_msg];
        let hints = dynamic_guidance("nina", &msgs);
        assert!(!hints.is_empty());
        assert!(
            hints[0].to_lowercase().contains("uncertain")
                || hints[0].to_lowercase().contains("hedge")
        );
    }

    #[test]
    fn nina_gets_confidence_hint_after_sarah() {
        let sarah_msg = persona_msg("sarah", "This needs more rigor.");
        let msgs: Vec<&Message> = vec![&sarah_msg];
        let hints = dynamic_guidance("nina", &msgs);
        assert!(!hints.is_empty());
        assert!(hints[0].to_lowercase().contains("confident"));
    }

    #[test]
    fn kai_disengages_after_repeated_conflict() {
        let m1 = persona_msg("sarah", "I disagree with that approach.");
        let m2 = persona_msg("jonas", "No, that's wrong.");
        let m3 = persona_msg("lara", "That's wrong, I disagree.");
        let msgs: Vec<&Message> = vec![&m1, &m2, &m3];
        let hints = dynamic_guidance("kai", &msgs);
        assert!(!hints.is_empty());
    }
}
