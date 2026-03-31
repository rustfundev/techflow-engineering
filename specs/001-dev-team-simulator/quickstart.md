# Quickstart: Interactive Dev Team Simulator

## Prerequisites

- Rust toolchain installed (`rustup`, stable toolchain)
- Terminal with TTY support
- OpenRouter API key

## Environment setup

1. Set API key:

```bash
export OPENROUTER_API_KEY="<your-key>"
```

2. Ensure required persona files exist under `personas/`:

```text
personas/sarah.md
personas/kai.md
personas/tom.md
personas/lara.md
personas/jonas.md
personas/andreas.md
personas/nina.md
```

## Run in development

```bash
cargo run -- --repo /absolute/path/to/target/repository
```

## Expected startup behavior

- Application validates repository path
- Application validates all 7 persona markdown files
- Session starts only if validation passes
- TUI shows persona identities, chat pane, loading state area, and token cost counter

## Quality checks

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

## Manual verification checklist

- Ask a technical question and confirm responses reference repository files/functions.
- Interrupt discussion mid-flow and confirm agents incorporate operator correction.
- Request a plan and confirm sequencing, dependencies, and estimate range are present.
- Request risks and confirm ranked risks with mitigation guidance.
- Trigger a provider failure scenario and confirm clean error handling without crash.
