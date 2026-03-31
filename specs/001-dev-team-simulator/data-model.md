# Data Model: Interactive Dev Team Simulator

## 1) RepositoryWorkspace

- Description: A local code repository context used for analysis and grounding.
- Fields:
  - `workspace_id` (string, required, unique)
  - `root_path` (string, required)
  - `detected_manifests` (list<string>, required)
  - `file_index_status` (enum: `pending`, `ready`, `failed`, required)
  - `indexed_at` (datetime, optional)
  - `index_warnings` (list<string>, optional)
- Validation rules:
  - `root_path` must exist and be readable.
  - `file_index_status=ready` requires at least one scanned source file or manifest.

## 2) AvatarProfile (persona detail schema)

- Description: Normalized persona record used to build agent system prompt at session start.
- Fields:
  - `persona_id` (string, required, unique)
  - `name` (string, required, one of: Sarah, Kai, Tom, Lara, Jonas, Andreas, Nina)
  - `role_level` (enum: `senior`, `mid`, `junior`, required)
  - `join_date` (string, required)
  - `core_traits` (list<string>, min 2, required)
  - `strengths` (list<string>, min 1, required)
  - `weaknesses` (list<string>, min 1, required)
  - `communication_style` (string, required)
  - `risk_posture` (enum: `high-caution`, `balanced`, `speed-biased`, required)
  - `conflict_triggers` (list<string>, required)
  - `collaboration_bias` (string, required)
  - `behavior_rules` (list<string>, required)
  - `source_file` (string, required)
- Validation rules:
  - Exactly seven valid `AvatarProfile` records must load at startup.
  - Duplicate `name` values are invalid.
  - Missing `strengths` or `weaknesses` blocks session start.
  - `source_file` must map one-to-one with persona record.

## 3) AvatarPromptContext

- Description: Runtime prompt payload assembled from AvatarProfile and challenge constraints.
- Fields:
  - `persona_id` (string, required)
  - `system_prompt` (string, required)
  - `dynamic_guidance` (list<string>, required)
  - `conversation_constraints` (list<string>, required)
  - `generated_at` (datetime, required)
- Validation rules:
  - Must include explicit instruction to reference previous agents in sequential discussion.
  - Must include instruction to ground technical claims in repository evidence.

## 4) Session

- Description: Active operator-driven discussion instance.
- Fields:
  - `session_id` (string, required, unique)
  - `workspace_id` (string, required, FK -> RepositoryWorkspace)
  - `started_at` (datetime, required)
  - `status` (enum: `initializing`, `active`, `error`, `closed`, required)
  - `operator_display_name` (string, optional)
  - `active_persona_ids` (list<string>, required, exactly 7)
  - `total_cost_usd` (decimal, required, default 0)
- Validation rules:
  - `status=active` requires seven loaded personas and ready workspace.

## 5) Message

- Description: One chat turn authored by operator or persona.
- Fields:
  - `message_id` (string, required, unique)
  - `session_id` (string, required, FK -> Session)
  - `author_type` (enum: `operator`, `persona`, `system`, required)
  - `author_id` (string, required)
  - `content` (string, required)
  - `created_at` (datetime, required)
  - `references` (list<string>, optional; message IDs or code refs)
  - `grounding_refs` (list<CodeReference>, optional)
- Validation rules:
  - Persona messages must include at least one `references` entry to prior discussion in a
    normal turn unless explicitly marked as initialization.

## 6) CodeReference

- Description: Evidence pointer used to ground technical claims.
- Fields:
  - `ref_id` (string, required, unique)
  - `path` (string, required)
  - `symbol` (string, optional)
  - `line_start` (integer, optional)
  - `line_end` (integer, optional)
  - `excerpt` (string, optional)
- Validation rules:
  - `path` must exist under `RepositoryWorkspace.root_path`.

## 7) ConsensusSnapshot

- Description: Consolidated outcome for a discussion cycle.
- Fields:
  - `snapshot_id` (string, required, unique)
  - `session_id` (string, required, FK -> Session)
  - `summary` (string, required)
  - `agreed_points` (list<string>, required)
  - `disagreements` (list<string>, required)
  - `open_questions` (list<string>, required)
  - `confidence` (enum: `low`, `medium`, `high`, required)
  - `generated_at` (datetime, required)
- Validation rules:
  - If no full agreement is reached, `disagreements` cannot be empty.

## 8) RiskItem

- Description: A surfaced risk/constraint tied to repository context.
- Fields:
  - `risk_id` (string, required, unique)
  - `session_id` (string, required, FK -> Session)
  - `title` (string, required)
  - `impact` (enum: `low`, `medium`, `high`, required)
  - `likelihood` (enum: `low`, `medium`, `high`, required)
  - `mitigation` (string, required)
  - `grounding_refs` (list<CodeReference>, optional)

## 9) CostLedgerEntry

- Description: Per-response token and dollar cost update.
- Fields:
  - `entry_id` (string, required, unique)
  - `session_id` (string, required, FK -> Session)
  - `message_id` (string, required, FK -> Message)
  - `input_tokens` (integer, required)
  - `output_tokens` (integer, required)
  - `cost_usd` (decimal, required)
  - `recorded_at` (datetime, required)

## Relationships

- `RepositoryWorkspace 1 -> many Session`
- `Session 1 -> many Message`
- `Session 1 -> many ConsensusSnapshot`
- `Session 1 -> many RiskItem`
- `Session 1 -> many CostLedgerEntry`
- `AvatarProfile 1 -> many AvatarPromptContext`
- `AvatarProfile many <-> many Session` via `active_persona_ids`

## State Transitions

## Session lifecycle

- `initializing -> active` when workspace indexing and all seven avatar profiles validate.
- `initializing -> error` when repository or persona validation fails.
- `active -> error` on unrecoverable runtime faults.
- `active -> closed` when operator ends session.

## Message pipeline lifecycle

- `queued -> generating -> persisted -> rendered`
- `generating -> failed` on provider failures after retry budget exhausted.
- `failed -> persisted` only for cleanly surfaced error/system messages.

## Persona roster rules

- System start is blocked if roster size != 7.
- System start is blocked if any required persona name is missing.
- System start is blocked on malformed persona markdown or duplicate names.
