/// Unit tests: risk ranking and disagreement surfacing (T037, US3).
use techflow_simulator::chat::consensus::{
    rank_risks, ConsensusSnapshot, DisagreementEntry, ImpactLevel, RiskItem,
};

#[test]
fn risks_sorted_descending_by_priority() {
    let mut risks = vec![
        RiskItem::new("s", "A", ImpactLevel::Low, ImpactLevel::Low, "m", "p"),
        RiskItem::new("s", "B", ImpactLevel::High, ImpactLevel::High, "m", "p"),
        RiskItem::new("s", "C", ImpactLevel::Medium, ImpactLevel::High, "m", "p"),
    ];
    rank_risks(&mut risks);
    assert_eq!(risks[0].title, "B"); // High×High = 9
    assert_eq!(risks[1].title, "C"); // Med×High = 6
    assert_eq!(risks[2].title, "A"); // Low×Low = 1
}

#[test]
fn consensus_snapshot_surfaces_disagreements() {
    let mut snapshot = ConsensusSnapshot::new("session-test");
    snapshot.disagreements.push(DisagreementEntry {
        description: "Sarah wants full tests, Jonas says not enough time".into(),
        personas_involved: vec!["Sarah".into(), "Jonas".into()],
    });
    assert!(snapshot.has_unresolved_disagreements());
    assert_eq!(snapshot.disagreements[0].personas_involved.len(), 2);
}

#[test]
fn consensus_snapshot_without_disagreements_is_clean() {
    let mut snapshot = ConsensusSnapshot::new("s");
    snapshot.agreed_points.push("Auth module is clear".into());
    assert!(!snapshot.has_unresolved_disagreements());
}
