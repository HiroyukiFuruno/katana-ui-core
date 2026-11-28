use super::*;

#[test]
fn text_area_scrollbar_visibility_state_mutation_requires_scroll_enabled_axis() {
    let mut vertical = scroll_state();
    vertical.screen_state.register_settings_contract_change(
        PAGE,
        StorybookUiOptionContract::new("text_area.vertical_scrollbar_visible", "false", "true"),
    );
    assert!(!vertical.screen_state.text_area_vertical_scroll_enabled());
    assert!(!vertical.screen_state.text_area_vertical_scrollbar_visible());
    assert_eq!(
        "text_area.vertical_scrollbar_visible",
        vertical.screen_state.last_setting
    );
    enable_vertical_scrollbar(&mut vertical);
    assert!(vertical.screen_state.text_area_vertical_scroll_enabled());
    assert!(vertical.screen_state.text_area_vertical_scrollbar_visible());

    let mut horizontal = scroll_state();
    horizontal.screen_state.register_settings_contract_change(
        PAGE,
        StorybookUiOptionContract::new("text_area.horizontal_scrollbar_visible", "false", "true"),
    );
    assert!(
        !horizontal
            .screen_state
            .text_area_horizontal_scroll_enabled()
    );
    assert!(
        !horizontal
            .screen_state
            .text_area_horizontal_scrollbar_visible()
    );
    enable_horizontal_scrollbar(&mut horizontal);
    assert!(
        horizontal
            .screen_state
            .text_area_horizontal_scroll_enabled()
    );
    assert!(
        horizontal
            .screen_state
            .text_area_horizontal_scrollbar_visible()
    );
}

fn scroll_state() -> StorybookWindowState {
    StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    }
}

fn enable_vertical_scrollbar(state: &mut StorybookWindowState) {
    state.screen_state.register_settings_contract_change(
        PAGE,
        StorybookUiOptionContract::new("text_area.vertical_scroll_enabled", "false", "true"),
    );
    state.screen_state.register_settings_contract_change(
        PAGE,
        StorybookUiOptionContract::new("text_area.vertical_scrollbar_visible", "false", "true"),
    );
}

fn enable_horizontal_scrollbar(state: &mut StorybookWindowState) {
    state.screen_state.register_settings_contract_change(
        PAGE,
        StorybookUiOptionContract::new("text_area.horizontal_scroll_enabled", "false", "true"),
    );
    state.screen_state.register_settings_contract_change(
        PAGE,
        StorybookUiOptionContract::new("text_area.horizontal_scrollbar_visible", "false", "true"),
    );
}
