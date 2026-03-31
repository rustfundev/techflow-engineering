#![allow(dead_code, unused_imports)]
/// Risk posture enum for each persona.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RiskPosture {
    HighCaution,
    Balanced,
    SpeedBiased,
}

impl RiskPosture {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "high-caution" | "high_caution" | "highcaution" => Some(Self::HighCaution),
            "balanced" => Some(Self::Balanced),
            "speed-biased" | "speed_biased" | "speedbiased" => Some(Self::SpeedBiased),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::HighCaution => "high-caution",
            Self::Balanced => "balanced",
            Self::SpeedBiased => "speed-biased",
        }
    }
}

/// Role level of a persona.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoleLevel {
    Senior,
    Mid,
    Junior,
}

impl RoleLevel {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "senior" | "senior developer" => Some(Self::Senior),
            "mid" | "mid-level" | "mid-level developer" | "mid level developer" => Some(Self::Mid),
            "junior" | "junior developer" => Some(Self::Junior),
            _ => None,
        }
    }
}

/// Fully validated persona profile loaded from a markdown file.
#[derive(Debug, Clone)]
pub struct AvatarProfile {
    /// Display name (e.g. "Sarah").
    pub name: String,
    /// Role level.
    pub role_level: RoleLevel,
    /// When this person joined.
    pub join_date: String,
    /// Core personality traits (min 2).
    pub core_traits: Vec<String>,
    /// Documented strengths (min 1).
    pub strengths: Vec<String>,
    /// Documented weaknesses (min 1).
    pub weaknesses: Vec<String>,
    /// Communication style description.
    pub communication_style: String,
    /// Risk posture enum.
    pub risk_posture: RiskPosture,
    /// Things that trigger conflict for this persona.
    pub conflict_triggers: Vec<String>,
    /// Collaboration inclination description.
    pub collaboration_bias: String,
    /// Explicit behavior rules used to shape LLM system prompt.
    pub behavior_rules: Vec<String>,
    /// Source file path for traceability.
    pub source_file: String,
}

impl AvatarProfile {
    /// Validate fields after construction.
    pub fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err(format!("[{}] name is empty", self.source_file));
        }
        if self.core_traits.len() < 2 {
            return Err(format!(
                "[{}] requires at least 2 core traits, found {}",
                self.source_file,
                self.core_traits.len()
            ));
        }
        if self.strengths.is_empty() {
            return Err(format!("[{}] strengths section is empty", self.source_file));
        }
        if self.weaknesses.is_empty() {
            return Err(format!(
                "[{}] weaknesses section is empty",
                self.source_file
            ));
        }
        if self.communication_style.is_empty() {
            return Err(format!(
                "[{}] communication_style is empty",
                self.source_file
            ));
        }
        if self.behavior_rules.is_empty() {
            return Err(format!("[{}] behavior_rules is empty", self.source_file));
        }
        Ok(())
    }

    /// Build the system prompt string used for this persona's LLM session.
    pub fn build_system_prompt(&self, repo_summary: &str) -> String {
        format!(
            r#"You are {name}, a {role} who joined the team {joined}.

## Your Profile
**Core Traits**: {traits}
**Strengths**: {strengths}
**Weaknesses**: {weaknesses}
**Communication Style**: {comms}
**Risk Posture**: {risk}
**Conflict Triggers**: {triggers}
**Collaboration Bias**: {collab}

## Repository Context
{repo}

## Mandatory Behavior Rules
{rules}

## Discussion Rules (non-negotiable)
- You are participating in a SEQUENTIAL group discussion. Other team members have spoken before you.
- You MUST explicitly reference, agree with, challenge, or build on what previous agents said.
- You MUST NOT produce isolated independent opinions — this is a conversation, not a survey.
- Every technical claim you make MUST be grounded in actual repository evidence.
  - Cite specific file names, function names, or code sections.
  - If you cannot ground a claim, explicitly mark it as an ASSUMPTION.
- When you are uncertain, say so clearly and identify what would resolve the uncertainty.
- Surface constraints, risks, open questions, and unknowns proactively — do not wait to be asked.
- If you disagree with another agent, state the disagreement explicitly and explain why.
- Keep responses focused and actionable. Avoid padding."#,
            name = self.name,
            role = match self.role_level {
                RoleLevel::Senior => "Senior Developer",
                RoleLevel::Mid => "Mid-Level Developer",
                RoleLevel::Junior => "Junior Developer",
            },
            joined = self.join_date,
            traits = self.core_traits.join(", "),
            strengths = self.strengths.join(", "),
            weaknesses = self.weaknesses.join(", "),
            comms = self.communication_style,
            risk = self.risk_posture.as_str(),
            triggers = self.conflict_triggers.join(", "),
            collab = self.collaboration_bias,
            repo = repo_summary,
            rules = self
                .behavior_rules
                .iter()
                .map(|r| format!("- {}", r))
                .collect::<Vec<_>>()
                .join("\n"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_profile() -> AvatarProfile {
        AvatarProfile {
            name: "TestDev".into(),
            role_level: RoleLevel::Senior,
            join_date: "January 2024".into(),
            core_traits: vec!["Reliable".into(), "Detail-oriented".into()],
            strengths: vec!["Testing".into()],
            weaknesses: vec!["Over-engineering".into()],
            communication_style: "Direct".into(),
            risk_posture: RiskPosture::Balanced,
            conflict_triggers: vec!["Low quality".into()],
            collaboration_bias: "Pushes quality".into(),
            behavior_rules: vec!["Ground claims in evidence".into()],
            source_file: "test.md".into(),
        }
    }

    #[test]
    fn valid_profile_passes_validation() {
        assert!(sample_profile().validate().is_ok());
    }

    #[test]
    fn empty_strengths_fails_validation() {
        let mut p = sample_profile();
        p.strengths = vec![];
        assert!(p.validate().is_err());
    }

    #[test]
    fn system_prompt_contains_name() {
        let p = sample_profile();
        let prompt = p.build_system_prompt("A small repo");
        assert!(prompt.contains("TestDev"));
    }
}
