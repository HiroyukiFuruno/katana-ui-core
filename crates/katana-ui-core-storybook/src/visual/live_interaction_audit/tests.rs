use super::{checkbox_row_click_scenario, live_interaction_audit_report, radio_row_click_scenario};

#[test]
fn live_interaction_audit_unit_covers_critical_binary_scenarios() {
    let scenarios = [checkbox_row_click_scenario(), radio_row_click_scenario()];
    let diagnostics: Vec<_> = scenarios
        .iter()
        .map(|scenario| {
            format!(
                "{}:{} kind={} diff={}",
                scenario.page,
                scenario.operation,
                scenario.operation_kind,
                scenario.body_pixel_diff
            )
        })
        .collect();

    assert!(
        scenarios.iter().all(|scenario| scenario.passed),
        "critical binary scenarios failed: {diagnostics:?}"
    );

    let summary = live_interaction_audit_report().summary();
    assert!(summary.contains("live_interactions="));
    assert!(summary.contains("checkbox_changed=true"));
    assert!(summary.contains("radio_changed=true"));
}
