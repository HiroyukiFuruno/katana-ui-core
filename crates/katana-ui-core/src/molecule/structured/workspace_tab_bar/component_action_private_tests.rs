use super::*;
use crate::render_model::UiStateId;

#[test]
fn specialized_dispatchers_ignore_unrelated_actions() {
    let mut bar = WorkspaceTabBar::new("workspace");
    let unrelated = UiAction::press(UiStateId::new("workspace"));

    assert!(bar.apply_close_action(&unrelated).is_empty());
    assert!(bar.apply_tab_move(&unrelated).is_empty());
    assert!(bar.apply_group_mutation(&unrelated).is_empty());
}

#[test]
fn close_and_restore_actions_update_a_populated_bar() {
    let id = || UiStateId::new("workspace");
    for action in [
        UiAction::tab_close(id(), "b"),
        UiAction::tab_close_others(id(), "b"),
        UiAction::tab_close_to_left(id(), "b"),
        UiAction::tab_close_to_right(id(), "b"),
        UiAction::tab_close_all(id()),
    ] {
        let mut bar = WorkspaceTabBar::new("workspace")
            .stable_state_id("workspace")
            .tab(WorkspaceTab::new("a", "A"))
            .tab(WorkspaceTab::new("b", "B"))
            .tab(WorkspaceTab::new("c", "C"));
        assert!(
            ComponentAction::apply_action(&mut bar, &action).handled,
            "{action:?}"
        );
        let remaining = bar.options().tabs.len();
        assert!(remaining < 3);
        assert!(
            ComponentAction::apply_action(&mut bar, &UiAction::tab_restore_closed(id())).handled
        );
        assert_eq!(bar.options().tabs.len(), remaining + 1);
    }
}

#[test]
fn move_and_group_actions_preserve_the_target_identity() {
    let id = || UiStateId::new("workspace");
    let mut bar = WorkspaceTabBar::new("workspace")
        .stable_state_id("workspace")
        .group(WorkspaceTabGroup::new("existing", "Existing"))
        .tab(WorkspaceTab::new("a", "A"))
        .tab(WorkspaceTab::new("b", "B"));
    for action in [
        UiAction::tab_move(id(), "a", 1),
        UiAction::tab_move_to_new_group(id(), "a", "new", "New"),
        UiAction::tab_move_group(id(), "new", 0),
        UiAction::tab_rename_group(id(), "new", "Updated"),
        UiAction::tab_set_group_color(id(), "new", "#123456"),
        UiAction::tab_toggle_group_collapse(id(), "new"),
        UiAction::tab_ungroup(id(), "new"),
        UiAction::tab_move_to_group(id(), "b", "existing"),
        UiAction::tab_close_group(id(), "existing"),
    ] {
        assert!(
            ComponentAction::apply_action(&mut bar, &action).handled,
            "{action:?}"
        );
    }
    assert_eq!(bar.options().tabs.len(), 1);
    assert_eq!(bar.options().tabs[0].id.as_str(), "a");
}
