# Implementation Plan: Interactive Dev Team Simulator

**Branch**: `001-dev-team-simulator` | **Date**: 2026-03-29 | **Spec**: `/specs/001-dev-team-simulator/spec.md`
**Input**: Feature specification from `/specs/001-dev-team-simulator/spec.md`
**Amendment**: 2026-03-30 — Added scrollable message pane so history remains visible while personas reply.

## Summary

Build a Rust terminal user interface (TUI) multi-agent chat simulator that loads any local
repository, runs sequential persona discussion across seven fixed engineering avatars, and
produces grounded assessments, plans, and risks with cost visibility and robust async state
management. The solution uses Ratatui for chat UX, Tokio for concurrent orchestration, and
OpenRouter via `openrouter-rs` for LLM interactions.

The message pane MUST be scrollable: the operator can scroll up through conversation history
at any time, even while personas are actively generating replies. New messages auto-scroll
to the bottom unless the operator has manually scrolled up, in which case the view stays
pinned at the operator's scroll position.

## Technical Context

**Language/Version**: Rust stable (1.76+ target)
**Primary Dependencies**: `ratatui`, `tokio`, `openrouter-rs`, `serde`, `serde_yaml`,
  `serde_json`, `thiserror`, `anyhow`, `tracing`, `tracing-subscriber`, `uuid`, `chrono`,
  `rust_decimal`, `walkdir`, `regex`, `clap`, `crossterm`
**Storage**: Local filesystem (repository reads, persona markdown files)
**Testing**: `cargo test` (unit + integration + contract), `tokio::test` for async
**Target Platform**: Linux/macOS terminal environments (TTY-capable)
**Project Type**: CLI/TUI application
**Performance Goals**:
  - Persona/profile startup validation <= 10s p95
  - First grounded response <= 30s p95 after prompt
  - Token-cost counter updates after every agent turn
  - Message pane scroll state updates within one render frame (<16ms at 60fps equivalent)
**Constraints**:
  - Sequential multi-agent discussion
  - Visible per-agent identity (distinct colour badge)
  - Human operator can interrupt at any time
  - Zero message loss/duplication/corruption under async operations
  - Scrollable message history with auto-scroll to bottom on new messages unless operator
    has manually scrolled up
**Scale/Scope**: Single interactive session over one repository path at a time with 7 fixed
  personas

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- [x] Code Quality Gate: Enforce `cargo fmt --check`, `cargo clippy -- -D warnings`, and
      peer review before merge. CI gate defined in `.github/workflows/ci.yml`.
- [x] Testing Gate: Plan includes unit, integration, async state, retry behavior, and
      regression tests. Scroll behavior requires dedicated rendering-state unit tests and
      integration tests verifying auto-scroll and pinned-scroll modes.
- [x] UX Consistency Gate: Ratatui interaction model defines consistent identities, loading
      states, keyboard scroll navigation (Page Up / Page Down / arrow keys), and
      auto-scroll-to-bottom behavior. Keyboard scroll bindings must be documented.
- [x] Performance Gate: Scroll state update must occur within one render frame. No
      additional LLM latency introduced. Existing budgets (10s startup, 30s p95 response)
      unchanged.
- [x] Exception Log: No constitution exceptions required.

## Project Structure

### Documentation (this feature)

```text
specs/001-dev-team-simulator/
├── plan.md              ← this file
├── research.md          ← Phase 0 output (includes scroll decision)
├── data-model.md        ← Phase 1 output
├── quickstart.md        ← Phase 1 output
├── contracts/
│   ├── persona-schema.md
│   ├── session-chat-contract.md
│   └── scroll-ui-contract.md    ← NEW: scroll behaviour contract
└── tasks.md             ← task list
```

### Source Code (repository root)

```text
src/
├── main.rs
├── app/
│   ├── mod.rs
│   ├── state.rs
│   └── config.rs
├── tui/
│   ├── mod.rs
│   ├── layout.rs
│   ├── input.rs          ← extended: Page Up/Down/arrow scroll key handling
│   └── render.rs         ← extended: StatefulList + Scrollbar widget in message pane
├── persona/
│   ├── mod.rs
│   ├── schema.rs
│   ├── loader.rs
│   └── dynamics.rs
├── llm/
│   ├── mod.rs
│   ├── client.rs
│   ├── prompts.rs
│   └── retry.rs
├── repo/
│   ├── mod.rs
│   ├── scanner.rs
│   └── grounding.rs
└── chat/
    ├── mod.rs
    ├── orchestrator.rs
    ├── consensus.rs
    ├── model.rs
    └── cost.rs

personas/
├── sarah.md
├── kai.md
├── tom.md
├── lara.md
├── jonas.md
├── andreas.md
└── nina.md

tests/
├── test_sequential_discussion.rs
├── test_grounded_answers.rs
├── test_consensus_summary.rs
├── test_plan_contract.rs
├── test_plan_generation.rs
├── test_risk_contract.rs
├── test_conflict_resolution.rs
├── test_risk_logic.rs
├── test_session_chat_contract.rs
├── test_cost_counter.rs
├── test_state_integrity.rs
├── test_persona_startup_validation.rs
├── test_performance_budgets.rs
├── test_repo_grounding.rs
├── test_prompt_grounding.rs
├── test_planning_logic.rs
└── test_scroll_behavior.rs    ← NEW: scroll state unit + integration tests
```

**Structure Decision**: Single Rust TUI project. The scrollbar amendment touches only
`src/tui/render.rs` (add `ListState` + `Scrollbar` widget) and `src/tui/input.rs` (add
keyboard scroll bindings). No other modules are affected.

## Scroll Behaviour Specification

### Scroll state model

A `ScrollState` struct is held in `AppState` (or passed down to the render frame):

```
ScrollState {
  offset: usize,          // index of the topmost visible message
  pinned: bool,           // true when operator has manually scrolled up
}
```

### Auto-scroll rule

- When `pinned == false`: on every new message, `offset` is set to
  `max(0, total_messages − visible_rows)` so the newest message is always visible.
- When `pinned == true`: `offset` is not updated when new messages arrive; the view stays
  where the operator left it.
- When the operator scrolls to the bottom (offset == `max(0, total − visible)`):
  `pinned` is reset to `false` and auto-scroll resumes.

### Keyboard bindings

| Key | Action |
|-----|--------|
| `↑` / `k` | Scroll up 1 message; sets `pinned = true` |
| `↓` / `j` | Scroll down 1 message; unpins if at bottom |
| `Page Up` | Scroll up one viewport height; sets `pinned = true` |
| `Page Down` | Scroll down one viewport height; unpins if at bottom |
| `Home` / `g` | Jump to top; sets `pinned = true` |
| `End` / `G` | Jump to bottom; unpins |

### Ratatui implementation

- Use `ratatui::widgets::List` with `ListState` for offset tracking.
- Render `ratatui::widgets::Scrollbar` (vertical, `ScrollbarState`) alongside the list.
- The scrollbar thumb position reflects `offset / max(1, total_messages − visible_rows)`.
- While a persona is generating (`TurnState::Generating`), the scrollbar remains
  interactive — the render loop is non-blocking.

## Complexity Tracking

No constitution violations identified; no complexity exceptions required.

## Post-Design Constitution Check

- [x] Code Quality: Scroll state is a pure struct; no unsafe code introduced. Format
      and clippy gates continue to pass.
- [x] Testing: Scroll unit tests cover auto-scroll, pinned-scroll, and boundary
      conditions. Integration test verifies scroll state is preserved across new messages.
- [x] UX Consistency: Scroll keyboard bindings follow vi-style conventions (`j`/`k`)
      plus standard terminal keys (arrows, Page Up/Down, Home/End). Scrollbar is visible
      and updates per render frame. Consistent with existing layout contract.
- [x] Performance: Scroll state update is O(1) and occurs in the render path. No
      additional latency introduced to the LLM or orchestration path.
- [x] Exceptions: None introduced.
