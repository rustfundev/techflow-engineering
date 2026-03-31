<!--
Sync Impact Report
- Version change: N/A -> 1.0.0
- Modified principles:
  - N/A (initial adoption)
- Added sections:
  - Engineering Standards
  - Delivery Workflow & Quality Gates
- Removed sections:
  - Placeholder Principle 5 section from template (consolidated into 4 adopted principles)
- Templates requiring updates:
  - ✅ updated: .specify/templates/plan-template.md
  - ✅ updated: .specify/templates/spec-template.md
  - ✅ updated: .specify/templates/tasks-template.md
  - ✅ no updates needed: .specify/templates/commands/*.md (directory not present)
  - ✅ no updates needed: README.md and docs/ (not present)
- Follow-up TODOs:
  - None
-->

# Techflow Engineering Constitution

## Core Principles

### I. Code Quality Is Non-Negotiable
All production changes MUST pass formatting, linting, and static analysis checks in CI
before merge. Every change MUST be reviewed by at least one other engineer, and review
feedback MUST be resolved or explicitly documented before approval. Refactoring MUST
preserve behavior unless the related spec and acceptance criteria are updated. Rationale:
code quality controls reduce defects, lower long-term maintenance costs, and keep changes
safe to evolve.

### II. Testing Defines Completion
Every functional change MUST include automated tests at the appropriate level (unit,
integration, and end-to-end where user flows change). Bug fixes MUST include a regression
test that fails before the fix and passes after. Merges are blocked when required tests
fail, are missing, or are skipped without written justification approved in review.
Rationale: reliable automated verification is the only scalable way to prevent regressions.

### III. User Experience Must Stay Consistent
User-facing changes MUST follow the established design system, interaction patterns, and
terminology for the product surface they modify. New UI components MUST meet accessibility
requirements equivalent to WCAG 2.1 AA for keyboard navigation, focus visibility, and
contrast. Any intentional deviation from current UX patterns MUST be documented in the
spec with rationale and approval. Rationale: consistent UX improves usability, trust, and
learnability while reducing support burden.

### IV. Performance Requirements Are Product Requirements
Each feature spec MUST define measurable performance budgets for impacted workflows
(latency, throughput, memory, startup/render time, or equivalent). Implementations MUST
demonstrate budget compliance through benchmarks, load tests, or production-like profiling
before release. A change that breaches approved budgets MUST be treated as incomplete
unless an exception is documented and time-bounded. Rationale: performance directly
affects user outcomes and cannot be deferred as optional technical debt.

## Engineering Standards

- Specifications MUST include functional requirements and measurable non-functional
  requirements for quality, testing, UX consistency, and performance.
- Plans MUST define explicit constitution gates and record any exceptions in a complexity
  or risk log with owner and expiry.
- Task breakdowns MUST include quality tasks (lint/static analysis), testing tasks,
  UX validation tasks, and performance validation tasks for each impacted story.
- Definition of Done for any change includes passing CI checks, updated tests, and
  evidence that UX and performance criteria were validated.

## Delivery Workflow & Quality Gates

1. Spec phase: capture acceptance criteria, UX consistency expectations, accessibility
   checks, and performance budgets.
2. Plan phase: run Constitution Check against all four core principles before design and
   re-run before implementation begins.
3. Implementation phase: write and execute tests continuously; keep quality checks green;
   validate UX and performance on realistic environments.
4. Review and release phase: block merge on any unmet gate unless a documented exception
   is approved with mitigation and a due date.

## Governance

This constitution supersedes local team habits when conflicts arise. Amendments require
all of the following: (1) a pull request that describes the exact change and rationale,
(2) review and approval from engineering maintainers, and (3) updates to affected
templates and guidance docs in the same change.

Versioning policy for this constitution follows semantic versioning:
- MAJOR: Removal or redefinition of a principle/policy that changes governance behavior.
- MINOR: Addition of a new principle/section or materially expanded mandatory guidance.
- PATCH: Clarification, wording improvement, or formatting updates without policy change.

Compliance is reviewed at spec approval, plan approval, and pull request review. Reviewers
MUST verify explicit evidence for code quality, testing, UX consistency, and performance
requirements before approving delivery.

**Version**: 1.0.0 | **Ratified**: 2026-03-29 | **Last Amended**: 2026-03-29
