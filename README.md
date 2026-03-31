# TechFlow Dev Team Simulator

A terminal-based multi-agent chat that simulates a real engineering team discussing
any local codebase. Point it at a repository, ask a question, and watch seven
AI-powered personas with distinct personalities — strengths, weaknesses, and
interpersonal dynamics — debate, collaborate, and deliver answers grounded in
the actual code.

```
┌─ TechFlow Dev Team Simulator  │  Session cost: $0.0000  │  [/summary] [/plan] [/risks] [q] ─┐
│                                                                                  │ Personas  │
│ [S] Sarah                                                                        │           │
│   I can see the authentication logic lives in src/auth.rs — the                 │   Sarah   │
│   `verify_token` function on line 42 is the main entry point.                   │   Kai     │
│   There are no tests for the refresh flow, which is a significant risk.          │   Tom     │
│                                                                                  │   Lara    │
│ [K] Kai                                                                          │   Jonas   │
│   Agreed. src/auth.rs:42. Worth noting the middleware in                         │   Andreas │
│   src/middleware/auth.rs depends on it — any change propagates there.            │ ⟳ Nina    │
│                                                                                  │           │
│ [T] Tom                                                                          │ ⟳ Nina    │
│   Looks fine to me, we've always done it this way.                               │    thinking│
│                                                                                  ├───────────┤
│ > Where is rate limiting enforced?                  █                            │           │
└──────────────────────────────────────────────────────────────────────────────────┘
```

---

## What it does

- **Grounded answers** — every technical claim is tied to actual repository files,
  functions, and code sections. Generic advice is rejected.
- **Sequential team discussion** — seven personas respond in turn, agreeing with,
  challenging, or building on what the previous agent said.
- **Realistic team dynamics** — Sarah's perfectionism slows plans. Tom's shallow
  reviews erode Nina's confidence. Kai disengages from unresolved conflict.
  Jonas argues for conservative timelines. These traits are always on.
- **System commands** — `/plan`, `/risks`, and `/summary` produce single consolidated
  system responses, not another seven-agent round.
- **Live cost counter** — cumulative session cost in dollars updates after every
  agent turn.
- **Scrollable history** — scroll up while agents are replying; auto-scroll resumes
  when you reach the bottom.

---

## The Team

| Persona | Role | Defining trait |
|---------|------|---------------|
| **Sarah** | Senior Developer | Perfectionist. Thorough but slow. Flags quality issues everywhere. |
| **Kai** | Senior Developer | Pragmatic, reliable, low-drama. Disengages when discussions loop. |
| **Tom** | Senior Developer | Deep legacy knowledge, currently disengaged. Shallow reviews. |
| **Lara** | Mid-Level Developer | Enthusiastic, high growth trajectory. Occasionally overreaches. |
| **Jonas** | Mid-Level Developer | Risk-averse, methodical. Always asks for more time. |
| **Andreas** | Mid-Level Developer | Friendly, well-liked, on probation. Repeats mistakes. Needs guidance. |
| **Nina** | Junior Developer | High potential, confidence eroded by Tom's inconsistent reviews. |

Persona behaviour is loaded from `personas/*.md` at startup. Edit any file and
restart to change a persona's traits, strengths, or weaknesses.

---

## Prerequisites

| Requirement | Notes |
|-------------|-------|
| **Rust stable 1.76+** | Install via [rustup.rs](https://rustup.rs/) |
| **OpenRouter API key** | Sign up at [openrouter.ai](https://openrouter.ai) |
| **Linux or macOS terminal** | Must support TTY raw mode |

---

## Quick start

```bash
# 1. Clone
git clone <repo-url>
cd techflow-engineering

# 2. Set API key
export OPENROUTER_API_KEY="sk-or-..."

# 3. Build
cargo build --release

# 4. Run against any local repository
cargo run --release -- --repo /path/to/any/repo
```

To run the simulator against its own source code:

```bash
cargo run --release -- --repo .
```

---

## CLI options

```
techflow-simulator --repo <PATH> [OPTIONS]

OPTIONS:
  --repo <PATH>             Local repository to analyse (required)
  --personas-dir <DIR>      Persona markdown directory   [default: ./personas]
  --api-key <KEY>           OpenRouter API key            [env: OPENROUTER_API_KEY]
  --model <MODEL>           LLM model identifier          [default: anthropic/claude-3.5-haiku]
  --max-retries <N>         Retry attempts on API errors  [default: 3]
  --llm-timeout-secs <N>    Per-call timeout in seconds   [default: 60]
```

---

## Using the chat

### Layout

```
┌──────────────── header: title + cost counter + hint bar ────────────────────┐
│                                                                               │
│   Chat pane (scrollable)                          │  Persona panel (right)   │
│   All agent and operator messages appear here.    │  Shows the team roster   │
│   Use ↑↓ / Page Up-Down / Home / End to scroll.   │  and who is thinking.    │
│                                                   │                          │
├──────────────── input bar ────────────────────────┴──────────────────────────┤
│  > type your message and press Enter                                    █     │
└──────────────────────────────────────────────────────────────────────────────┘
```

### Discussion commands

| Input | What happens |
|-------|-------------|
| Any question or statement | All seven agents respond in sequence |
| `/plan [topic]` | Single consolidated delivery plan |
| `/risks [topic]` | Single ranked risk and constraint analysis |
| `/summary` | Single consensus summary of the current discussion |
| `q` | Quit (when input buffer is empty) |
| `Ctrl+C` / `Esc` | Quit |

Natural language triggers the same modes:
- `"estimate this refactor"` → planning
- `"what could go wrong?"` → risk analysis
- `"summarise what we agreed"` → consensus summary

### Scroll controls

| Key | Action |
|-----|--------|
| `↑` / `k` | Scroll up one line |
| `↓` / `j` | Scroll down one line |
| `Page Up` | Scroll up one viewport |
| `Page Down` | Scroll down one viewport |
| `Home` / `g` | Jump to top |
| `End` / `G` | Jump to bottom and resume auto-scroll |

Auto-scroll is active by default. Scrolling up pauses it; reaching the bottom
resumes it. A yellow hint in the input bar shows when auto-scroll is paused.

---

## Persona files

Each persona lives in a single markdown file under `personas/`. The schema is:

```markdown
# Name
Sarah

## Role
Senior Developer

## Joined
March 2024

## Core Traits
- Technically very strong
- Perfectionist

## Strengths
- Deep code quality focus

## Weaknesses
- Can over-optimize and slow decisions

## Communication Style
Direct, high-standard, detail-heavy

## Risk Posture
balanced            # high-caution | balanced | speed-biased

## Conflict Triggers
- Low-quality proposals

## Collaboration Bias
Pushes for quality guardrails

## Behavior Rules
- Reference prior agent statements
- Ground technical claims in repository evidence
```

**Startup rules:**
- All seven files must be present (`sarah.md`, `kai.md`, `tom.md`, `lara.md`,
  `jonas.md`, `andreas.md`, `nina.md`).
- Each file must have non-empty `## Strengths` and `## Weaknesses` sections.
- Duplicate persona names and malformed files block session start.
- Edit any file and restart — changes are picked up immediately.

Full schema reference: `specs/001-dev-team-simulator/contracts/persona-schema.md`

---

## How grounding works

Every agent prompt requires:
1. Technical claims to reference a specific repository **file, function, or section** by name.
2. Any statement that cannot be grounded to be explicitly labelled `ASSUMPTION:`.

The simulator scans the target repository at startup, indexes source files, and
detects dependency manifests (`Cargo.toml`, `package.json`, `go.mod`, etc.).
This context is injected into every prompt. Agents that produce vague generic
advice are failing the grounding contract — edit their `Behavior Rules` to reinforce it.

---

## Architecture overview

```
src/
├── main.rs           Event loop: TUI draw → orchestrator events → keyboard input
├── app/
│   ├── state.rs      Session state, scroll state, action guard (single-action mutex)
│   └── config.rs     CLI argument parsing
├── tui/
│   ├── render.rs     Ratatui layout, line-sliced message pane, scrollbar
│   ├── layout.rs     Layout helpers, persona colour palette
│   └── input.rs      Key event → InputAction, command parsing, scroll actions
├── persona/
│   ├── schema.rs     AvatarProfile struct, system prompt builder, validation
│   ├── loader.rs     Markdown → AvatarProfile, startup roster validation
│   └── dynamics.rs   Runtime interpersonal dynamics (Tom→Nina, Kai disengagement…)
├── llm/
│   ├── client.rs     openrouter-rs wrapper, token cost estimation
│   ├── prompts.rs    Turn prompt builder: grounding enforcement, dynamic context
│   └── retry.rs      Exponential backoff, user-facing error messages
├── repo/
│   ├── scanner.rs    Directory walk, manifest detection, file index
│   └── grounding.rs  Evidence reference extraction from response text
└── chat/
    ├── orchestrator.rs  Sequential multi-agent round, system response path, summary
    ├── consensus.rs     GroundedResponse, ConsensusSnapshot, PlanProposal, RiskItem
    ├── model.rs         Message, MessageId, AuthorType, MessageStatus
    └── cost.rs          SessionCost, CostLedgerEntry

personas/             Seven persona definition files
tests/                Integration, contract, unit tests (117 tests)
.github/workflows/    CI: fmt + clippy + test on every push
```

### Key design decisions

| Decision | Rationale |
|----------|-----------|
| Sequential agent turns | Enables genuine inter-agent references; parallel calls produce isolated opinions |
| `ListState` replaced with line pre-slicing | `Paragraph::scroll()` offset is in visual rows (after wrap); logical-line pre-slicing is correct |
| Single `Mutex<AppState>` | Prevents message loss, duplication, or ordering violations under concurrent async operations |
| `try_begin_action()` guard | Ensures only one LLM task runs at a time; blocks duplicate command dispatches |
| `/plan` and `/risks` as system responses | Avoids triggering a full seven-agent round for utility commands |
| `openrouter-rs` 0.7 | Crate specified by challenge; 0.1 was yanked; 0.7 has a materially different builder API |

Full decision log: `DECISIONS.md`

---

## Development

### Quality gates

```bash
cargo fmt --check               # Formatting
cargo clippy -- -D warnings     # Linting (zero warnings policy)
cargo test                      # All 117 tests
```

### Running specific test suites

```bash
cargo test --lib                                    # Unit tests
cargo test --test test_scroll_behavior              # Scroll state
cargo test --test test_persona_startup_validation   # Startup regression
cargo test --test test_performance_budgets          # Timing budgets
cargo test tui::input::tests                        # Command parsing
```

### Adding or changing a persona

1. Edit the relevant file in `personas/`.
2. Restart the simulator.
3. Startup validation will report any field or schema issues.

### Adding a new agent interaction pattern

The `src/persona/dynamics.rs` module computes per-turn context hints based on
who spoke last. Add a new `match` arm for the persona name and push guidance
strings into the `hints` vec.

---

## Troubleshooting

| Symptom | Fix |
|---------|-----|
| `Failed to load persona files` | Verify all seven `.md` files exist in `personas/` and have non-empty Strengths / Weaknesses |
| `Required persona 'X' is missing` | File name must match exactly: `sarah.md`, `kai.md`, etc. |
| `API error: 401 Unauthorized` | Check `OPENROUTER_API_KEY` is exported in the current shell |
| `Timeout after 60s` | Increase `--llm-timeout-secs`; check network and OpenRouter status |
| Messages not scrolling to bottom | Press `End` or `G` to jump to bottom and resume auto-scroll |
| Input `q` not quitting | `q` quits only when the input buffer is empty — clear the buffer first |
| Terminal looks garbled | Run in a terminal with full TTY support: Alacritty, kitty, iTerm2, or WezTerm |
| Agents give generic non-grounded answers | The target repository may have too few source files; try a larger codebase |

---

## License

MIT
