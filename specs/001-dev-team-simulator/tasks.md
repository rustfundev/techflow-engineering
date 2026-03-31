# Tasks: Interactive Dev Team Simulator

**Input**: Design documents from `/specs/001-dev-team-simulator/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Test tasks are REQUIRED. Include test work for every user story and every bug fix.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Initialize Rust TUI project structure, dependencies, and baseline tooling.

- [X] T001 Initialize Cargo project and core modules in Cargo.toml and src/main.rs
- [X] T002 Create planned module skeleton files in src/app/, src/tui/, src/persona/, src/llm/, src/repo/, and src/chat/
- [X] T003 Create persona seed directory and seven persona files in personas/sarah.md, personas/kai.md, personas/tom.md, personas/lara.md, personas/jonas.md, personas/andreas.md, and personas/nina.md
- [X] T004 [P] Configure formatting and linting defaults in rustfmt.toml and clippy.toml
- [X] T005 [P] Configure tracing/logging bootstrap in src/app/config.rs and src/main.rs
- [X] T006 [P] Add test module scaffolding in tests/unit/.gitkeep, tests/integration/.gitkeep, and tests/contract/.gitkeep
- [X] T065 [P] Configure CI pipeline with cargo fmt --check, cargo clippy -- -D warnings, and cargo test in .github/workflows/ci.yml

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Build shared runtime, schema, orchestration, and error-handling foundations required by all user stories.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T007 Implement app state models and session lifecycle in src/app/state.rs
- [X] T008 [P] Implement avatar profile schema and validation types in src/persona/schema.rs
- [X] T009 [P] Implement persona markdown loader and startup validation in src/persona/loader.rs
- [X] T010 [P] Implement repository scanner and manifest discovery in src/repo/scanner.rs
- [X] T011 Implement grounding reference extraction utilities in src/repo/grounding.rs
- [X] T012 Implement OpenRouter client wrapper in src/llm/client.rs
- [X] T013 Implement retry and timeout policy for LLM calls in src/llm/retry.rs
- [X] T014 Implement conversation orchestrator with serialized state mutation in src/chat/orchestrator.rs
- [X] T015 Implement shared error types and user-facing error mapping in src/app/mod.rs and src/llm/mod.rs
- [X] T068 Define and document public interface boundary for src/chat/consensus.rs before story-specific additions (prevents merge conflicts across phases)
- [X] T049 [P] Implement TUI loading/thinking indicators per agent turn in src/tui/render.rs (moved from US4 — required for all user stories to be independently demonstrable)
- [X] T050 [P] Implement visually distinct agent identity badges in src/tui/layout.rs (moved from US4 — required for FR-003/FR-024 in US1 acceptance criteria)

**Checkpoint**: Foundation ready - user story implementation can now begin in priority order.

---

## Phase 3: User Story 1 - Get Grounded Team Answers (Priority: P1) 🎯 MVP

**Goal**: Operator asks technical questions and receives sequential persona discussion with grounded evidence and confidence context.

**Independent Test**: Run app on a local repository, ask a technical question, and verify responses cite repository files/functions and reference prior agent messages.

### Tests for User Story 1 (REQUIRED) ⚠️

- [X] T016 [P] [US1] Add contract test for sequential persona discussion behavior in tests/contract/test_sequential_discussion.rs
- [X] T017 [P] [US1] Add integration test for grounded technical answer flow in tests/integration/test_grounded_answers.rs
- [X] T018 [P] [US1] Add unit tests for repository grounding extraction in tests/unit/test_repo_grounding.rs
- [X] T060 [P] [US1] Add integration test for operator-triggered consensus summary command in tests/integration/test_consensus_summary.rs
- [X] T066 [P] [US1] Add unit test for claim-without-evidence grounding enforcement in tests/unit/test_prompt_grounding.rs

### Implementation for User Story 1

- [X] T019 [P] [US1] Implement discussion link/reference model for message-to-message linkage in src/chat/mod.rs
- [X] T020 [US1] Implement grounded response assembly with evidence refs in src/chat/consensus.rs
- [X] T021 [US1] Implement agent prompt composition with prior-turn references in src/llm/prompts.rs
- [X] T022 [US1] Implement repository evidence picker for claims in src/repo/grounding.rs
- [X] T023 [US1] Implement startup roster check for exactly seven personas in src/app/state.rs
- [X] T024 [US1] Wire grounded discussion workflow into main loop in src/main.rs
- [X] T025 [US1] Add confidence and uncertainty rendering for final answer in src/tui/render.rs
- [X] T059 [US1] Implement operator-triggered consensus summary command in src/tui/input.rs and src/chat/orchestrator.rs (covers FR-009)
- [X] T067 [US1] Add baseline proactive constraint and unknown-surfacing instructions to agent prompt templates in src/llm/prompts.rs (depends on T021; covers FR-029 for US1 context)
- [X] T061 [US1] Validate UX consistency for persona identity, loading states, and evidence rendering in src/tui/ (constitution Principle III gate for US1)

**Checkpoint**: User Story 1 is independently functional and demo-ready as MVP.

---

## Phase 4: User Story 2 - Build Realistic Delivery Plans (Priority: P2)

**Goal**: Operator receives actionable task plans with sequencing, dependencies, estimate ranges, and proactive unknowns.

**Independent Test**: Ask for an implementation plan and confirm output contains phased steps, dependencies, estimate ranges, and explicit uncertainties tied to repository complexity.

### Tests for User Story 2 (REQUIRED) ⚠️

- [X] T026 [P] [US2] Add contract test for plan output structure in tests/contract/test_plan_contract.rs
- [X] T027 [P] [US2] Add integration test for planning prompt end-to-end flow in tests/integration/test_plan_generation.rs
- [X] T028 [P] [US2] Add unit tests for estimate range and dependency extraction in tests/unit/test_planning_logic.rs

### Implementation for User Story 2

- [X] T029 [P] [US2] Implement plan proposal domain model in src/chat/consensus.rs
- [X] T030 [US2] Implement architecture and dependency manifest summarization in src/repo/scanner.rs (depends on T010)
- [X] T031 [US2] Implement plan synthesis prompt templates in src/llm/prompts.rs
- [X] T032 [US2] Implement proactive unknowns and risk cue generation for planning responses in src/chat/consensus.rs
- [X] T033 [US2] Render structured plan sections (sequence, dependencies, estimate range) in src/tui/render.rs
- [X] T034 [US2] Add operator command handling for explicit planning requests in src/tui/input.rs
- [X] T062 [US2] Validate UX consistency for plan section rendering and operator planning command flow in src/tui/ (constitution Principle III gate for US2)

**Checkpoint**: User Stories 1 and 2 both work independently.

---

## Phase 5: User Story 3 - Surface Risks and Constraints (Priority: P3)

**Goal**: Operator receives ranked risks, mitigations, and explicit disagreement points shaped by persona dynamics.

**Independent Test**: Ask for risk analysis and verify ranked risks include impact, likelihood, mitigation, and unresolved disagreements with persona attribution.

### Tests for User Story 3 (REQUIRED) ⚠️

- [X] T035 [P] [US3] Add contract test for risk output contract in tests/contract/test_risk_contract.rs
- [X] T036 [P] [US3] Add integration test for conflict-to-consensus transition in tests/integration/test_conflict_resolution.rs
- [X] T037 [P] [US3] Add unit tests for risk ranking and disagreement surfacing in tests/unit/test_risk_logic.rs

### Implementation for User Story 3

- [X] T038 [P] [US3] Implement risk item model and ranking utilities in src/chat/consensus.rs
- [X] T039 [US3] Implement persona dynamics rules (friction, confidence effects, disengagement) in src/persona/dynamics.rs
- [X] T040 [US3] Implement disagreement surfacing and persona-attributed conflict summary in src/chat/consensus.rs
- [X] T041 [US3] Implement risk-focused prompt path in src/llm/prompts.rs
- [X] T042 [US3] Render risks, constraints, and disagreement blocks in src/tui/render.rs
- [X] T043 [US3] Support operator conflict-resolution interventions in orchestrator flow in src/chat/orchestrator.rs (note: also extends T059/T051 orchestrator; review interface boundary from T068)
- [X] T063 [US3] Validate UX consistency for risk blocks, disagreement display, and conflict-resolution interaction flow in src/tui/ (constitution Principle III gate for US3)

**Checkpoint**: User Stories 1-3 are independently functional.

---

## Phase 6: User Story 4 - Operate Live Group Chat (Priority: P3)

**Goal**: Operator can intervene at any time, observe thinking states, and track cumulative token cost per session.

**Independent Test**: During active agent generation, submit operator guidance and verify subsequent responses adapt while UI shows loading states and cumulative dollar token cost updates after each agent turn.

### Tests for User Story 4 (REQUIRED) ⚠️

- [X] T044 [P] [US4] Add contract test for session chat behavior and operator intervention in tests/contract/test_session_chat_contract.rs
- [X] T045 [P] [US4] Add integration test for token-cost counter updates in tests/integration/test_cost_counter.rs
- [X] T046 [P] [US4] Add unit tests for async state integrity (no lost/duplicate messages) in tests/unit/test_state_integrity.rs

### Implementation for User Story 4

- [X] T047 [P] [US4] Implement token cost ledger and cumulative cost updates in src/chat/cost.rs
- [X] T048 [US4] Integrate OpenRouter usage metadata into cost ledger updates in src/llm/client.rs
- [X] T051 [US4] Implement live operator message interruption handling in src/tui/input.rs and src/chat/orchestrator.rs (extends T059; review T068 interface boundary)
- [X] T052 [US4] Add retry-surfaced error UI states without application crash in src/tui/render.rs and src/llm/retry.rs
- [X] T064 [US4] Validate UX consistency for cost counter, full agent identity display, and interactive session flow in src/tui/ (constitution Principle III gate for US4)

**Checkpoint**: All user stories are independently functional.

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Hardening, docs alignment, and final quality/performance verification.

- [X] T053 [P] Add regression tests for startup persona validation failures in tests/integration/test_persona_startup_validation.rs
- [X] T054 [P] Add p95 startup and response timing benchmark checks in tests/integration/test_performance_budgets.rs
- [X] T055 Run full quality gates and fix all findings (cargo fmt --check, cargo clippy -- -D warnings, cargo test) in Cargo.toml and src/main.rs
- [X] T056 [P] Finalize quickstart validation updates in specs/001-dev-team-simulator/quickstart.md
- [X] T057 [P] Document architecture and trade-off decisions in DECISIONS.md
- [X] T069 [P] Create README.md with complete setup instructions, environment and API key configuration, target repository usage guidance, and startup documentation
- [X] T058 Perform end-to-end manual validation from quickstart checklist and capture notes in specs/001-dev-team-simulator/research.md

---

## Phase 8: Scrollable Chat Amendment (Plan amendment 2026-03-30)

**Purpose**: Implement scrollable message pane per contracts/scroll-ui-contract.md so
operators can review history while personas are actively generating replies.

**Independent Test**: While a persona is generating, scroll up through prior messages and
verify the view stays pinned at the operator's chosen position; then press End/G and
verify auto-scroll resumes and new messages appear at the bottom.

### Tests for Scroll Amendment (REQUIRED) ⚠️

> **NOTE: Write these tests FIRST, ensure they FAIL before implementation**

- [X] T070 [P] [US4] Add unit tests for ScrollState auto-scroll, pinned-scroll, and offset clamp behavior in tests/test_scroll_behavior.rs
- [X] T071 [P] [US4] Add integration test for scroll state preservation when new messages arrive during generation in tests/test_scroll_behavior.rs

### Implementation for Scroll Amendment

- [X] T072 [US4] Add `ScrollState` struct (offset: usize, pinned: bool) and mutation methods to src/app/state.rs (depends on tests T070)
- [X] T073 [US4] Replace direct `List` render with `render_stateful_widget` + `ListState` for offset-based message display in src/tui/render.rs (depends on T072)
- [X] T074 [US4] Add vertical `Scrollbar` widget alongside message list using `ScrollbarState` in src/tui/render.rs (depends on T073)
- [X] T075 [US4] Implement auto-scroll logic in main event loop — update `ScrollState.offset` when not pinned and new messages arrive in src/main.rs (depends on T072, T073)
- [X] T076 [P] [US4] Add scroll key bindings (↑↓jkgG, Page Up/Down, Home/End) to `handle_key_event` in src/tui/input.rs (depends on T072)
- [X] T077 [US4] Add pinned-scroll visual indicator ("↑ scrolled — press End to resume") in input bar area in src/tui/render.rs (depends on T074, T075)
- [X] T078 [US4] Validate scroll behavior against contracts/scroll-ui-contract.md: auto-scroll, pinned mode, keyboard navigation, scrollbar thumb position (constitution Principle III gate for scroll amendment)
- [X] T079 Run full quality gates (cargo fmt --check, cargo clippy -- -D warnings, cargo test) to confirm scroll implementation passes all checks

**Checkpoint**: Message pane is fully scrollable; auto-scroll and pinned-scroll modes both work during live generation.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies - can start immediately.
- **Phase 2 (Foundational)**: Depends on Phase 1 - blocks all user stories. Now includes T049, T050, T068.
- **Phase 3 (US1)**: Depends on Phase 2 completion. Now includes T059, T060, T061, T066, T067.
- **Phase 4 (US2)**: Depends on Phase 2 completion; T030 depends on T010 explicitly.
- **Phase 5 (US3)**: Depends on Phase 2 completion; T043 should follow T059 (orchestrator interface).
- **Phase 6 (US4)**: Depends on Phase 2 completion; T051 extends T059 (operator intervention).
- **Phase 7 (Polish)**: Depends on all implemented user stories. Now includes T069.
- **Phase 8 (Scroll Amendment)**: Can start after Phase 2 (touches only tui, input, and state modules). T073 depends on T072; T074 depends on T073; T075 depends on T072 + T073; T076 depends on T072; T077 depends on T074 + T075.

### User Story Dependency Graph

- **US1 (P1)**: Foundational base; T059 establishes summary command used by all phases.
- **US2 (P2)**: Builds on US1 grounding and T010 scanner; T030 explicitly depends on T010.
- **US3 (P3)**: Builds on US1/US2 context; T043 extends orchestrator established by T059.
- **US4 (P3)**: Builds on US1 orchestration; T051 extends T059 for live interruption.

### Parallel Opportunities

- Setup: T004, T005, T006, T065 can run in parallel after T001-T003.
- Foundational: T008, T009, T010 can run in parallel; T012 and T013 can run in parallel; T049 and T050 can run in parallel after T007.
- US1: T016-T018, T060, T066 parallel tests; T019 and T022 parallel implementation subtasks.
- US2: T026-T028 parallel tests; T029 and T030 parallel implementation subtasks.
- US3: T035-T037 parallel tests; T038 and T039 parallel implementation subtasks.
- US4: T044-T046 parallel tests; T047 independent implementation subtask.
- Scroll Amendment: T070 + T071 parallel tests; T076 parallel with T073-T075 (different file).

---

## Parallel Example: User Story 1

```bash
Task: "T016 [US1] tests/contract/test_sequential_discussion.rs"
Task: "T017 [US1] tests/integration/test_grounded_answers.rs"
Task: "T018 [US1] tests/unit/test_repo_grounding.rs"
```

## Parallel Example: User Story 2

```bash
Task: "T026 [US2] tests/contract/test_plan_contract.rs"
Task: "T027 [US2] tests/integration/test_plan_generation.rs"
Task: "T028 [US2] tests/unit/test_planning_logic.rs"
```

## Parallel Example: User Story 3

```bash
Task: "T035 [US3] tests/contract/test_risk_contract.rs"
Task: "T036 [US3] tests/integration/test_conflict_resolution.rs"
Task: "T037 [US3] tests/unit/test_risk_logic.rs"
```

## Parallel Example: User Story 4

```bash
Task: "T044 [US4] tests/contract/test_session_chat_contract.rs"
Task: "T045 [US4] tests/integration/test_cost_counter.rs"
Task: "T046 [US4] tests/unit/test_state_integrity.rs"
```

## Parallel Example: Scroll Amendment

```bash
Task: "T070 [US4] tests/test_scroll_behavior.rs (unit tests)"
Task: "T071 [US4] tests/test_scroll_behavior.rs (integration tests)"
# After T072: T076 and T073 can start in parallel (different files)
Task: "T073 [US4] src/tui/render.rs (StatefulWidget + ListState)"
Task: "T076 [US4] src/tui/input.rs (scroll key bindings)"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup.
2. Complete Phase 2: Foundational.
3. Complete Phase 3: User Story 1.
4. Validate grounded answers and sequential discussion behavior.
5. Demo MVP.

### Incremental Delivery

1. Setup + Foundational
2. Deliver US1 (grounded answers)
3. Deliver US2 (planning/estimation)
4. Deliver US3 (risks/constraints/dynamics)
5. Deliver US4 (live intervention + cost/UX states)
6. Polish + reliability/performance hardening

### Parallel Team Strategy

1. Team completes Phases 1-2 together.
2. Then split by story:
   - Developer A: US2 planning pipeline
   - Developer B: US3 risk/dynamics pipeline
   - Developer C: US4 UI/cost/reliability pipeline
3. Rejoin for Phase 7 polish and validation.

---

## Notes

- [P] tasks = different files, no dependencies on incomplete tasks.
- [Story] labels map every story task to spec user stories for traceability.
- Every task includes a concrete file path to be directly executable by an implementation agent.
- Tests are included for every user story per feature requirements and constitution policy.
