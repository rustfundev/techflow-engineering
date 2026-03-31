#![allow(dead_code, unused_imports)]
/// Public interface for consensus.rs — established here in Phase 2.
/// Story-specific additions (US1: grounded response, US2: plan proposal,
/// US3: risk items and disagreement) MUST extend this module without
/// breaking existing public types.
///
/// Interface contract:
/// - `GroundedResponse`: assembles a persona response with evidence refs.
/// - `ConsensusSnapshot`: summarises agreed/disagreed points after discussion.
/// - `PlanProposal`: structured delivery plan with milestones and estimates.
/// - `RiskItem`: a ranked risk with impact/likelihood/mitigation.
///
/// All mutation functions take `&mut self` — no concurrent writes to this module.
use crate::chat::model::{Message, MessageId};
use crate::repo::grounding::CodeReference;
use chrono::{DateTime, Utc};
use uuid::Uuid;

// ─── US1: Grounded response assembly ────────────────────────────────────────

/// A persona response assembled with evidence references and confidence context.
#[derive(Debug, Clone)]
pub struct GroundedResponse {
    pub persona_name: String,
    pub content: String,
    pub grounding_refs: Vec<CodeReference>,
    /// IDs of prior messages this response explicitly addresses.
    pub references: Vec<MessageId>,
    /// Confidence level reported by the persona.
    pub confidence: ConfidenceLevel,
    /// Assumptions explicitly marked when evidence is missing.
    pub assumptions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfidenceLevel {
    High,
    Medium,
    Low,
    /// Persona explicitly marked this as an assumption.
    Assumption,
}

impl ConfidenceLevel {
    pub fn label(&self) -> &'static str {
        match self {
            Self::High => "High confidence",
            Self::Medium => "Moderate confidence",
            Self::Low => "Low confidence",
            Self::Assumption => "Assumption (not grounded)",
        }
    }
}

impl GroundedResponse {
    pub fn new(
        persona_name: impl Into<String>,
        content: impl Into<String>,
        grounding_refs: Vec<CodeReference>,
        references: Vec<MessageId>,
    ) -> Self {
        Self {
            persona_name: persona_name.into(),
            content: content.into(),
            grounding_refs,
            references,
            confidence: ConfidenceLevel::Medium,
            assumptions: vec![],
        }
    }

    /// Parse confidence from LLM response text heuristics.
    pub fn infer_confidence(text: &str) -> ConfidenceLevel {
        let lower = text.to_lowercase();
        if lower.contains("i assume")
            || lower.contains("assuming")
            || lower.contains("not sure")
            || lower.contains("i'm not certain")
            || lower.contains("no evidence")
        {
            ConfidenceLevel::Assumption
        } else if lower.contains("i think")
            || lower.contains("probably")
            || lower.contains("likely")
            || lower.contains("uncertain")
        {
            ConfidenceLevel::Low
        } else if lower.contains("appears to")
            || lower.contains("seems")
            || lower.contains("i believe")
        {
            ConfidenceLevel::Medium
        } else {
            ConfidenceLevel::High
        }
    }
}

// ─── US1: Consensus snapshot ─────────────────────────────────────────────────

/// Summary of agreed conclusions and open disagreements after a discussion round.
#[derive(Debug, Clone)]
pub struct ConsensusSnapshot {
    pub snapshot_id: String,
    pub session_id: String,
    pub summary: String,
    pub agreed_points: Vec<String>,
    pub disagreements: Vec<DisagreementEntry>,
    pub open_questions: Vec<String>,
    pub confidence: ConfidenceLevel,
    pub generated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct DisagreementEntry {
    pub description: String,
    /// Which personas hold conflicting positions.
    pub personas_involved: Vec<String>,
}

impl ConsensusSnapshot {
    pub fn new(session_id: &str) -> Self {
        Self {
            snapshot_id: Uuid::new_v4().to_string(),
            session_id: session_id.to_string(),
            summary: String::new(),
            agreed_points: vec![],
            disagreements: vec![],
            open_questions: vec![],
            confidence: ConfidenceLevel::Medium,
            generated_at: Utc::now(),
        }
    }

    /// Build the consensus summary prompt to send to the LLM.
    pub fn build_summary_prompt(messages: &[&Message]) -> String {
        let history: Vec<String> = messages
            .iter()
            .map(|m| {
                format!(
                    "[{}]: {}",
                    m.author_id,
                    &m.content[..m.content.len().min(300)]
                )
            })
            .collect();

        format!(
            r#"Review the discussion below and produce a structured consensus summary.

Discussion:
{}

Produce:
1. A 1–2 sentence summary of the discussion outcome.
2. Agreed points — things all or most participants converged on.
3. Unresolved disagreements — explicit conflicts with the persona names involved.
4. Open questions — things that still need investigation or decision.
5. Overall confidence level: high / medium / low.

Use concise bullet points. Do not pad."#,
            history.join("\n")
        )
    }

    pub fn has_unresolved_disagreements(&self) -> bool {
        !self.disagreements.is_empty()
    }
}

// ─── US2: Plan proposal ───────────────────────────────────────────────────────

/// A structured delivery plan with milestones, estimates, and assumptions.
#[derive(Debug, Clone)]
pub struct PlanProposal {
    pub persona_name: String,
    pub phases: Vec<PlanPhase>,
    pub estimate_range: EstimateRange,
    pub dependencies: Vec<String>,
    pub assumptions: Vec<String>,
    pub proactive_risks: Vec<String>,
    pub grounding_refs: Vec<CodeReference>,
}

#[derive(Debug, Clone)]
pub struct PlanPhase {
    pub name: String,
    pub tasks: Vec<String>,
    pub estimated_effort: String,
}

#[derive(Debug, Clone)]
pub struct EstimateRange {
    pub optimistic: String,
    pub realistic: String,
    pub pessimistic: String,
    pub uncertainty_drivers: Vec<String>,
}

// ─── US2: Proactive unknowns / risk cues ─────────────────────────────────────

/// Adds proactive risk and unknown cues to the prompt context.
pub fn proactive_risk_cues() -> &'static str {
    r#"## Proactive Analysis (do this without being asked)
Before concluding your response:
- Identify at least one constraint or risk from the codebase or requirements.
- Surface any open questions that would need to be resolved before safe delivery.
- If you see a dependency or integration concern, name it explicitly.
- Quantify uncertainty where possible (e.g., "this adds 1–2 days of risk if X is unclear")."#
}

// ─── US3: Risk items ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImpactLevel {
    Low,
    Medium,
    High,
}

impl ImpactLevel {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
        }
    }

    pub fn rank(&self) -> u8 {
        match self {
            Self::Low => 1,
            Self::Medium => 2,
            Self::High => 3,
        }
    }
}

/// A surfaced risk or constraint tied to the repository context.
#[derive(Debug, Clone)]
pub struct RiskItem {
    pub risk_id: String,
    pub session_id: String,
    pub title: String,
    pub impact: ImpactLevel,
    pub likelihood: ImpactLevel,
    pub mitigation: String,
    pub grounding_refs: Vec<CodeReference>,
    pub raised_by: String,
}

impl RiskItem {
    pub fn new(
        session_id: &str,
        title: impl Into<String>,
        impact: ImpactLevel,
        likelihood: ImpactLevel,
        mitigation: impl Into<String>,
        raised_by: impl Into<String>,
    ) -> Self {
        Self {
            risk_id: Uuid::new_v4().to_string(),
            session_id: session_id.to_string(),
            title: title.into(),
            impact,
            likelihood,
            mitigation: mitigation.into(),
            grounding_refs: vec![],
            raised_by: raised_by.into(),
        }
    }

    /// Composite priority score (higher = more urgent).
    pub fn priority_score(&self) -> u8 {
        self.impact.rank() * self.likelihood.rank()
    }
}

/// Sort a mutable slice of RiskItems by priority (highest first).
pub fn rank_risks(risks: &mut [RiskItem]) {
    risks.sort_by_key(|r| core::cmp::Reverse(r.priority_score()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confidence_inferred_correctly() {
        assert_eq!(
            GroundedResponse::infer_confidence("I assume this is correct."),
            ConfidenceLevel::Assumption
        );
        assert_eq!(
            GroundedResponse::infer_confidence("This is definitely the auth module."),
            ConfidenceLevel::High
        );
        assert_eq!(
            GroundedResponse::infer_confidence("I think this is probably fine."),
            ConfidenceLevel::Low
        );
    }

    #[test]
    fn risk_ranking_orders_correctly() {
        let mut risks = vec![
            RiskItem::new(
                "s",
                "Low risk",
                ImpactLevel::Low,
                ImpactLevel::Low,
                "m",
                "p",
            ),
            RiskItem::new(
                "s",
                "High risk",
                ImpactLevel::High,
                ImpactLevel::High,
                "m",
                "p",
            ),
            RiskItem::new(
                "s",
                "Med risk",
                ImpactLevel::Medium,
                ImpactLevel::Medium,
                "m",
                "p",
            ),
        ];
        rank_risks(&mut risks);
        assert_eq!(risks[0].title, "High risk");
        assert_eq!(risks[2].title, "Low risk");
    }
}
