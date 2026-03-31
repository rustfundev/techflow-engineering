# Contract: Session Chat Behavior

## Session start contract

- Input: local repository path
- Preconditions:
  - repository path exists and is readable,
  - persona roster validates to exactly 7 required personas,
  - startup validation completes.
- Output:
  - active session ID,
  - loaded persona identities,
  - initial token cost = `$0.00`.

## Discussion turn contract

- Turn model: sequential persona discussion (not independent parallel opinion dumps).
- For each persona turn:
  - response references prior persona/operator context,
  - technical claims include grounding references where available,
  - uncertainty is called out explicitly when grounding is incomplete,
  - cost counter updates after response persistence.

## Operator interaction contract

- Operator may send input at any point.
- Agent orchestrator must incorporate operator input in subsequent turns.
- UI must display loading/thinking indicator while responses are being generated.

## Consensus and disagreement contract

- Discussion output must converge toward consolidated outcome.
- If convergence is partial, unresolved disagreements must be listed explicitly.
- Risk/constraint prompts must include ranked risks, impact/likelihood, and mitigations.

## Reliability and failure contract

- Timeouts, rate limits, and transient provider errors use bounded retries.
- Exhausted retries produce clean user-visible error messages without app crash.
- Async state guarantees:
  - no lost messages,
  - no duplicate persisted messages,
  - no corrupted session thread ordering.
