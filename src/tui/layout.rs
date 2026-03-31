#![allow(dead_code, unused_imports)]
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
};

/// Colour palette for the 7 mandatory personas — visually distinct identity badges (T050).
/// Each persona gets a unique foreground colour so they are immediately recognisable.
pub fn persona_color(persona_name: &str) -> Color {
    match persona_name.to_lowercase().as_str() {
        "sarah" => Color::Cyan,
        "kai" => Color::Green,
        "tom" => Color::Yellow,
        "lara" => Color::Magenta,
        "jonas" => Color::Blue,
        "andreas" => Color::LightGreen,
        "nina" => Color::LightMagenta,
        "operator" => Color::White,
        "system" => Color::DarkGray,
        _ => Color::Gray,
    }
}

/// Build the persona badge label shown next to each message.
pub fn persona_badge(name: &str) -> String {
    let initial = name
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    format!("[{}] {}", initial, name)
}

/// Persona badge style — bold + persona colour.
pub fn persona_badge_style(name: &str) -> Style {
    Style::default()
        .fg(persona_color(name))
        .add_modifier(Modifier::BOLD)
}

/// Main layout: split into [header, chat_area, input_bar].
pub fn main_layout(area: Rect) -> (Rect, Rect, Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // header (title + cost counter)
            Constraint::Min(1),    // chat messages
            Constraint::Length(3), // input bar
        ])
        .split(area);
    (chunks[0], chunks[1], chunks[2])
}

/// Chat area split: messages on left, status panel on right.
pub fn chat_layout(area: Rect) -> (Rect, Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(1),     // messages
            Constraint::Length(24), // status / persona panel
        ])
        .split(area);
    (chunks[0], chunks[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_required_personas_have_distinct_colors() {
        let names = ["sarah", "kai", "tom", "lara", "jonas", "andreas", "nina"];
        let colors: Vec<Color> = names.iter().map(|n| persona_color(n)).collect();
        // Ensure no two have the same color
        for i in 0..colors.len() {
            for j in (i + 1)..colors.len() {
                assert_ne!(
                    colors[i], colors[j],
                    "Personas {} and {} share a colour",
                    names[i], names[j]
                );
            }
        }
    }
}
