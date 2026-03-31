#![allow(dead_code, unused_imports)]
use crate::app::AppError;
use crate::persona::schema::{AvatarProfile, RiskPosture, RoleLevel};
use std::collections::HashMap;
use std::path::Path;

const REQUIRED_NAMES: [&str; 7] = ["sarah", "kai", "tom", "lara", "jonas", "andreas", "nina"];

/// Parse a bullet list section from a markdown section body.
/// Lines starting with `- ` are returned as items.
fn parse_bullets(body: &str) -> Vec<String> {
    body.lines()
        .filter_map(|l| {
            let l = l.trim();
            if l.starts_with("- ") {
                Some(l.strip_prefix("- ").unwrap_or(l).trim().to_string())
            } else if !l.is_empty() && !l.starts_with('#') {
                Some(l.to_string())
            } else {
                None
            }
        })
        .filter(|s| !s.is_empty())
        .collect()
}

/// Parse a plain text section body (first non-empty, non-heading line).
fn parse_text(body: &str) -> String {
    body.lines()
        .map(|l| l.trim())
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .unwrap_or("")
        .to_string()
}

/// Split a markdown document into (heading_text, body_text) sections.
fn parse_sections(content: &str) -> HashMap<String, String> {
    let mut sections: HashMap<String, String> = HashMap::new();
    let mut current_heading = String::new();
    let mut current_body = String::new();

    for line in content.lines() {
        let stripped = line.trim();
        if stripped.starts_with('#') {
            // Save previous section
            if !current_heading.is_empty() {
                sections.insert(
                    current_heading.trim().to_lowercase(),
                    current_body.trim().to_string(),
                );
            }
            current_heading = stripped.trim_start_matches('#').trim().to_string();
            current_body = String::new();
        } else {
            current_body.push_str(line);
            current_body.push('\n');
        }
    }
    // Last section
    if !current_heading.is_empty() {
        sections.insert(
            current_heading.trim().to_lowercase(),
            current_body.trim().to_string(),
        );
    }
    sections
}

/// Load and validate all persona markdown files from `personas_dir`.
/// Returns exactly 7 profiles or an error with the first validation failure.
pub fn load_personas(personas_dir: &str) -> Result<Vec<AvatarProfile>, AppError> {
    let dir = Path::new(personas_dir);
    if !dir.exists() {
        return Err(AppError::PersonaLoad(format!(
            "Personas directory '{}' does not exist",
            personas_dir
        )));
    }

    let mut profiles: Vec<AvatarProfile> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    for name in REQUIRED_NAMES {
        let file_path = dir.join(format!("{}.md", name));
        if !file_path.exists() {
            errors.push(format!("Required persona file missing: {}.md", name));
            continue;
        }
        match load_single_persona(&file_path) {
            Ok(profile) => profiles.push(profile),
            Err(e) => errors.push(e),
        }
    }

    if !errors.is_empty() {
        return Err(AppError::PersonaLoad(errors.join("\n")));
    }

    // Check for duplicate names
    let mut seen = std::collections::HashSet::new();
    for p in &profiles {
        let key = p.name.to_lowercase();
        if !seen.insert(key.clone()) {
            return Err(AppError::PersonaLoad(format!(
                "Duplicate persona name detected: '{}'",
                p.name
            )));
        }
    }

    if profiles.len() != 7 {
        return Err(AppError::PersonaLoad(format!(
            "Expected 7 personas, loaded {}",
            profiles.len()
        )));
    }

    Ok(profiles)
}

fn load_single_persona(path: &Path) -> Result<AvatarProfile, String> {
    let source_file = path.to_string_lossy().to_string();
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("[{}] read error: {}", source_file, e))?;

    let sections = parse_sections(&content);

    let name = sections
        .get("name")
        .map(|s| parse_text(s))
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("[{}] '# Name' section missing or empty", source_file))?;

    let role_str = sections
        .get("role")
        .map(|s| parse_text(s))
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("[{}] '## Role' section missing or empty", source_file))?;

    let role_level = RoleLevel::parse(&role_str)
        .ok_or_else(|| format!("[{}] unrecognised role value: '{}'", source_file, role_str))?;

    let join_date = sections
        .get("joined")
        .map(|s| parse_text(s))
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("[{}] '## Joined' section missing or empty", source_file))?;

    let core_traits = sections
        .get("core traits")
        .map(|s| parse_bullets(s))
        .unwrap_or_default();

    let strengths = sections
        .get("strengths")
        .map(|s| parse_bullets(s))
        .unwrap_or_default();

    let weaknesses = sections
        .get("weaknesses")
        .map(|s| parse_bullets(s))
        .unwrap_or_default();

    let communication_style = sections
        .get("communication style")
        .map(|s| parse_text(s))
        .unwrap_or_default();

    let risk_posture_str = sections
        .get("risk posture")
        .map(|s| parse_text(s))
        .unwrap_or_default();

    let risk_posture = RiskPosture::parse(&risk_posture_str).unwrap_or(RiskPosture::Balanced);

    let conflict_triggers = sections
        .get("conflict triggers")
        .map(|s| parse_bullets(s))
        .unwrap_or_default();

    let collaboration_bias = sections
        .get("collaboration bias")
        .map(|s| parse_text(s))
        .unwrap_or_default();

    let behavior_rules = sections
        .get("behavior rules")
        .map(|s| parse_bullets(s))
        .unwrap_or_default();

    let profile = AvatarProfile {
        name,
        role_level,
        join_date,
        core_traits,
        strengths,
        weaknesses,
        communication_style,
        risk_posture,
        conflict_triggers,
        collaboration_bias,
        behavior_rules,
        source_file,
    };

    profile.validate()?;
    Ok(profile)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;

    fn write_persona_file(dir: &Path, name: &str, content: &str) {
        let mut f =
            std::fs::File::create(dir.join(format!("{}.md", name))).expect("create persona file");
        f.write_all(content.as_bytes()).expect("write persona");
    }

    fn minimal_persona(name: &str) -> String {
        format!(
            r#"# Name
{name}

## Role
Senior Developer

## Joined
January 2024

## Core Traits
- Reliable
- Detail-oriented

## Strengths
- Good at testing

## Weaknesses
- Over-engineers

## Communication Style
Direct

## Risk Posture
balanced

## Conflict Triggers
- Low quality

## Collaboration Bias
Pushes quality

## Behavior Rules
- Ground claims in evidence
- Reference prior agents
"#
        )
    }

    #[test]
    fn loads_seven_valid_personas() {
        let dir = tempdir().unwrap();
        for name in ["sarah", "kai", "tom", "lara", "jonas", "andreas", "nina"] {
            let canon = format!("{}{}", &name[..1].to_uppercase(), &name[1..]);
            write_persona_file(dir.path(), name, &minimal_persona(&canon));
        }
        let result = load_personas(dir.path().to_str().unwrap());
        assert!(result.is_ok(), "Expected Ok, got: {:?}", result.err());
        assert_eq!(result.unwrap().len(), 7);
    }

    #[test]
    fn fails_when_persona_missing() {
        let dir = tempdir().unwrap();
        // Only write 6
        for name in ["sarah", "kai", "tom", "lara", "jonas", "andreas"] {
            write_persona_file(dir.path(), name, &minimal_persona(name));
        }
        let result = load_personas(dir.path().to_str().unwrap());
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("nina"), "Error should name missing file");
    }

    #[test]
    fn fails_on_missing_strengths() {
        let dir = tempdir().unwrap();
        let bad = r#"# Name
Sarah

## Role
Senior Developer

## Joined
March 2024

## Core Traits
- Trait A
- Trait B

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
"#;
        write_persona_file(dir.path(), "sarah", bad);
        for name in ["kai", "tom", "lara", "jonas", "andreas", "nina"] {
            write_persona_file(dir.path(), name, &minimal_persona(name));
        }
        let result = load_personas(dir.path().to_str().unwrap());
        assert!(result.is_err());
    }
}
