/// Performance budget checks (T054).
/// Verifies that persona loading and repository scanning meet their p95 budgets.
use std::io::Write;
use std::time::{Duration, Instant};
use techflow_simulator::persona::loader::load_personas;
use techflow_simulator::repo::scanner::scan_repository;
use tempfile::tempdir;

fn valid_persona(canon_name: &str, role: &str) -> String {
    format!(
        r#"# Name
{canon_name}

## Role
{role}

## Joined
January 2024

## Core Traits
- Reliable
- Direct

## Strengths
- Testing

## Weaknesses
- Over-engineers

## Communication Style
Direct

## Risk Posture
balanced

## Conflict Triggers
- Low quality

## Collaboration Bias
Quality

## Behavior Rules
- Ground claims
"#
    )
}

#[test]
fn persona_loading_completes_within_10_seconds() {
    let dir = tempdir().unwrap();
    let entries = [
        ("sarah", "Senior Developer"),
        ("kai", "Senior Developer"),
        ("tom", "Senior Developer"),
        ("lara", "Mid-Level Developer"),
        ("jonas", "Mid-Level Developer"),
        ("andreas", "Mid-Level Developer"),
        ("nina", "Junior Developer"),
    ];
    for (name, role) in entries {
        let canon = format!("{}{}", &name[..1].to_uppercase(), &name[1..]);
        let content = valid_persona(&canon, role);
        let mut f = std::fs::File::create(dir.path().join(format!("{}.md", name))).unwrap();
        f.write_all(content.as_bytes()).unwrap();
    }

    let start = Instant::now();
    let result = load_personas(dir.path().to_str().unwrap());
    let elapsed = start.elapsed();

    assert!(result.is_ok(), "Persona loading must succeed");
    assert!(
        elapsed < Duration::from_secs(10),
        "Persona loading took {:?}, must complete within 10s",
        elapsed
    );
}

#[test]
fn repository_scan_completes_within_2_minutes() {
    let dir = tempdir().unwrap();
    std::fs::create_dir(dir.path().join("src")).unwrap();
    let mut cargo = std::fs::File::create(dir.path().join("Cargo.toml")).unwrap();
    writeln!(cargo, "[package]\nname=\"t\"\nversion=\"0.1.0\"").unwrap();
    // Create a handful of source files
    for i in 0..10 {
        let mut f = std::fs::File::create(dir.path().join(format!("src/module_{}.rs", i))).unwrap();
        writeln!(f, "pub fn func_{}() {{}}", i).unwrap();
    }

    let start = Instant::now();
    let result = scan_repository(dir.path().to_str().unwrap());
    let elapsed = start.elapsed();

    assert!(result.is_ok());
    assert!(
        elapsed < Duration::from_secs(120),
        "Repository scan took {:?}, must complete within 2 minutes",
        elapsed
    );
}
