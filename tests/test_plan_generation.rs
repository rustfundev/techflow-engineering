#![allow(unused_imports, unused_variables)]
/// Integration tests: planning prompt end-to-end (T027, US2).
use std::io::Write;
use techflow_simulator::llm::prompts::{build_planning_prompt, PromptMode};
use techflow_simulator::persona::schema::{AvatarProfile, RiskPosture, RoleLevel};
use techflow_simulator::repo::scanner::scan_repository;
use tempfile::tempdir;

fn minimal_persona(name: &str) -> AvatarProfile {
    AvatarProfile {
        name: name.into(),
        role_level: RoleLevel::Mid,
        join_date: "Feb 2023".into(),
        core_traits: vec!["Risk-averse".into(), "Methodical".into()],
        strengths: vec!["Thorough".into()],
        weaknesses: vec!["Slow under pressure".into()],
        communication_style: "Cautious".into(),
        risk_posture: RiskPosture::HighCaution,
        conflict_triggers: vec!["Rushed timelines".into()],
        collaboration_bias: "Conservative".into(),
        behavior_rules: vec!["Flag risks proactively".into()],
        source_file: "jonas.md".into(),
    }
}

#[test]
fn planning_prompt_includes_proactive_risk_section() {
    let dir = tempdir().unwrap();
    std::fs::create_dir(dir.path().join("src")).unwrap();
    let mut f = std::fs::File::create(dir.path().join("src/main.rs")).unwrap();
    writeln!(f, "fn main() {{}}").unwrap();
    let mut cargo = std::fs::File::create(dir.path().join("Cargo.toml")).unwrap();
    writeln!(cargo, "[package]\nname=\"t\"\nversion=\"0.1.0\"").unwrap();

    let ws = scan_repository(dir.path().to_str().unwrap()).unwrap();
    let persona = minimal_persona("Jonas");

    let prompt = build_planning_prompt(&persona, &[], &ws, None);
    assert!(prompt.contains("Proactive Analysis") || prompt.contains("constraint"));
    assert!(prompt.contains("estimate") || prompt.contains("Estimate"));
}

#[test]
fn planning_prompt_includes_dependency_manifest_when_cargo_present() {
    let dir = tempdir().unwrap();
    std::fs::create_dir(dir.path().join("src")).unwrap();
    let mut f = std::fs::File::create(dir.path().join("src/main.rs")).unwrap();
    writeln!(f, "fn main() {{}}").unwrap();
    let mut cargo = std::fs::File::create(dir.path().join("Cargo.toml")).unwrap();
    writeln!(cargo, "[package]\nname=\"myapp\"\nversion=\"1.0.0\"").unwrap();

    let ws = scan_repository(dir.path().to_str().unwrap()).unwrap();
    let persona = minimal_persona("Jonas");

    let prompt = build_planning_prompt(&persona, &[], &ws, Some("Plan the refactor"));
    assert!(prompt.contains("Dependency Manifests"));
    assert!(prompt.contains("Cargo.toml"));
}
