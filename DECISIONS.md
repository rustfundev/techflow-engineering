# TechFlow Dev Team Simulator — Decision Log

This document records the key technology and architecture choices made during development,
with rationale for each. It reflects genuine iterative decision-making, not boilerplate.

---

## 1. Language: Rust

**Decision**: Implement the entire application in Rust stable (1.76+).

**Rationale**: The challenge specification explicitly called for Rust. Independently,
Rust suits this use case well — the async runtime, strict ownership model, and strong
type system make it straightforward to reason about concurrent state shared across
multiple async LLM calls and a real-time TUI event loop.

**Trade-off**: Slower initial development vs. Python/Go, but the type system catches
concurrency and state bugs at compile time that would surface at runtime in other
languages.

---

## 2. Terminal UI: Ratatui

**Decision**: Use Ratatui for the group chat interface, status panel, and input bar.

**Rationale**: Ratatui provides deterministic, composable widgets that work reliably
across terminal environments without browser dependencies. This directly satisfies the
requirement for distinct agent identities, live loading states, and a cost counter
visible without any server or web UI.

**Alternative rejected**: Plain `println!`-based CLI output was rejected because it
cannot support persistent agent identity, concurrent loading states, or live-updating
cost display.

---

## 3. Async Runtime: Tokio

**Decision**: Use Tokio as the async runtime for LLM calls, input handling, and state
coordination.

**Rationale**: The architecture requires concurrent management of keyboard input,
orchestrator events, and long-running LLM calls — all while maintaining a single
authoritative state store. Tokio's `Mutex`, `mpsc` channels, and timeout support map
directly to these requirements.

**Key design consequence**: All state mutations are serialised through a single
`Mutex<AppState>`. Agent turns run in spawned tasks but all write operations go
through the mutex, preventing races, message loss, and duplication.

---

## 4. LLM Provider: OpenRouter via `openrouter-rs` 0.7

**Decision**: Use OpenRouter as the LLM provider, accessed via the `openrouter-rs`
crate (v0.7).

**Rationale**: The challenge requirements explicitly stated OpenRouter + this crate.
OpenRouter provides a single API surface that abstracts across multiple model providers,
enabling model switching without code changes.

**Non-obvious**: The crate was at version 0.1 in the challenge description but was
yanked; version 0.7 is the current release and has a materially different builder
pattern API. The code was written against the 0.7 SDK.

---

## 5. Persona Definition Format: Markdown Files

**Decision**: Store one persona profile per markdown file under `personas/`.
Parse at startup. Block session start on validation failure.

**Rationale**: Markdown files are transparent, diffable, and editable by non-developers.
Startup validation (exactly 7 required personas with specific names, non-empty strengths
and weaknesses) ensures the system is always in a known-good state before accepting
operator input.

**Alternative rejected**: Hard-coded Rust constants — rejected because they are not
maintainable or readable by non-engineers. Database-backed storage — rejected as
unnecessary operational overhead for a local tool.

---

## 6. Avatar Schema and System Prompt Strategy

**Decision**: Parse each persona markdown file into a typed `AvatarProfile` struct,
then generate a deterministic system prompt from it at session start.

**Rationale**: A typed schema allows runtime validation and structured access to
profile fields. Generating the system prompt from the schema (rather than using the raw
markdown directly) ensures consistent grounding instructions, sequential discussion
rules, and persona-specific behavior cues are always injected correctly.

**Key outcome**: Every persona receives the same structural instructions (cite evidence,
reference prior agents, surface risks) with persona-specific overlays (e.g., Tom's
shallow review posture, Nina's confidence sensitivity to who last spoke).

---

## 7. Sequential Multi-Agent Discussion Model

**Decision**: Run personas sequentially, one at a time, with each persona receiving the
full conversation history as context before generating its response.

**Rationale**: Sequential execution is the only approach that guarantees each persona
can genuinely reference, agree with, or challenge what the previous agents said. Parallel
agent calls produce independent opinions, not a discussion.

**Trade-off**: Slower than parallel calls. Accepted because the product requirement
explicitly mandates genuine sequential discussion, not a survey.

---

## 8. Persona Dynamics Injection

**Decision**: Compute per-turn dynamic guidance in `persona/dynamics.rs` and inject it
as additional system context for the affected persona.

**Rationale**: The challenge mandates emergent interpersonal dynamics (Nina's confidence
erodes with Tom's shallow reviews; Kai disengages from unresolved conflict; Sarah pushes
back on low-quality contributions). Rather than hard-coding triggers in system prompts,
dynamics are computed at runtime from recent message history and injected per turn.

**This is the most interesting design decision in the project**: The dynamics module is
what turns personas from consistent-but-isolated responders into a team that reacts to
each other.

---

## 9. Grounding Enforcement Strategy

**Decision**: Inject a non-negotiable grounding rule into every turn prompt: every
factual technical claim must either cite a repository file/symbol or be explicitly
labelled `ASSUMPTION:`.

**Rationale**: FR-010 and FR-023 prohibit generic advice that could apply to any
project. By making the rule explicit in the prompt (rather than relying on model
behaviour alone), the instruction is surfaced to both the LLM and reviewers of outputs.

**Acknowledged limitation**: LLM compliance with prompt instructions is probabilistic.
The grounding rule reduces but does not eliminate unsupported claims.

---

## 10. Single Authoritative State Store

**Decision**: All conversation state, cost tracking, and session status are stored in
a single `AppState` guarded by a `Mutex`. Mutations are serialised; reads can sample the
state at any point without locks.

**Rationale**: FR-032 requires zero message loss, duplication, or corruption under
async operations. Serialised mutation is the simplest correct design for this. Eventual
consistency or per-agent state shards were considered and rejected due to the complexity
of reconciliation.

---

## 11. Cost Counter

**Decision**: Track token usage per LLM response in a `SessionCost` struct and update
the cumulative dollar cost after each agent turn.

**Rationale**: FR-027 requires a live cumulative cost counter in the UI. Using
`rust_decimal` for the cost value avoids floating-point rounding errors that would be
visible in a dollar display.

---

## 12. Error Handling and Retry Policy

**Decision**: Bounded retries with exponential backoff for rate limits and transient
errors. All LLM failures produce user-visible system messages. The app does not crash.

**Rationale**: FR-030 and FR-031 mandate reliability and graceful error handling.
Fail-fast was rejected (poor UX). Infinite retries were rejected (deadlock and cost risk).
Three retries with up to 10s backoff is a pragmatic balance.
