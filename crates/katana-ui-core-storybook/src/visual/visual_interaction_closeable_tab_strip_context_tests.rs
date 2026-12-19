use super::dedicated_closeable_tab_strip;

use super::visual_interaction_closeable_tab_strip_context_support::{
    active_tab, click_open_context_command, click_tab_context_command, closeable_state, has_tab,
    open_tab_context_menu, tab_order,
};

const CLOSE_INDEX: usize = 0;

const CLOSE_OTHERS_INDEX: usize = 1;

const CLOSE_ALL_INDEX: usize = 2;

const CLOSE_RIGHT_INDEX: usize = 3;

const CLOSE_LEFT_INDEX: usize = 4;

const PIN_INDEX: usize = 5;

const MOVE_TO_GROUP_INDEX: usize = 6;

const NEW_GROUP_INDEX: usize = 7;

const DOCS_GROUP_INDEX: usize = 8;

const RESTORE_CLOSED_INDEX: usize = 9;

#[test]
fn closeable_tab_strip_context_menu_keeps_pinned_tabs_fixed_until_unpinned() -> Result<(), String> {
    let mut close_blocked = closeable_state();
    open_tab_context_menu(&mut close_blocked, "readme.md")?;
    let pinned_labels = dedicated_closeable_tab_strip::context_menu_labels_for_test(
        &close_blocked.screen_state.tabs,
    );
    assert!(!pinned_labels.contains(&"新しいグループを作成"));
    assert!(!pinned_labels.contains(&"グループに追加"));
    click_tab_context_command(&mut close_blocked, "readme.md", CLOSE_INDEX)?;
    assert!(has_tab(&close_blocked, "readme.md"));
    assert_eq!(
        "closeable_tab_context_close_blocked",
        close_blocked.screen_state.last_event
    );

    let mut unpinned = closeable_state();
    click_tab_context_command(&mut unpinned, "readme.md", PIN_INDEX)?;
    assert!(!active_tab(&unpinned)?.pinned);
    click_tab_context_command(&mut unpinned, "readme.md", CLOSE_INDEX)?;
    assert!(!has_tab(&unpinned, "readme.md"));
    Ok(())
}

#[test]
fn closeable_tab_strip_context_menu_click_uses_rendered_item_id() -> Result<(), String> {
    let mut state = closeable_state();
    open_tab_context_menu(&mut state, "scratch.md")?;
    state
        .screen_state
        .tabs
        .context_menu
        .as_mut()
        .ok_or_else(|| "context menu is missing".to_string())?
        .items[0]
        .id = "pin".to_string();
    click_open_context_command(&mut state, 0)?;

    assert_eq!("tab_context_pin", state.screen_state.last_action);
    assert_eq!("closeable_tab_pin_changed", state.screen_state.last_event);
    assert!(active_tab(&state)?.pinned);
    Ok(())
}

#[path = "visual_interaction_closeable_tab_strip_context_tests/tab_closeable_context.rs"]
mod tab_closeable_context;
