/// Regression tests: startup persona validation failures (T053).
use std::io::Write;
use techflow_simulator::persona::loader::load_personas;
use tempfile::tempdir;

fn write_persona(dir: &std::path::Path, name: &str, content: &str) {
    let mut f = std::fs::File::create(dir.join(format!("{}.md", name))).unwrap();
    f.write_all(content.as_bytes()).unwrap();
}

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
- Reference prior agents
"#
    )
}

#[test]
fn regression_missing_weaknesses_blocks_startup() {
    let dir = tempdir().unwrap();
    // Write a persona missing Weaknesses
    write_persona(
        dir.path(),
        "sarah",
        &format!(
            r#"# Name
Sarah

## Role
Senior Developer

## Joined
March 2024

## Core Traits
- Strong
- Perfectionist

## Strengths
- Deep code quality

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
        ),
    );
    for name in ["kai", "tom", "lara", "jonas", "andreas", "nina"] {
        let canon = format!("{}{}", &name[..1].to_uppercase(), &name[1..]);
        let role = if ["kai", "tom"].contains(&name) {
            "Senior Developer"
        } else if name == "nina" {
            "Junior Developer"
        } else {
            "Mid-Level Developer"
        };
        write_persona(dir.path(), name, &valid_persona(&canon, role));
    }
    let result = load_personas(dir.path().to_str().unwrap());
    assert!(result.is_err(), "Missing Weaknesses must block startup");
    let err = result.unwrap_err().to_string();
    assert!(
        err.to_lowercase().contains("weaknesses") || err.to_lowercase().contains("sarah"),
        "Error must identify the offending file/section"
    );
}

#[test]
fn regression_missing_file_reports_filename() {
    let dir = tempdir().unwrap();
    // Only write 6 personas
    for name in ["sarah", "kai", "tom", "lara", "jonas", "andreas"] {
        let canon = format!("{}{}", &name[..1].to_uppercase(), &name[1..]);
        let role = if ["sarah", "kai", "tom"].contains(&name) {
            "Senior Developer"
        } else {
            "Mid-Level Developer"
        };
        write_persona(dir.path(), name, &valid_persona(&canon, role));
    }
    let result = load_personas(dir.path().to_str().unwrap());
    assert!(result.is_err());
    let err = result.unwrap_err().to_string();
    assert!(
        err.contains("nina"),
        "Error must mention the missing persona by name"
    );
}

#[test]
fn regression_all_seven_valid_succeeds() {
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
        write_persona(dir.path(), name, &valid_persona(&canon, role));
    }
    let result = load_personas(dir.path().to_str().unwrap());
    assert!(
        result.is_ok(),
        "All seven valid personas must succeed: {:?}",
        result.err()
    );
    assert_eq!(result.unwrap().len(), 7);
}
