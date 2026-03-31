/// Unit tests: estimate range and dependency extraction (T028, US2).
use techflow_simulator::llm::prompts::PromptMode;
use techflow_simulator::tui::input::infer_prompt_mode as input_mode;

#[test]
fn plan_command_maps_to_planning_mode() {
    assert_eq!(input_mode("/plan"), PromptMode::Planning);
    assert_eq!(input_mode("how long will this take?"), PromptMode::Planning);
    assert_eq!(
        input_mode("estimate the auth refactor"),
        PromptMode::Planning
    );
    assert_eq!(
        input_mode("what milestones do we need?"),
        PromptMode::Planning
    );
}

#[test]
fn risk_command_maps_to_risk_mode() {
    assert_eq!(input_mode("/risks"), PromptMode::RiskAnalysis);
    assert_eq!(
        input_mode("what risks do we face?"),
        PromptMode::RiskAnalysis
    );
    assert_eq!(
        input_mode("what could go wrong with this change?"),
        PromptMode::RiskAnalysis
    );
}

#[test]
fn generic_question_maps_to_discussion() {
    assert_eq!(input_mode("where is auth handled?"), PromptMode::Discussion);
    assert_eq!(
        input_mode("explain the session management code"),
        PromptMode::Discussion
    );
}
