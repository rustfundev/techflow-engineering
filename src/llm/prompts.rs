#![allow(dead_code, unused_imports)]
use crate::chat::consensus::proactive_risk_cues;
use crate::chat::model::Message;
use crate::persona::dynamics::dynamic_guidance;
use crate::persona::schema::AvatarProfile;
use crate::repo::grounding::build_grounding_context;
use crate::repo::scanner::RepositoryWorkspace;

/// Maximum number of recent messages to include in context (sliding window).
const CONTEXT_WINDOW: usize = 20;
/// Maximum characters per message excerpt in context.
const MAX_MSG_CHARS: usize = 800;

/// Prompt request type — controls which prompt template is used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptMode {
    /// Standard grounded technical discussion.
    Discussion,
    /// Delivery plan and estimate generation.
    Planning,
    /// Risk and constraint analysis.
    RiskAnalysis,
    /// Consensus summary (triggered by operator).
    ConsensusSummary,
}

/// Build a user-turn prompt for a persona given conversation history.
///
/// # Enforcement: claim-without-evidence
/// The prompt explicitly requires every factual/technical claim to be either:
/// (a) grounded with a repository reference (file or symbol name), OR
/// (b) explicitly labelled as ASSUMPTION in the response.
/// This enforces FR-010.
pub fn build_turn_prompt(
    persona: &AvatarProfile,
    conversation: &[&Message],
    workspace: &RepositoryWorkspace,
    mode: PromptMode,
    operator_input: Option<&str>,
) -> String {
    let grounding_ctx = build_grounding_context(workspace, 50);
    let dynamics = dynamic_guidance(&persona.name, conversation);
    let dynamics_section = if dynamics.is_empty() {
        String::new()
    } else {
        format!(
            "\n\n## Dynamic Context\n{}",
            dynamics
                .iter()
                .map(|d| format!("- {}", d))
                .collect::<Vec<_>>()
                .join("\n")
        )
    };

    let history_section = build_history_section(conversation);

    let operator_section = operator_input
        .map(|o| {
            format!(
                "\n\n## Operator Instruction\nThe human operator has just said:\n> {}\nIncorporate this direction into your response.",
                o
            )
        })
        .unwrap_or_default();

    let mode_instructions = match mode {
        PromptMode::Discussion => {
            r#"Provide your technical assessment of the question above.
- Reference what previous agents said — agree, challenge, or build on their points.
- Cite specific repository files/functions for every technical claim.
- If you cannot ground a claim, label it explicitly as: ASSUMPTION: <your assumption>
- Surface constraints, risks, or open questions you notice."#
        }
        PromptMode::Planning => {
            r#"Produce a structured delivery plan for the request above.
Include:
1. Phases with task breakdowns
2. Sequencing and dependencies (reference actual codebase components)
3. Effort/timeline estimate range (optimistic / realistic / pessimistic)
4. Explicit assumptions and unknowns that affect the estimate
5. Proactive risks tied to what you see in the repository

Ground all estimates and tasks in the actual codebase complexity.
Do not produce generic advice that could apply to any project."#
        }
        PromptMode::RiskAnalysis => {
            r#"Identify and rank the key risks and constraints for the request above.
For each risk provide:
- Title
- Impact: high / medium / low
- Likelihood: high / medium / low
- Mitigation recommendation
- Supporting repository reference (file or component)

If you and a previous agent disagree on a risk assessment, explicitly state the disagreement.
Do not omit risks because they are uncomfortable. Surface unknowns as risks."#
        }
        PromptMode::ConsensusSummary => {
            r#"Summarise the discussion so far.
Produce:
1. A 1–2 sentence summary of the overall outcome.
2. Points of agreement.
3. Unresolved disagreements — name the personas involved.
4. Open questions still requiring investigation.
5. Confidence: high / medium / low.

Be concise. Do not repeat the full discussion back."#
        }
    };

    format!(
        r#"{grounding_ctx}{dynamics}{operator}

{history}

## Your Turn
{instructions}

## Grounding Enforcement (mandatory)
Every factual or technical claim you make MUST either:
(a) Reference a specific file, function, or code section from the repository listed above, OR
(b) Be explicitly labelled as: ASSUMPTION: <your claim>

Do not make grounded-sounding statements without evidence. This rule is non-negotiable.

{proactive}"#,
        grounding_ctx = grounding_ctx,
        dynamics = dynamics_section,
        operator = operator_section,
        history = history_section,
        instructions = mode_instructions,
        proactive = proactive_risk_cues(),
    )
}

fn build_history_section(conversation: &[&Message]) -> String {
    let window: Vec<&&Message> = conversation
        .iter()
        .rev()
        .take(CONTEXT_WINDOW)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    if window.is_empty() {
        return "## Discussion (empty — you are first to respond)".to_string();
    }

    let lines: Vec<String> = window
        .iter()
        .map(|m| {
            let preview: &str = if m.content.len() > MAX_MSG_CHARS {
                &m.content[..MAX_MSG_CHARS]
            } else {
                &m.content
            };
            format!("[{}]: {}", m.author_id, preview)
        })
        .collect();

    format!("## Discussion so far\n{}", lines.join("\n\n"))
}

/// Build a planning-mode prompt including manifest content for deeper analysis.
pub fn build_planning_prompt(
    persona: &AvatarProfile,
    conversation: &[&Message],
    workspace: &RepositoryWorkspace,
    operator_input: Option<&str>,
) -> String {
    let mut base = build_turn_prompt(
        persona,
        conversation,
        workspace,
        PromptMode::Planning,
        operator_input,
    );

    // Append manifest content for richer planning context
    let manifests = gather_manifest_content(workspace);
    if !manifests.is_empty() {
        base.push_str("\n\n## Dependency Manifests\n");
        base.push_str(&manifests);
    }
    base
}

fn gather_manifest_content(workspace: &RepositoryWorkspace) -> String {
    let important = [
        "Cargo.toml",
        "package.json",
        "go.mod",
        "requirements.txt",
        "mix.exs",
        "Gemfile",
    ];
    let mut out = String::new();
    for name in important {
        if let Some(content) = workspace.manifest_content(name) {
            let preview = if content.len() > 2000 {
                &content[..2000]
            } else {
                &content
            };
            out.push_str(&format!("### {}\n```\n{}\n```\n\n", name, preview));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::scanner::scan_repository;
    use std::io::Write;
    use tempfile::tempdir;

    fn minimal_persona() -> AvatarProfile {
        AvatarProfile {
            name: "TestDev".into(),
            role_level: crate::persona::schema::RoleLevel::Senior,
            join_date: "Jan 2024".into(),
            core_traits: vec!["Reliable".into(), "Direct".into()],
            strengths: vec!["Testing".into()],
            weaknesses: vec!["Perfectionism".into()],
            communication_style: "Direct".into(),
            risk_posture: crate::persona::schema::RiskPosture::Balanced,
            conflict_triggers: vec![],
            collaboration_bias: "Quality-focused".into(),
            behavior_rules: vec!["Ground claims in evidence".into()],
            source_file: "test.md".into(),
        }
    }

    #[test]
    fn build_turn_prompt_contains_grounding_enforcement() {
        let dir = tempdir().unwrap();
        std::fs::create_dir(dir.path().join("src")).unwrap();
        let mut f = std::fs::File::create(dir.path().join("src/main.rs")).unwrap();
        writeln!(f, "fn main() {{}}").unwrap();
        let mut cargo = std::fs::File::create(dir.path().join("Cargo.toml")).unwrap();
        writeln!(cargo, "[package]\nname=\"t\"\nversion=\"0.1.0\"").unwrap();

        let ws = scan_repository(dir.path().to_str().unwrap()).unwrap();
        let persona = minimal_persona();
        let prompt = build_turn_prompt(&persona, &[], &ws, PromptMode::Discussion, None);
        assert!(prompt.contains("ASSUMPTION"));
        assert!(prompt.contains("non-negotiable"));
    }

    #[test]
    fn planning_prompt_contains_manifest_section_when_cargo_present() {
        let dir = tempdir().unwrap();
        std::fs::create_dir(dir.path().join("src")).unwrap();
        let mut f = std::fs::File::create(dir.path().join("src/main.rs")).unwrap();
        writeln!(f, "fn main() {{}}").unwrap();
        let mut cargo = std::fs::File::create(dir.path().join("Cargo.toml")).unwrap();
        writeln!(cargo, "[package]\nname=\"test\"\nversion=\"0.1.0\"").unwrap();

        let ws = scan_repository(dir.path().to_str().unwrap()).unwrap();
        let persona = minimal_persona();
        let prompt = build_planning_prompt(&persona, &[], &ws, None);
        assert!(prompt.contains("Dependency Manifests"));
    }
}
