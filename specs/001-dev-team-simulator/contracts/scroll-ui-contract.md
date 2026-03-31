# Contract: Scrollable Message Pane UI Behaviour

## Purpose

Define the mandatory scroll behaviour for the TUI chat message pane so that operators
can review conversation history while personas are actively generating replies.

## Scroll state contract

```
ScrollState {
  offset: usize,   // index of the first visible message row
  pinned: bool,    // true when operator has manually scrolled away from bottom
}
```

- `offset` MUST be clamped to `[0, max(0, total_messages − visible_rows)]`.
- `pinned` MUST default to `false` at session start.

## Auto-scroll contract

- When `pinned == false` AND a new message is appended:
  `offset` MUST be set to `max(0, total_messages − visible_rows)`.
- When `pinned == true` AND a new message is appended:
  `offset` MUST NOT change.
- When the operator scrolls down to `offset == max(0, total_messages − visible_rows)`:
  `pinned` MUST be reset to `false` and auto-scroll MUST resume.

## Keyboard scroll contract

| Key | Effect |
|-----|--------|
| `↑` or `k` | `offset -= 1` (clamped to 0); `pinned = true` |
| `↓` or `j` | `offset += 1` (clamped to max); unpin if at max |
| `Page Up` | `offset -= viewport_height` (clamped to 0); `pinned = true` |
| `Page Down` | `offset += viewport_height` (clamped to max); unpin if at max |
| `Home` or `g` | `offset = 0`; `pinned = true` |
| `End` or `G` | `offset = max(0, total − visible)`; `pinned = false` |

## Scrollbar widget contract

- A vertical scrollbar MUST be rendered alongside the message list at all times.
- Scrollbar thumb position MUST reflect `offset / max(1, total_messages − visible_rows)`.
- The scrollbar MUST remain interactive while `TurnState::Generating` is active.

## Interaction with generation contract

- Scroll key events MUST be processed during persona generation turns without blocking
  or interrupting the ongoing LLM call.
- The UI MUST continue to render updated messages as they arrive even when the view is
  pinned at an earlier position.

## Accessibility note

- Scrollbar contrast MUST remain sufficient against background colour (WCAG 2.1 AA
  equivalent for terminal colour contrast).
- The `pinned` indicator SHOULD be visually communicated (e.g., a subtle status hint in
  the scrollbar or input bar) so operators know auto-scroll is paused.
