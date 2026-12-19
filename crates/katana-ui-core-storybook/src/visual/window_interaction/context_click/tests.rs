use super::{
    StorybookWindowState, apply_context_click, closeable_tab_strip_context_target,
    closeable_tab_strip_group_context_target, tabs_context_target, tabs_group_context_target,
};
use crate::visual::preview_detail;

#[test]
fn context_helpers_and_menu_surfaces_reject_points_outside_their_targets() {
    let tabs = StorybookWindowState {
        selected_page: "tabs",
        ..StorybookWindowState::default()
    };
    assert!(tabs_context_target(&tabs, 0, 0).is_none());
    assert!(tabs_group_context_target(&tabs, 0, 0).is_none());

    let closeable = StorybookWindowState {
        selected_page: "closeable-tab-strip",
        ..StorybookWindowState::default()
    };
    assert!(closeable_tab_strip_context_target(&closeable, 0, 0).is_none());
    assert!(closeable_tab_strip_group_context_target(&closeable, 0, 0).is_none());

    let mut context_menu = StorybookWindowState {
        selected_page: "context-menu",
        ..StorybookWindowState::default()
    };
    assert!(!apply_context_click(&mut context_menu, 0, 0));

    let mut menu = StorybookWindowState {
        selected_page: "menu",
        ..StorybookWindowState::default()
    };
    menu.screen_state.selection.select_open = true;
    let menu_component = preview_detail::component_action_hit_rect("menu");
    assert!(!apply_context_click(
        &mut menu,
        menu_component.x + 1,
        menu_component.y + 1
    ));

    let mut menu_button = StorybookWindowState {
        selected_page: "menu-button",
        ..StorybookWindowState::default()
    };
    let button_component = preview_detail::component_action_hit_rect("menu-button");
    assert!(!apply_context_click(
        &mut menu_button,
        button_component.right() - 1,
        button_component.bottom() - 1
    ));
}
