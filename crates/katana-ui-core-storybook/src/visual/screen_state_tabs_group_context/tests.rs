use super::*;
#[cfg(test)]
use crate::visual::screen_state_tabs_group_context::group_context_move::group_move_value;

#[test]
fn group_context_rejects_missing_groups_and_tab_commands() {
    let mut state = TabsScreenState::default();

    let missing_menu = state.open_context_menu_for_group("missing", 10, 20);
    let missing_toggle =
        state.apply_group_context_command("missing", TabsContextMenuCommand::GroupCollapse);
    let invalid_command = state.apply_group_context_command("docs", TabsContextMenuCommand::Close);
    let missing_move =
        state.apply_group_context_command("missing", TabsContextMenuCommand::GroupMove);
    let missing_ungroup =
        state.apply_group_context_command("missing", TabsContextMenuCommand::GroupUngroup);
    let missing_close =
        state.apply_group_context_command("missing", TabsContextMenuCommand::GroupClose);

    assert_eq!("tabs.group=missing", missing_menu.state);
    assert_eq!("tabs.group=missing", missing_toggle.state);
    assert_eq!("tabs.command=invalid", invalid_command.state);
    assert_eq!("tabs.group=missing", missing_move.state);
    assert_eq!("tabs.group=missing", missing_ungroup.state);
    assert_eq!("tabs.group=missing", missing_close.state);
    assert!(state.context_menu.is_none());
}

#[test]
fn redundant_group_expand_reports_noop_and_overflow_labels_are_stable() {
    let mut state = TabsScreenState::default();

    let expand = state.apply_group_context_command("docs", TabsContextMenuCommand::GroupExpand);
    let move_single = state.apply_group_context_command("docs", TabsContextMenuCommand::GroupMove);

    assert_eq!("tabs.context=noop", expand.state);
    assert_eq!("tabs.context=noop", move_single.state);
    assert_eq!("target_index=overflow", group_move_value(usize::MAX));
    assert_eq!(
        "tabs.context=applied target_index=overflow",
        group_move_state(usize::MAX)
    );
}
