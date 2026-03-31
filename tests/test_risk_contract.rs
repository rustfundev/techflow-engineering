/// Contract tests: risk output contract (T035, US3).
use techflow_simulator::chat::consensus::{rank_risks, ImpactLevel, RiskItem};

#[test]
fn risk_item_has_all_required_fields() {
    let risk = RiskItem::new(
        "session-1",
        "Missing integration tests",
        ImpactLevel::High,
        ImpactLevel::Medium,
        "Add integration test suite before release",
        "Sarah",
    );

    assert!(!risk.risk_id.is_empty());
    assert!(!risk.title.is_empty());
    assert!(!risk.mitigation.is_empty());
    assert_eq!(risk.raised_by, "Sarah");
}

#[test]
fn rank_risks_orders_by_priority() {
    let mut risks = vec![
        RiskItem::new("s", "Low", ImpactLevel::Low, ImpactLevel::Low, "m", "p"),
        RiskItem::new("s", "High", ImpactLevel::High, ImpactLevel::High, "m", "p"),
        RiskItem::new(
            "s",
            "Med",
            ImpactLevel::Medium,
            ImpactLevel::Medium,
            "m",
            "p",
        ),
    ];
    rank_risks(&mut risks);
    assert_eq!(risks[0].title, "High");
    assert_eq!(risks[2].title, "Low");
}

#[test]
fn high_impact_high_likelihood_has_highest_score() {
    let critical = RiskItem::new(
        "s",
        "Critical",
        ImpactLevel::High,
        ImpactLevel::High,
        "m",
        "p",
    );
    let low = RiskItem::new("s", "Low", ImpactLevel::Low, ImpactLevel::Low, "m", "p");
    assert!(critical.priority_score() > low.priority_score());
}
