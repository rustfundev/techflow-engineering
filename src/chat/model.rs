#![allow(dead_code, unused_imports)]
use crate::repo::grounding::CodeReference;
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Unique identifier for a message.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MessageId(pub String);

impl MessageId {
    pub fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }
}

impl Default for MessageId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for MessageId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Who authored a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorType {
    Operator,
    Persona,
    System,
}

impl std::fmt::Display for AuthorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthorType::Operator => write!(f, "operator"),
            AuthorType::Persona => write!(f, "persona"),
            AuthorType::System => write!(f, "system"),
        }
    }
}

/// Message pipeline status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageStatus {
    Queued,
    Generating,
    Persisted,
    Failed(String),
}

/// A single chat message (Discussion Turn per spec).
#[derive(Debug, Clone)]
pub struct Message {
    pub id: MessageId,
    /// Session this message belongs to.
    pub session_id: String,
    pub author_type: AuthorType,
    /// Display name (persona name or "Operator").
    pub author_id: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
    /// IDs of prior messages this response references or builds on.
    pub references: Vec<MessageId>,
    /// Repository evidence pointers grounding technical claims.
    pub grounding_refs: Vec<CodeReference>,
    /// Monotonically increasing sequence number for ordering guarantee.
    pub sequence: u64,
    pub status: MessageStatus,
}

impl Message {
    pub fn new_operator(session_id: &str, content: impl Into<String>) -> Self {
        Self {
            id: MessageId::new(),
            session_id: session_id.to_string(),
            author_type: AuthorType::Operator,
            author_id: "Operator".into(),
            content: content.into(),
            created_at: Utc::now(),
            references: vec![],
            grounding_refs: vec![],
            sequence: 0,
            status: MessageStatus::Persisted,
        }
    }

    pub fn new_persona(
        session_id: &str,
        persona_name: impl Into<String>,
        content: impl Into<String>,
        references: Vec<MessageId>,
        grounding_refs: Vec<CodeReference>,
    ) -> Self {
        Self {
            id: MessageId::new(),
            session_id: session_id.to_string(),
            author_type: AuthorType::Persona,
            author_id: persona_name.into(),
            content: content.into(),
            created_at: Utc::now(),
            references,
            grounding_refs,
            sequence: 0,
            status: MessageStatus::Persisted,
        }
    }

    pub fn new_system(session_id: &str, content: impl Into<String>) -> Self {
        Self {
            id: MessageId::new(),
            session_id: session_id.to_string(),
            author_type: AuthorType::System,
            author_id: "System".into(),
            content: content.into(),
            created_at: Utc::now(),
            references: vec![],
            grounding_refs: vec![],
            sequence: 0,
            status: MessageStatus::Persisted,
        }
    }

    /// Summarise for context window (avoids sending huge messages repeatedly).
    pub fn to_context_str(&self) -> String {
        format!("[{}]: {}", self.author_id, self.content)
    }
}
