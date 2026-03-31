# Phase 0 Research: Interactive Dev Team Simulator

## Decision 1: Build the interface as a Rust TUI with Ratatui

- Decision: Use Ratatui for the group chat interface and status panels.
- Rationale: The feature requires distinct agent identities, loading states, and continuous
  updates in a terminal-first workflow. Ratatui supports deterministic rendering, composable
  widgets, and reliable keyboard interaction without browser dependencies.
- Alternatives considered:
  - Plain CLI output: rejected because it cannot clearly support concurrent discussion state,
    live cost indicators, and persistent visual identity.
  - Web UI: rejected for this scope because it adds deployment and client complexity without
    improving challenge requirements for terminal operators.

## Decision 2: Use Tokio as the async runtime

- Decision: Use Tokio for asynchronous coordination of agent turns, user input, repository
  scanning, and LLM calls.
- Rationale: Requirements include robust handling of concurrent operations, retries, and
  state integrity. Tokio provides structured async primitives, channels, cancellation, and
  timeout controls suitable for race-safe orchestration.
- Alternatives considered:
  - async-std: rejected due to weaker ecosystem alignment with expected crates.
  - Synchronous turn processing: rejected because it harms responsiveness and operator
    intervention handling during long-running LLM calls.

## Decision 3: Use OpenRouter via `openrouter-rs`

- Decision: Integrate OpenRouter through the `openrouter-rs` crate for model access.
- Rationale: User explicitly selected OpenRouter and crate choice. This enables a single
  provider abstraction for multiple models while keeping implementation in Rust.
- Alternatives considered:
  - Direct HTTP requests: rejected because it duplicates client concerns already handled by
    the crate and increases maintenance risk.
  - Different provider SDKs: rejected because they conflict with explicit project direction.

## Decision 4: Persona definitions stored as markdown, loaded at startup

- Decision: Store one markdown file per persona under `personas/`, validate all seven files
  at startup, and block session start on validation failure.
- Rationale: This directly satisfies mandatory requirements for transparency, editability,
  and deterministic startup behavior with fixed roster composition.
- Alternatives considered:
  - Embedded code constants: rejected due to poor maintainability and no non-technical edit
    path.
  - Database-backed personas: rejected as unnecessary operational overhead for this scope.

## Decision 5: Avatar detail schema for system prompts

- Decision: Define an avatar schema that captures biographical context, communication style,
  strengths, weaknesses, behavioral triggers, and interaction dynamics.
- Rationale: Requirements demand visible persona-driven behavior and emergent team dynamics.
  A normalized schema allows deterministic prompt assembly per agent session.
- Alternatives considered:
  - Free-form markdown ingestion only: rejected because prompt consistency and validation are
    weak.
  - Hard-coded prompt templates per persona: rejected due to duplication and low flexibility.

## Decision 6: Grounding strategy for codebase analysis

- Decision: Build a repository context index from discovered files and dependency manifests,
  then require response claims to include evidence references.
- Rationale: Requirements prohibit generic advice and require references to actual files,
  functions, and code sections.
- Alternatives considered:
  - Single-file sampling: rejected because it misses architecture-level context.
  - Pure semantic/no-citation output: rejected due to grounding requirement violations.

## Decision 7: Reliability and error handling policy

- Decision: Implement bounded retries for transient LLM failures, explicit timeout handling,
  and user-visible error messages while preserving conversation state.
- Rationale: Requirements mandate no crashes during normal use and graceful handling of API
  faults.
- Alternatives considered:
  - Fail-fast on first provider error: rejected due to poor operator experience.
  - Infinite retries: rejected due to deadlock and cost risks.

## Decision 8: Session state consistency model

- Decision: Use a single authoritative conversation state store with serialized state
  mutation and event-driven updates to the TUI.
- Rationale: Prevents message races, duplication, and corruption across asynchronous agent
  operations.
- Alternatives considered:
  - Independent per-agent state writes: rejected because ordering and consistency are hard
    to guarantee.
  - Eventually consistent reconciliation: rejected as too complex for challenge scope.

## Decision 9: Persona details extracted from challenge statement

- Decision: Encode the following mandatory persona details into avatar schema and prompts:
  - Sarah (Senior): top performer, highly technical, perfectionist, slower due to quality,
    compensation sensitivity.
  - Kai (Senior): reliable, pragmatic, deep-focus contributor, avoids leadership drama.
  - Tom (Senior): strong legacy context, recent low performance, shallow sometimes incorrect
    reviews, disengaged posture.
  - Lara (Mid): engaged growth trajectory, proactive, can overreach current level, benefits
    from safe failure opportunities.
  - Jonas (Mid): reliable and risk-averse, resists pressure, requests extra time.
  - Andreas (Mid): socially strong, below expectations, needs guidance, repeats mistakes,
    probation status.
  - Nina (Junior): motivated with high potential, confidence erosion under inconsistent
    review feedback, tends to hedge under uncertainty.
- Rationale: These details are explicitly mandatory and must shape behavior in discussion.
- Alternatives considered:
  - Generic role-only personas: rejected because it fails challenge fidelity.

## Decision 10: Scrollable message pane (amendment 2026-03-30)

- Decision: Implement a scrollable message pane using Ratatui's `ListState` for offset
  tracking and the built-in `Scrollbar` widget for the visual scrollbar indicator.
  Auto-scroll to the newest message by default; pin scroll position when the operator
  manually scrolls up; resume auto-scroll when the operator returns to the bottom.
- Rationale: As persona discussions grow — each of seven agents contributing one or more
  messages per question — the chat quickly exceeds the visible terminal height. Without
  scroll, earlier messages become inaccessible while new ones arrive, and operators
  cannot review prior reasoning or evidence references without quitting and restarting.
  The `ListState` approach keeps scroll state fully in Rust, requires no external crate,
  and integrates cleanly with the existing `List` widget used for message rendering.
- Keyboard bindings chosen: vi-style (`j`/`k`, `g`/`G`) plus standard terminal keys
  (arrows, Page Up/Down, Home/End) for broad operator familiarity.
- Alternatives considered:
  - Custom scrolling with raw offset arithmetic: rejected because `ListState` already
    handles this and is idiomatic Ratatui.
  - Always fixed to bottom (no scroll): rejected because it makes prior messages
    inaccessible during active generation and harms usability.
  - External TUI scroll library: rejected as unnecessary given Ratatui's built-in support.

## Resolved Clarifications

All technical context unknowns are resolved for planning:
- Runtime/UI stack finalized (Rust + Ratatui + Tokio)
- LLM integration finalized (`openrouter-rs`)
- Persona profile source and schema approach finalized (markdown + validated avatar schema)
- Message pane scroll strategy finalized (`ListState` + `Scrollbar` widget, auto-scroll
  with operator-pin semantics)
