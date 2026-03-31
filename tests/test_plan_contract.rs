#![allow(unused_imports, unused_variables)]
/// Contract tests: plan output structure (T026, US2).
use techflow_simulator::chat::consensus::{
    proactive_risk_cues, EstimateRange, ImpactLevel, PlanPhase, PlanProposal,
};

#[test]
fn plan_proposal_can_be_constructed() {
    let plan = PlanProposal {
        persona_name: "Jonas".into(),
        phases: vec![PlanPhase {
            name: "Phase 1: Auth refactor".into(),
            tasks: vec!["Update auth middleware".into()],
            estimated_effort: "3–5 days".into(),
        }],
        estimate_range: EstimateRange {
            optimistic: "1 week".into(),
            realistic: "2 weeks".into(),
            pessimistic: "3 weeks".into(),
            uncertainty_drivers: vec!["Missing test coverage".into()],
        },
        dependencies: vec!["Database migration must complete first".into()],
        assumptions: vec!["Team velocity stays stable".into()],
        proactive_risks: vec!["Rate limiting on external API".into()],
        grounding_refs: vec![],
    };

    assert_eq!(plan.phases.len(), 1);
    assert!(!plan.estimate_range.uncertainty_drivers.is_empty());
    assert!(!plan.assumptions.is_empty());
    assert!(!plan.proactive_risks.is_empty());
}

#[test]
fn proactive_risk_cues_are_non_empty() {
    let cues = proactive_risk_cues();
    assert!(!cues.is_empty());
    assert!(cues.contains("constraint") || cues.contains("risk"));
}
