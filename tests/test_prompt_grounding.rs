/// Unit tests: claim-without-evidence grounding enforcement (T066, FR-010).
/// Verifies that prompts always include the mandatory grounding enforcement block.
use std::io::Write;
use techflow_simulator::llm::prompts::{build_turn_prompt, PromptMode};
use techflow_simulator::persona::schema::{AvatarProfile, RiskPosture, RoleLevel};
use techflow_simulator::repo::scanner::scan_repository;
use tempfile::tempdir;

fn minimal_persona(name: &str) -> AvatarProfile {
    AvatarProfile {
        name: name.into(),
        role_level: RoleLevel::Senior,
        join_date: "Jan 2024".into(),
        core_traits: vec!["Reliable".into(), "Direct".into()],
        strengths: vec!["Testing".into()],
        weaknesses: vec!["Perfectionism".into()],
        communication_style: "Direct".into(),
        risk_posture: RiskPosture::Balanced,
        conflict_triggers: vec![],
        collaboration_bias: "Quality-focused".into(),
        behavior_rules: vec!["Ground claims".into()],
        source_file: "test.md".into(),
    }
}

fn setup_ws() -> (
    tempfile::TempDir,
    techflow_simulator::repo::scanner::RepositoryWorkspace,
) {
    let dir = tempdir().unwrap();
    std::fs::create_dir(dir.path().join("src")).unwrap();
    let mut f = std::fs::File::create(dir.path().join("src/main.rs")).unwrap();
    writeln!(f, "fn main() {{}}").unwrap();
    let mut cargo = std::fs::File::create(dir.path().join("Cargo.toml")).unwrap();
    writeln!(cargo, "[package]\nname=\"t\"\nversion=\"0.1.0\"").unwrap();
    let ws = scan_repository(dir.path().to_str().unwrap()).unwrap();
    (dir, ws)
}

#[test]
fn every_discussion_prompt_contains_grounding_enforcement() {
    let (_dir, ws) = setup_ws();
    let persona = minimal_persona("Sarah");
    let prompt = build_turn_prompt(&persona, &[], &ws, PromptMode::Discussion, None);
    assert!(
        prompt.contains("ASSUMPTION"),
        "Prompt must contain ASSUMPTION label enforcement"
    );
    assert!(
        prompt.contains("non-negotiable"),
        "Grounding rule must be non-negotiable"
    );
}

#[test]
fn planning_prompt_also_contains_grounding_enforcement() {
    let (_dir, ws) = setup_ws();
    let persona = minimal_persona("Jonas");
    let prompt = build_turn_prompt(&persona, &[], &ws, PromptMode::Planning, None);
    assert!(prompt.contains("ASSUMPTION"));
}

#[test]
fn risk_analysis_prompt_contains_grounding_enforcement() {
    let (_dir, ws) = setup_ws();
    let persona = minimal_persona("Sarah");
    let prompt = build_turn_prompt(&persona, &[], &ws, PromptMode::RiskAnalysis, None);
    assert!(prompt.contains("ASSUMPTION"));
}
