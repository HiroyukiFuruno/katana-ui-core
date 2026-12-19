use super::*;

#[test]
fn tree_view_preview_actions_expose_hover_focus_keyboard_and_scroll_ports() {
    assert_tree_view_preview_action(
        "tree-view-hover",
        "tree_hover_item",
        "hover_start",
        "hover=katana/a.md",
    );
    assert_tree_view_preview_action(
        "tree-view-focus",
        "tree_focus_item",
        "tree_item_focused",
        "focus=katana/a.md",
    );
    assert_tree_view_preview_action(
        "tree-view-keyboard",
        "tree_keyboard_select",
        "tree_selected",
        "selected=katana/a.md",
    );
    assert_tree_view_preview_action(
        "tree-view-scroll",
        "tree_scroll_retained",
        "tree_scroll_offset_kept",
        "scroll=retained",
    );
}

pub(super) fn assert_tree_view_preview_action(
    page: &str,
    expected_action: &str,
    expected_event: &str,
    expected_state: &str,
) {
    let mut state = StorybookScreenState::default();

    state.register_preview_action(page);

    assert_eq!(expected_action, state.last_action);
    assert_eq!(expected_event, state.last_event);
    assert_eq!(expected_state, state.state_label);
}

#[test]
fn tree_view_setting_action_keeps_instance_setting_isolated() {
    let mut state = tree_state(FOLDERS_PRESET);

    state.select_instance(PRIMARY_INSTANCE);
    click_context_menu_option(&mut state);
    let primary = state.screen_state.clone();
    let primary_canvas = render_state(&state);
    assert_eq!("context_menu", primary.last_setting);
    assert_eq!("enabled", primary.last_setting_value);
    assert_eq!("tree.context_menu=enabled", primary.state_label);

    state.select_instance(SECONDARY_INSTANCE);
    assert_eq!("none", state.screen_state.last_action);
    assert_eq!("idle", state.screen_state.state_label);
    let secondary_canvas = render_state(&state);

    state.select_instance(PRIMARY_INSTANCE);
    assert_eq!(primary.last_setting, state.screen_state.last_setting);
    assert_eq!(
        primary.last_setting_value,
        state.screen_state.last_setting_value
    );
    assert_eq!(primary.state_label, state.screen_state.state_label);
    assert!(
        component_body_pixel_diff(PAGE, &primary_canvas, &secondary_canvas) > BODY_DIFF_THRESHOLD
    );
}

pub(super) fn assert_tree_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, FOLDERS_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let component = preview_detail::component_action_hit_rect(PAGE);

    assert_eq!(
        Some(colors.surface),
        pixel_at(
            &canvas,
            component.x + TREE_PANEL_X + TREE_SAMPLE_X_OFFSET,
            component.y + TREE_PANEL_Y + TREE_SAMPLE_Y_OFFSET
        )
    );
}

pub(super) fn click_context_menu_option(state: &mut StorybookWindowState) {
    let row = layout_metrics::inspector_setting_row_hit_rect(CONTEXT_MENU_OPTION_INDEX);

    assert!(apply_click(state, row.x + 1, row.y + 1));
}
