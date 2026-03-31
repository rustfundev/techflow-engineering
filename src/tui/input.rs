#![allow(dead_code, unused_imports)]
use crate::app::state::ScrollState;
use crate::llm::prompts::PromptMode;
use crate::tui::render::InputState;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Result of processing a key event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputAction {
    /// User submitted a message — contains the text and the inferred mode.
    Submit { text: String, mode: PromptMode },
    /// User requested a consensus summary (FR-009, T059).
    RequestSummary,
    /// User requested a single system-generated delivery plan.
    RequestPlan { topic: Option<String> },
    /// User requested a single system-generated risk analysis.
    RequestRisks { topic: Option<String> },
    /// Normal input character was typed.
    Typed,
    /// Scroll action — caller applies to AppState.scroll.
    Scroll(ScrollAction),
    /// User wants to quit.
    Quit,
    /// No action (e.g. unknown modifier key).
    None,
}

/// Scroll direction/jump commands produced by keyboard input (T076).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScrollAction {
    /// Scroll up by N rows.
    Up(usize),
    /// Scroll down by N rows; caller provides max_offset.
    Down(usize),
    /// Jump to the very top.
    Top,
    /// Jump to the very bottom.
    Bottom,
    /// Scroll up one viewport height.
    PageUp,
    /// Scroll down one viewport height.
    PageDown,
}

/// Number of rows to scroll for Page Up/Down (approximate; render adjusts per frame height).
pub const PAGE_SCROLL_ROWS: usize = 10;

/// Process a raw key event and update the input buffer.
/// Returns the action the event represents.
/// Scroll keys are only active when the input buffer is empty (no text being typed).
pub fn handle_key_event(event: KeyEvent, input: &mut InputState) -> InputAction {
    // If the user is actively typing, scroll keys should not fire
    let typing = !input.buffer.is_empty();

    match event.code {
        KeyCode::Char('c') if event.modifiers.contains(KeyModifiers::CONTROL) => InputAction::Quit,
        KeyCode::Char('q') if event.modifiers.contains(KeyModifiers::CONTROL) => InputAction::Quit,
        KeyCode::Char('q') if !typing => InputAction::Quit,

        // ── Scroll key bindings (T076) ────────────────────────────────────────
        // Only active when input buffer is empty
        KeyCode::Up if !typing => InputAction::Scroll(ScrollAction::Up(1)),
        KeyCode::Down if !typing => InputAction::Scroll(ScrollAction::Down(1)),
        KeyCode::Char('k') if !typing => InputAction::Scroll(ScrollAction::Up(1)),
        KeyCode::Char('j') if !typing => InputAction::Scroll(ScrollAction::Down(1)),
        KeyCode::PageUp if !typing => InputAction::Scroll(ScrollAction::PageUp),
        KeyCode::PageDown if !typing => InputAction::Scroll(ScrollAction::PageDown),
        KeyCode::Home if !typing => InputAction::Scroll(ScrollAction::Top),
        KeyCode::End if !typing => InputAction::Scroll(ScrollAction::Bottom),
        KeyCode::Char('g') if !typing => InputAction::Scroll(ScrollAction::Top),
        KeyCode::Char('G') if !typing => InputAction::Scroll(ScrollAction::Bottom),

        // ── Text input ────────────────────────────────────────────────────────
        KeyCode::Char(c) => {
            input.insert_char(c);
            InputAction::Typed
        }
        KeyCode::Backspace => {
            input.delete_back();
            InputAction::Typed
        }
        KeyCode::Enter => {
            let text = input.take();
            if text.is_empty() {
                return InputAction::None;
            }
            interpret_submission(&text)
        }
        KeyCode::Esc => InputAction::Quit,
        _ => InputAction::None,
    }
}

/// Interpret submitted input as either a command or normal discussion text.
/// Slash commands are normalized so raw command strings do not appear in chat history.
pub fn interpret_submission(text: &str) -> InputAction {
    let trimmed = text.trim();
    let lower = trimmed.to_lowercase();

    if lower == "q" || lower == "/quit" || lower == ":q" {
        return InputAction::Quit;
    }

    if lower == "/summary" || lower.starts_with("/summary ") {
        return InputAction::RequestSummary;
    }

    if lower == "/plan" {
        return InputAction::RequestPlan { topic: None };
    }

    if let Some(rest) = trimmed.strip_prefix("/plan ") {
        return InputAction::RequestPlan {
            topic: Some(rest.trim().to_string()),
        };
    }

    if lower == "/risks" || lower == "/risk" {
        return InputAction::RequestRisks { topic: None };
    }

    if let Some(rest) = trimmed
        .strip_prefix("/risks ")
        .or_else(|| trimmed.strip_prefix("/risk "))
    {
        return InputAction::RequestRisks {
            topic: Some(rest.trim().to_string()),
        };
    }

    let mode = infer_prompt_mode(trimmed);
    if mode == PromptMode::ConsensusSummary {
        InputAction::RequestSummary
    } else {
        InputAction::Submit {
            text: trimmed.to_string(),
            mode,
        }
    }
}

/// Apply a `ScrollAction` to a `ScrollState`, given current message count.
/// `max_offset` = total_messages.saturating_sub(visible_rows).
pub fn apply_scroll(action: &ScrollAction, scroll: &mut ScrollState, max_offset: usize) {
    match action {
        ScrollAction::Up(n) => scroll.scroll_up(*n),
        ScrollAction::Down(n) => scroll.scroll_down(*n, max_offset),
        ScrollAction::Top => scroll.jump_to_top(),
        ScrollAction::Bottom => scroll.jump_to_bottom(max_offset),
        ScrollAction::PageUp => scroll.scroll_up(PAGE_SCROLL_ROWS),
        ScrollAction::PageDown => scroll.scroll_down(PAGE_SCROLL_ROWS, max_offset),
    }
}

/// Infer the prompt mode from the operator's input text.
/// Supports slash commands and natural-language detection.
pub fn infer_prompt_mode(text: &str) -> PromptMode {
    let lower = text.trim().to_lowercase();

    // Explicit slash commands (FR-009)
    if lower == "/summary" || lower.starts_with("/summary ") {
        return PromptMode::ConsensusSummary;
    }
    if lower == "/plan" || lower.starts_with("/plan ") {
        return PromptMode::Planning;
    }
    if lower == "/risks" || lower.starts_with("/risks ") || lower.starts_with("/risk ") {
        return PromptMode::RiskAnalysis;
    }

    // Natural-language detection
    if lower.contains("plan")
        || lower.contains("estimate")
        || lower.contains("timeline")
        || lower.contains("milestone")
        || lower.contains("delivery")
        || lower.contains("how long")
        || lower.contains("how many days")
    {
        return PromptMode::Planning;
    }

    if lower.contains("risk")
        || lower.contains("danger")
        || lower.contains("concern")
        || lower.contains("constraint")
        || lower.contains("what could go wrong")
    {
        return PromptMode::RiskAnalysis;
    }

    if lower.contains("summary")
        || lower.contains("summarise")
        || lower.contains("summarize")
        || lower.contains("consensus")
        || lower.contains("what did we agree")
    {
        return PromptMode::ConsensusSummary;
    }

    PromptMode::Discussion
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slash_plan_maps_to_planning_mode() {
        assert_eq!(
            infer_prompt_mode("/plan the auth refactor"),
            PromptMode::Planning
        );
    }

    #[test]
    fn slash_summary_maps_to_consensus() {
        assert_eq!(infer_prompt_mode("/summary"), PromptMode::ConsensusSummary);
    }

    #[test]
    fn slash_risks_maps_to_risk_analysis() {
        assert_eq!(infer_prompt_mode("/risks"), PromptMode::RiskAnalysis);
    }

    #[test]
    fn natural_plan_language_detected() {
        assert_eq!(
            infer_prompt_mode("What's the estimate for this feature?"),
            PromptMode::Planning
        );
    }

    #[test]
    fn plain_question_defaults_to_discussion() {
        assert_eq!(
            infer_prompt_mode("Where is authentication handled?"),
            PromptMode::Discussion
        );
    }

    #[test]
    fn plain_q_quits_when_buffer_empty() {
        let mut input = InputState::default();
        let action = handle_key_event(
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE),
            &mut input,
        );
        assert_eq!(action, InputAction::Quit);
    }

    #[test]
    fn q_types_normally_when_buffer_not_empty() {
        let mut input = InputState::default();
        input.insert_char('a');
        let action = handle_key_event(
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE),
            &mut input,
        );
        assert_eq!(action, InputAction::Typed);
        assert_eq!(input.buffer, "aq");
    }

    #[test]
    fn summary_submission_is_request_summary() {
        assert_eq!(
            interpret_submission("/summary consensus"),
            InputAction::RequestSummary
        );
    }

    #[test]
    fn plan_submission_is_normalized_and_not_raw_command() {
        match interpret_submission("/plan auth refactor") {
            InputAction::RequestPlan { topic } => {
                assert_eq!(topic.as_deref(), Some("auth refactor"));
            }
            other => panic!("unexpected action: {:?}", other),
        }
    }

    #[test]
    fn risks_submission_is_normalized_and_not_raw_command() {
        match interpret_submission("/risks session management") {
            InputAction::RequestRisks { topic } => {
                assert_eq!(topic.as_deref(), Some("session management"));
            }
            other => panic!("unexpected action: {:?}", other),
        }
    }

    #[test]
    fn bare_plan_is_system_request() {
        assert_eq!(
            interpret_submission("/plan"),
            InputAction::RequestPlan { topic: None }
        );
    }

    #[test]
    fn bare_risks_is_system_request() {
        assert_eq!(
            interpret_submission("/risks"),
            InputAction::RequestRisks { topic: None }
        );
    }
}
