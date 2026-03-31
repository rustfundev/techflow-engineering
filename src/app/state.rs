#![allow(dead_code, unused_imports)]
use crate::chat::cost::SessionCost;
use crate::chat::model::{Message, MessageId};
use crate::persona::schema::AvatarProfile;
use crate::repo::scanner::RepositoryWorkspace;
use std::collections::VecDeque;
use uuid::Uuid;

/// Unique identifier for a session.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SessionId(pub String);

impl SessionId {
    pub fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }
}

impl Default for SessionId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for SessionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Session lifecycle states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionStatus {
    Initializing,
    Active,
    Error(String),
    Closed,
}

/// The active discussion turn indicator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnState {
    /// Waiting for operator input.
    Idle,
    /// A persona is currently generating a response.
    Generating { persona_name: String },
    /// A system-level operation is in progress (e.g. workspace indexing).
    SystemBusy { description: String },
}

/// Scroll position state for the message pane.
///
/// Contract: contracts/scroll-ui-contract.md
/// - `offset` is always clamped to `[0, max(0, total_messages − visible_rows)]`
/// - `pinned = false` means auto-scroll to newest message on each new arrival
/// - `pinned = true` means the view stays at `offset` when new messages arrive
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ScrollState {
    /// Index of the first visible message (0 = oldest).
    pub offset: usize,
    /// True when the operator has manually scrolled away from the bottom.
    pub pinned: bool,
}

impl ScrollState {
    /// Scroll up by `n` rows. Sets `pinned = true`.
    pub fn scroll_up(&mut self, n: usize) {
        self.offset = self.offset.saturating_sub(n);
        self.pinned = true;
    }

    /// Scroll down by `n` rows, clamped to `max_offset`.
    /// Unpins when the view reaches or passes the bottom.
    pub fn scroll_down(&mut self, n: usize, max_offset: usize) {
        self.offset = (self.offset + n).min(max_offset);
        if self.offset >= max_offset {
            self.pinned = false;
        }
    }

    /// Jump to the very top. Sets `pinned = true`.
    pub fn jump_to_top(&mut self) {
        self.offset = 0;
        self.pinned = true;
    }

    /// Jump to the very bottom. Unpins.
    pub fn jump_to_bottom(&mut self, max_offset: usize) {
        self.offset = max_offset;
        self.pinned = false;
    }

    /// Called whenever a new message is appended.
    /// If not pinned, advances offset to always show the newest message.
    /// `total_messages` is the total count after the push.
    /// `visible_rows` is the number of rows the message pane can display.
    pub fn on_new_message(&mut self, total_messages: usize, visible_rows: usize) {
        if !self.pinned {
            self.offset = total_messages.saturating_sub(visible_rows);
        }
    }

    /// Compute `max_offset` given total message count and visible row count.
    pub fn max_offset(total_messages: usize, visible_rows: usize) -> usize {
        total_messages.saturating_sub(visible_rows)
    }
}

/// Central application state — single authoritative store.
/// All mutations go through `AppState` methods to preserve ordering invariants.
pub struct AppState {
    pub session_id: SessionId,
    pub workspace: Option<RepositoryWorkspace>,
    pub personas: Vec<AvatarProfile>,
    pub messages: VecDeque<Message>,
    pub status: SessionStatus,
    pub turn_state: TurnState,
    pub cost: SessionCost,
    /// Scroll position state for the message pane.
    pub scroll: ScrollState,
    /// Next monotonically-increasing sequence number for messages.
    next_seq: u64,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            session_id: SessionId::new(),
            workspace: None,
            personas: Vec::new(),
            messages: VecDeque::new(),
            status: SessionStatus::Initializing,
            turn_state: TurnState::Idle,
            cost: SessionCost::default(),
            scroll: ScrollState::default(),
            next_seq: 0,
        }
    }

    /// Validate the roster — exactly 7 personas with all required names present.
    pub fn validate_roster(&self) -> Result<(), String> {
        let required = ["Sarah", "Kai", "Tom", "Lara", "Jonas", "Andreas", "Nina"];
        if self.personas.len() != 7 {
            return Err(format!(
                "Expected exactly 7 personas, found {}",
                self.personas.len()
            ));
        }
        for name in required {
            if !self
                .personas
                .iter()
                .any(|p| p.name.to_lowercase() == name.to_lowercase())
            {
                return Err(format!("Required persona '{}' is missing", name));
            }
        }
        Ok(())
    }

    /// Transition session to Active (after successful startup validation).
    pub fn activate(&mut self) -> Result<(), String> {
        self.validate_roster()?;
        if self.workspace.is_none() {
            return Err("Workspace not loaded".into());
        }
        self.status = SessionStatus::Active;
        Ok(())
    }

    /// Append a message in sequence — guarantees ordering.
    pub fn push_message(&mut self, mut msg: Message) -> MessageId {
        msg.sequence = self.next_seq;
        self.next_seq += 1;
        let id = msg.id.clone();
        self.messages.push_back(msg);
        id
    }

    pub fn is_active(&self) -> bool {
        self.status == SessionStatus::Active
    }

    /// Try to begin a new async action.
    /// Returns `true` and marks the app busy when currently idle.
    /// Returns `false` if another action is already in progress.
    pub fn try_begin_action(&mut self, description: impl Into<String>) -> bool {
        if !matches!(self.turn_state, TurnState::Idle) {
            return false;
        }
        self.turn_state = TurnState::SystemBusy {
            description: description.into(),
        };
        true
    }

    /// Return all messages as a slice for rendering / prompt building.
    pub fn messages_slice(&self) -> Vec<&Message> {
        self.messages.iter().collect()
    }

    /// Find the most recent N messages for context window.
    pub fn recent_messages(&self, n: usize) -> Vec<&Message> {
        let total = self.messages.len();
        let start = total.saturating_sub(n);
        self.messages.range(start..).collect()
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_roster_fails_with_wrong_count() {
        let state = AppState::new();
        assert!(state.validate_roster().is_err());
    }

    #[test]
    fn try_begin_action_sets_busy_when_idle() {
        let mut state = AppState::new();
        assert!(state.try_begin_action("Generating summary..."));
        assert!(matches!(state.turn_state, TurnState::SystemBusy { .. }));
    }

    #[test]
    fn try_begin_action_rejects_when_already_busy() {
        let mut state = AppState::new();
        state.turn_state = TurnState::Generating {
            persona_name: "Sarah".into(),
        };
        assert!(!state.try_begin_action("Planning..."));
        assert!(matches!(state.turn_state, TurnState::Generating { .. }));
    }
}
