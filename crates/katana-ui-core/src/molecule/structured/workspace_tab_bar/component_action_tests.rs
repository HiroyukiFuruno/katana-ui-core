use super::*;

#[path = "component_action_coverage_tests.rs"]
mod coverage_tests;

#[test]
fn action_family_dispatchers_ignore_an_unrelated_tab_selection_without_mutation() {
    let mut bar = WorkspaceTabBar::new("workspace");
    let action = UiAction::tab_select(bar.state.state_id.clone(), "unrelated");
    let before = bar.state.interaction(bar.options.tabs.len());
    assert!(bar.apply_close_action(&action).is_empty());
    assert!(bar.apply_tab_move(&action).is_empty());
    assert!(bar.apply_group_mutation(&action).is_empty());
    assert_eq!(bar.state.interaction(bar.options.tabs.len()), before);
    assert!(bar.event_log.is_empty());
}
