#![allow(dead_code, unused_imports)]
use crate::app::state::{AppState, ScrollState, TurnState};
use crate::chat::model::{AuthorType, Message};
use crate::tui::layout::{
    chat_layout, main_layout, persona_badge, persona_badge_style, persona_color,
};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, Wrap},
    Frame,
};

/// Input box state (shared with input handler).
#[derive(Debug, Default)]
pub struct InputState {
    pub buffer: String,
    pub cursor_pos: usize,
}

impl InputState {
    pub fn insert_char(&mut self, c: char) {
        self.buffer.insert(self.cursor_pos, c);
        self.cursor_pos += c.len_utf8();
    }

    pub fn delete_back(&mut self) {
        if self.cursor_pos > 0 {
            let before = &self.buffer[..self.cursor_pos];
            let char_len = before.chars().last().map(|c| c.len_utf8()).unwrap_or(0);
            self.buffer
                .drain((self.cursor_pos - char_len)..self.cursor_pos);
            self.cursor_pos -= char_len;
        }
    }

    pub fn take(&mut self) -> String {
        self.cursor_pos = 0;
        std::mem::take(&mut self.buffer)
    }
}

pub fn visible_message_rows(pane_height: u16) -> usize {
    (pane_height as usize).max(1)
}

/// Count the number of logical lines `render_message_lines` will produce for `msg`.
/// This must stay in sync with `render_message_lines` exactly.
pub fn message_rendered_line_count(msg: &Message) -> usize {
    // Empty content produces no content rows (the for loop adds nothing).
    let content_lines = if msg.content.is_empty() {
        0
    } else {
        msg.content.lines().count()
    };
    let refs_lines = usize::from(!msg.grounding_refs.is_empty());
    1 + content_lines + refs_lines + 1 // badge + content + refs? + separator
}

/// Total logical lines across all messages. Used for auto-scroll and scrollbar.
/// Must agree exactly with the number of `Line` items that `render_messages` builds.
pub fn total_rendered_message_lines(messages: &[&Message]) -> usize {
    messages
        .iter()
        .map(|m| message_rendered_line_count(m))
        .sum()
}

/// Render the full TUI frame.
pub fn render_frame(frame: &mut Frame, state: &AppState, input: &InputState) {
    let area = frame.area();
    let (header_rect, chat_area, input_rect) = main_layout(area);
    let (messages_rect, status_rect) = chat_layout(chat_area);

    render_header(frame, header_rect, state);
    render_messages(frame, messages_rect, state);
    render_status_panel(frame, status_rect, state);
    render_input_bar(frame, input_rect, input, state);
}

/// Header: app title + cumulative token cost counter (FR-027, T050).
fn render_header(frame: &mut Frame, area: Rect, state: &AppState) {
    let cost_display = state.cost.display();
    let title_line = Line::from(vec![
        Span::styled(
            " TechFlow Dev Team Simulator ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("  │  "),
        Span::styled(
            format!("Session cost: {}", cost_display),
            Style::default().fg(Color::Yellow),
        ),
        Span::raw("  │  "),
        Span::styled(
            "[/summary] consensus  [/plan] planning  [/risks] analysis  [q] quit",
            Style::default().fg(Color::DarkGray),
        ),
    ]);

    let header =
        Paragraph::new(Text::from(title_line)).block(Block::default().borders(Borders::BOTTOM));
    frame.render_widget(header, area);
}

/// Messages pane: scrollable logical-line paragraph with Scrollbar widget.
///
/// # Scroll approach
/// We build a flat `Vec<Line<'static>>` where every element is one LOGICAL line
/// (badge / content row / refs / separator), then pre-slice from `scroll.offset`
/// before passing the slice to `Paragraph`.
///
/// This is critical: `Paragraph::scroll((n, 0))` skips `n` VISUAL rows (after
/// wrapping), which diverges from our logical-line count whenever LLM responses
/// contain long lines that wrap. By slicing first and passing only the tail,
/// the offset unit matches what `ScrollState` tracks.
fn render_messages(frame: &mut Frame, area: Rect, state: &AppState) {
    // Split area: messages pane on the left, 1-column scrollbar on the right
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);
    let list_area = chunks[0];
    let scrollbar_area = chunks[1];

    // Build every logical line for every message
    let messages = state.messages_slice();
    let mut all_lines: Vec<Line<'static>> = Vec::new();
    for msg in &messages {
        all_lines.extend(render_message_lines(msg));
    }
    let total_lines = all_lines.len();

    // Pre-slice: skip `offset` logical lines so the paragraph starts from
    // the right position without using Paragraph::scroll().
    let offset = state.scroll.offset.min(total_lines);
    let visible_lines: Vec<Line<'static>> = all_lines.into_iter().skip(offset).collect();

    let block = Block::default()
        .borders(Borders::RIGHT)
        .title(" Discussion ");

    // No .scroll() — offset already handled by slicing above.
    // Wrap is kept so lines wider than the pane still display correctly.
    let paragraph = Paragraph::new(Text::from(visible_lines))
        .block(block)
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, list_area);

    // Scrollbar (T074) — position in logical lines
    let visible = visible_message_rows(list_area.height);
    let max_offset = ScrollState::max_offset(total_lines, visible);
    let scrollbar_state =
        &mut ScrollbarState::new(max_offset.max(1)).position(state.scroll.offset.min(max_offset));

    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(Some("↑"))
        .end_symbol(Some("↓"))
        .track_symbol(Some("│"))
        .thumb_symbol("█");

    frame.render_stateful_widget(scrollbar, scrollbar_area, scrollbar_state);
}

fn render_message_lines(msg: &Message) -> Vec<Line<'static>> {
    let badge = persona_badge(&msg.author_id);
    let badge_style = match msg.author_type {
        AuthorType::Operator => Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
        AuthorType::System => Style::default()
            .fg(Color::DarkGray)
            .add_modifier(Modifier::ITALIC),
        AuthorType::Persona => persona_badge_style(&msg.author_id),
    };

    let mut lines: Vec<Line<'static>> = Vec::new();

    // Author badge line
    lines.push(Line::from(Span::styled(badge, badge_style)));

    // Content — wrap long lines
    for content_line in msg.content.lines() {
        lines.push(Line::from(Span::raw(format!(
            "  {}",
            content_line.to_owned()
        ))));
    }

    // Grounding refs (if any)
    if !msg.grounding_refs.is_empty() {
        let refs: Vec<String> = msg.grounding_refs.iter().map(|r| r.display()).collect();
        lines.push(Line::from(Span::styled(
            format!("  ↳ refs: {}", refs.join(", ")),
            Style::default().fg(Color::DarkGray),
        )));
    }

    // Separator
    lines.push(Line::from(Span::raw("")));

    lines
}

/// Status panel: persona roster + loading state (T049).
fn render_status_panel(frame: &mut Frame, area: Rect, state: &AppState) {
    let mut lines: Vec<Line<'static>> = Vec::new();

    lines.push(Line::from(Span::styled(
        " Team",
        Style::default().add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(Span::raw("")));

    for persona in &state.personas {
        let is_active = matches!(
            &state.turn_state,
            TurnState::Generating { persona_name } if persona_name == &persona.name
        );

        let indicator = if is_active { "⟳ " } else { "  " };
        let style = if is_active {
            Style::default()
                .fg(persona_color(&persona.name))
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(persona_color(&persona.name))
        };

        lines.push(Line::from(Span::styled(
            format!("{}{}", indicator, persona.name),
            style,
        )));
    }

    // Loading / thinking indicator (T049)
    lines.push(Line::from(Span::raw("")));
    match &state.turn_state {
        TurnState::Generating { persona_name } => {
            lines.push(Line::from(Span::styled(
                format!("⟳ {} thinking…", persona_name),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )));
        }
        TurnState::SystemBusy { description } => {
            lines.push(Line::from(Span::styled(
                format!("⟳ {}", description),
                Style::default().fg(Color::Cyan),
            )));
        }
        TurnState::Idle => {
            lines.push(Line::from(Span::styled(
                "● Ready",
                Style::default().fg(Color::Green),
            )));
        }
    }

    let panel = Paragraph::new(Text::from(lines))
        .block(Block::default().borders(Borders::ALL).title(" Personas "))
        .wrap(Wrap { trim: false });

    frame.render_widget(panel, area);
}

/// Input bar at bottom of screen.
/// Shows pinned-scroll indicator when the operator has scrolled up (T077).
fn render_input_bar(frame: &mut Frame, area: Rect, input: &InputState, state: &AppState) {
    let is_busy = !matches!(state.turn_state, TurnState::Idle);

    let label = if is_busy {
        " [wait for team…] "
    } else {
        " > "
    };

    let label_style = if is_busy {
        Style::default().fg(Color::DarkGray)
    } else {
        Style::default()
            .fg(Color::Green)
            .add_modifier(Modifier::BOLD)
    };

    // Pinned-scroll indicator: shown when auto-scroll is paused (T077)
    let scroll_hint = if state.scroll.pinned {
        Span::styled(
            " ↑ scrolled — press End to resume auto-scroll  ",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::ITALIC),
        )
    } else {
        Span::raw("")
    };

    let line = Line::from(vec![
        Span::styled(label, label_style),
        Span::styled(input.buffer.clone(), Style::default().fg(Color::White)),
        // Simulated cursor
        Span::styled("█", Style::default().fg(Color::Green)),
        scroll_hint,
    ]);

    let input_widget = Paragraph::new(Text::from(line))
        .block(Block::default().borders(Borders::TOP).title(" Input "));

    frame.render_widget(input_widget, area);
}

/// Render confidence and uncertainty for the final answer line.
/// Appended to plan/summary output (T025).
pub fn render_confidence_footer(confidence_label: &str) -> Line<'static> {
    Line::from(Span::styled(
        format!("  Confidence: {}", confidence_label),
        Style::default()
            .fg(Color::DarkGray)
            .add_modifier(Modifier::ITALIC),
    ))
}
