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
