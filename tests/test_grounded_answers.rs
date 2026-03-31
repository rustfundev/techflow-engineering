/// Integration tests: grounded technical answer flow (T017).
/// Tests the chain from persona loading → workspace scan → prompt building.
use std::io::Write;
use techflow_simulator::llm::prompts::{build_turn_prompt, PromptMode};
use techflow_simulator::persona::loader::load_personas;
use techflow_simulator::repo::scanner::scan_repository;
use tempfile::tempdir;

fn write_persona(dir: &std::path::Path, name: &str) {
    let canon = format!("{}{}", &name[..1].to_uppercase(), &name[1..]);
    let role = if ["sarah", "kai", "tom"].contains(&name) {
        "Senior Developer"
    } else if name == "nina" {
        "Junior Developer"
    } else {
        "Mid-Level Developer"
    };
    let content = format!(
        r#"# Name
{canon}

## Role
{role}

## Joined
January 2024

## Core Traits
- Reliable
- Detail-oriented

## Strengths
- Good at testing

## Weaknesses
- Over-engineers sometimes

## Communication Style
Direct

## Risk Posture
balanced

## Conflict Triggers
- Low quality

## Collaboration Bias
Quality-focused

## Behavior Rules
- Ground claims in evidence
- Reference prior agents
"#
    );
    let mut f = std::fs::File::create(dir.join(format!("{}.md", name))).unwrap();
    f.write_all(content.as_bytes()).unwrap();
}

#[test]
fn loads_seven_personas_successfully() {
    let dir = tempdir().unwrap();
    for name in ["sarah", "kai", "tom", "lara", "jonas", "andreas", "nina"] {
        write_persona(dir.path(), name);
    }
    let personas = load_personas(dir.path().to_str().unwrap()).unwrap();
    assert_eq!(personas.len(), 7);
}

#[test]
fn grounded_prompt_contains_repo_file_listing() {
    let dir = tempdir().unwrap();
    // Create a minimal repo
    std::fs::create_dir(dir.path().join("src")).unwrap();
    let mut f = std::fs::File::create(dir.path().join("src/auth.rs")).unwrap();
    writeln!(f, "pub fn verify() {{}}").unwrap();
    let mut cargo = std::fs::File::create(dir.path().join("Cargo.toml")).unwrap();
    writeln!(cargo, "[package]\nname=\"t\"\nversion=\"0.1.0\"").unwrap();

    let ws = scan_repository(dir.path().to_str().unwrap()).unwrap();

    let persona_dir = tempdir().unwrap();
    for name in ["sarah", "kai", "tom", "lara", "jonas", "andreas", "nina"] {
        write_persona(persona_dir.path(), name);
    }
    let personas = load_personas(persona_dir.path().to_str().unwrap()).unwrap();
    let sarah = personas.iter().find(|p| p.name == "Sarah").unwrap();

    let prompt = build_turn_prompt(sarah, &[], &ws, PromptMode::Discussion, None);
    assert!(
        prompt.contains("auth.rs"),
        "Prompt should list discovered files"
    );
    assert!(
        prompt.contains("ASSUMPTION"),
        "Prompt must include grounding enforcement"
    );
}
