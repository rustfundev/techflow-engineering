# Contract: Persona Markdown Schema

## Purpose

Define the required avatar detail format loaded at application startup and converted into
agent system prompts.

## File-level contract

- Directory: `personas/`
- Cardinality: exactly 7 files
- One file per persona
- Required persona names: `sarah`, `kai`, `tom`, `lara`, `jonas`, `andreas`, `nina`

## Required markdown shape

Each file must contain all fields below as markdown headings with non-empty content:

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
balanced

## Conflict Triggers
- Low-quality proposals

## Collaboration Bias
Pushes for quality guardrails

## Behavior Rules
- Reference prior agent statements
- Ground technical claims in repository evidence
```

## Validation contract

- Startup fails if:
  - any required persona file is missing,
  - file cannot be parsed,
  - required heading content is empty,
  - duplicate persona names are detected.
- Startup error output must include filename and failed rule.

## Prompt assembly contract

Generated system prompt per persona must include:
- persona identity and role context,
- strengths and weaknesses,
- communication style and risk posture,
- required discussion behavior (sequential interaction, grounding, disagreement surfacing),
- challenge-specific dynamic cues (for example, Tom's shallow review tendency affecting Nina).
