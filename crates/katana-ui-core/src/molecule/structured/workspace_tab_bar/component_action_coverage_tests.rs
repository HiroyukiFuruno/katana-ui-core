use super::*;
use crate::component::ComponentAction;

#[test]
fn component_actions_route_visual_selection_and_both_group_targets() {
    let mut bar = WorkspaceTabBar::new("workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .tab(WorkspaceTab::new("first", "First"))
        .tab(WorkspaceTab::new("second", "Second"));
    let target = bar.state.state_id.clone();

    assert!(
        ComponentAction::apply_action(&mut bar, &UiAction::set_selected_index(target.clone(), 1),)
            .handled
    );
    assert_eq!(
        Some("second"),
        bar.state()
            .active_tab_id
            .as_ref()
            .map(WorkspaceTabId::as_str)
    );

    assert!(
        ComponentAction::apply_action(
            &mut bar,
            &UiAction::tab_move_to_group(target.clone(), "second", "docs"),
        )
        .handled
    );
    assert!(ComponentAction::apply_action(
        &mut bar,
        &UiAction::tab_move_to_ungrouped(target, "second"),
    )
    .handled);
    assert!(
        bar.options()
            .tabs
            .iter()
            .find(|tab| tab.id.as_str() == "second")
            .is_some_and(|tab| tab.group_id.is_none())
    );
}

#[test]
fn component_actions_route_pin_and_unpin_for_the_targeted_tab() {
    let mut bar = WorkspaceTabBar::new("workspace").tab(WorkspaceTab::new("first", "First"));
    let target = bar.state.state_id.clone();

    let pinned =
        ComponentAction::apply_action(&mut bar, &UiAction::tab_pin(target.clone(), "first", true));
    assert!(pinned.handled);
    assert_eq!("tab_pin", pinned.callback_log[0].action);
    assert!(bar.options().tabs[0].pinned);

    let unpinned =
        ComponentAction::apply_action(&mut bar, &UiAction::tab_pin(target, "first", false));
    assert!(unpinned.handled);
    assert_eq!("tab_unpin", unpinned.callback_log[0].action);
    assert!(!bar.options().tabs[0].pinned);
}

#[test]
fn component_actions_ignore_foreign_and_unsupported_actions() {
    let mut bar = WorkspaceTabBar::new("workspace").tab(WorkspaceTab::new("first", "First"));
    let before = bar.state.interaction(bar.options.tabs.len());
    let foreign = UiAction::tab_select(crate::render_model::UiStateId::new("foreign"), "first");
    let ignored = ComponentAction::apply_action(&mut bar, &foreign);
    assert!(!ignored.handled);
    assert_eq!(before, bar.state.interaction(bar.options.tabs.len()));

    let unsupported = UiAction::press(bar.state.state_id.clone());
    let ignored = ComponentAction::apply_action(&mut bar, &unsupported);
    assert!(!ignored.handled);
    assert_eq!(before, bar.state.interaction(bar.options.tabs.len()));
}
