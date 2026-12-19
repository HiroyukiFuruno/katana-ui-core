use super::dedicated_closeable_tab_strip;

use super::visual_interaction_closeable_tab_strip_context_support::{
    click_open_context_command, closeable_state, has_tab, open_group_context_menu,
};

const GROUP_COLOR_INDEX: usize = 1;

const GROUP_COLLAPSE_INDEX: usize = 2;

const GROUP_MOVE_INDEX: usize = 3;

const GROUP_UNGROUP_INDEX: usize = 4;

const GROUP_CLOSE_INDEX: usize = 5;

const REVIEW_GROUP_COLOR: u32 = 0x5aa65a;

fn assert_group_move_command() -> Result<(), String> {
    let mut move_state = closeable_state();
    move_state
        .screen_state
        .tabs
        .groups
        .push(super::screen_state_tabs::TabsScreenGroup {
            id: "review".to_string(),
            title: "Review".to_string(),
            color: REVIEW_GROUP_COLOR,
            collapsed: false,
        });
    open_group_context_menu(&mut move_state, "docs")?;
    click_open_context_command(&mut move_state, GROUP_MOVE_INDEX)?;
    assert_eq!("group_context_move", move_state.screen_state.last_action);
    assert_eq!(
        "closeable_tab_group_reordered",
        move_state.screen_state.last_event
    );
    assert_eq!(
        vec!["review", "docs"],
        move_state
            .screen_state
            .tabs
            .groups
            .iter()
            .map(|group| group.id.as_str())
            .collect::<Vec<_>>()
    );
    Ok(())
}

fn assert_group_ungroup_command() -> Result<(), String> {
    let mut ungroup_state = closeable_state();
    open_group_context_menu(&mut ungroup_state, "docs")?;
    click_open_context_command(&mut ungroup_state, GROUP_UNGROUP_INDEX)?;
    assert_eq!(
        "group_context_ungroup",
        ungroup_state.screen_state.last_action
    );
    assert_eq!(
        "closeable_tab_group_removed",
        ungroup_state.screen_state.last_event
    );
    assert!(ungroup_state.screen_state.tabs.groups.is_empty());
    assert!(
        ungroup_state
            .screen_state
            .tabs
            .tabs
            .iter()
            .all(|tab| tab.group_id.is_none())
    );
    Ok(())
}

#[path = "visual_interaction_closeable_tab_strip_group_context_tests/group_closeable_context.rs"]
mod group_closeable_context;
