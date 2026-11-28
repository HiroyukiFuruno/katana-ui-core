pub(super) fn apply_side_menu_scroll_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "side-menu" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("side-menu").contains(x, y) {
        return false;
    }
    state.screen_state.register_side_menu_action(
        crate::visual::screen_state_side_menu::SideMenuScreenAction::Scroll,
    );
    true
}

pub(super) fn apply_shortcut_cheatsheet_scroll_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "shortcut-cheatsheet" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("shortcut-cheatsheet").contains(x, y) {
        return false;
    }
    state.screen_state.register_shortcut_cheatsheet_scroll();
    true
}

pub(super) fn apply_settings_list_scroll_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "settings-list" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("settings-list").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_settings_list_action(settings_list_operation::SettingsListStoryAction::Scroll);
    true
}

pub(super) fn apply_diagnostics_list_scroll_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "diagnostics-list" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("diagnostics-list").contains(x, y) {
        return false;
    }
    state.screen_state.register_diagnostics_list_action(
        diagnostics_list_operation::DiagnosticsListStoryAction::ScrollRetention,
    );
    true
}

pub(super) fn apply_virtualization_scroll_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "virtualization" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("virtualization").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_virtualization_action(virtualization_state::VirtualizationStoryAction::Scroll);
    true
}

pub(super) fn apply_code_diff_scroll_sync_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "code-diff" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("code-diff").contains(x, y) {
        return false;
    }
    state.screen_state.register_code_diff_scroll_sync();
    true
}

pub(super) fn focus_tabs_at_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    tabs_focus::focus_at(state, x, y)
}

#[cfg(test)]
pub(super) fn apply_tabs_keyboard_shortcut_for_test(
    state: &mut StorybookWindowState,
    shortcut: katana_ui_core::widget::molecules::CloseableTabKeyboardShortcut,
) -> bool {
    tabs_keyboard::apply_tabs_keyboard_shortcut(state, shortcut)
}

#[cfg(test)]
pub(super) fn cursor_style_at_for_test(
    state: &StorybookWindowState,
    x: usize,
    y: usize,
) -> StorybookCursorStyle {
    cursor_operation::cursor_style_at(state, x, y)
}

pub(super) fn apply_context_click(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    context_click::apply_context_click(state, x, y)
}

#[cfg(test)]
pub(super) fn apply_context_click_for_test(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    context_click::apply_context_click(state, x, y)
}
