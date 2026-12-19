use super::*;

#[test]
fn tabs_context_menu_reaches_unknown_group_tabs_after_pinned_region() -> Result<(), String> {
    let mut state = tabs_state();
    state
        .screen_state
        .tabs
        .tabs
        .push(TabsScreenTab::new("orphan.md", "orphan").group_id("missing"));

    assert_eq!(
        vec![
            "readme.md",
            "editor.rs",
            "preview.rs",
            "orphan.md",
            "scratch.md",
            "terminal",
        ],
        tab_order(&state)
    );
    click_context_command(&mut state, "orphan.md", CLOSE_RIGHT_INDEX)?;

    assert_eq!("tab_context_close_right", state.screen_state.last_action);
    assert_eq!(
        vec!["readme.md", "editor.rs", "preview.rs", "orphan.md"],
        tab_order(&state)
    );
    Ok(())
}

#[test]
fn tabs_storybook_layout_order_matches_core_visual_order_for_declared_unknown_pinned_ungrouped() {
    let mut state = pinned_pair_state();
    state
        .screen_state
        .tabs
        .tabs
        .push(TabsScreenTab::new("orphan.md", "orphan").group_id("missing"));
    state
        .screen_state
        .tabs
        .tabs
        .retain(|tab| tab.id != "terminal");

    let render_order: Vec<String> = dedicated_tabs::tab_ids_for_test(&state.screen_state.tabs)
        .into_iter()
        .map(str::to_string)
        .collect();

    assert_eq!(state.screen_state.tabs.core_visual_tab_ids(), render_order);
}

#[test]
fn tabs_move_control_uses_visual_index_for_pinned_region() -> Result<(), String> {
    let mut state = pinned_pair_state();

    assert_eq!(
        vec![
            "readme.md",
            "guide.md",
            "editor.rs",
            "preview.rs",
            "scratch.md",
            "terminal",
        ],
        tab_order(&state)
    );
    click_control(&mut state, TabsScreenAction::MoveActiveRight)?;

    assert_eq!("move_tab", state.screen_state.last_action);
    assert_eq!("closeable_tab_reordered", state.screen_state.last_event);
    assert_eq!(
        vec![
            "guide.md",
            "readme.md",
            "editor.rs",
            "preview.rs",
            "scratch.md",
            "terminal",
        ],
        tab_order(&state)
    );
    Ok(())
}

pub(super) fn click_context_command(
    state: &mut StorybookWindowState,
    tab_id: &str,
    command_index: usize,
) -> Result<(), String> {
    open_context_menu(state, tab_id)?;
    let component = preview_detail::component_action_hit_rect(PAGE);
    let labels = dedicated_tabs::context_menu_labels_for_test(&state.screen_state.tabs);
    let menu = require_some(
        dedicated_tabs::context_menu_rect_for_test(&state.screen_state.tabs),
        "context menu rect",
    )?;
    let row_height = menu.height / labels.len();
    assert!(apply_click(
        state,
        component.x + menu.x + 1,
        component.y + menu.y + command_index * row_height + 1,
    ));
    Ok(())
}

pub(super) fn open_context_menu(
    state: &mut StorybookWindowState,
    tab_id: &str,
) -> Result<(), String> {
    let component = preview_detail::component_action_hit_rect(PAGE);
    let tab = require_some(
        dedicated_tabs::tab_rect_for_test(&state.screen_state.tabs, tab_id),
        "tab rect",
    )?;
    assert!(apply_context_click_for_test(
        state,
        component.x + tab.x + 1,
        component.y + tab.y + 1,
    ));
    Ok(())
}

pub(super) fn click_control(
    state: &mut StorybookWindowState,
    action: TabsScreenAction,
) -> Result<(), String> {
    let component = preview_detail::component_action_hit_rect(PAGE);
    let rect = require_some(
        dedicated_tabs::control_rect_for_test(action),
        "tabs control rect",
    )?;
    assert!(apply_click(
        state,
        component.x + rect.x + 1,
        component.y + rect.y + 1,
    ));
    Ok(())
}

pub(super) fn tabs_state() -> StorybookWindowState {
    StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    }
}

pub(super) fn pinned_pair_state() -> StorybookWindowState {
    let mut state = tabs_state();
    state
        .screen_state
        .tabs
        .tabs
        .push(TabsScreenTab::new("guide.md", "guide").pinned(true));
    state.screen_state.tabs.active_tab_id = "readme.md".to_string();
    state
}

pub(super) fn tab_order(state: &StorybookWindowState) -> Vec<&str> {
    dedicated_tabs::tab_ids_for_test(&state.screen_state.tabs)
}
