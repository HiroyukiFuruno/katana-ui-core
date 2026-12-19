use super::screen_state_tabs::{TabsScreenAction, TabsScreenTab};

use super::visual_interaction_test_support::require_some;

use super::window_interaction::{
    StorybookWindowState, apply_click, apply_context_click_for_test, apply_tabs_drag_at_for_test,
    release_tabs_drag_for_test, start_tabs_drag_at_for_test,
};

use super::{dedicated_tabs, preview_detail};

const PAGE: &str = "tabs";

const CLOSE_RIGHT_INDEX: usize = 3;

#[test]
fn tabs_drag_moves_pinned_tab_by_visual_order_and_ends_drag() -> Result<(), String> {
    let mut state = pinned_pair_state();
    let component = preview_detail::component_action_hit_rect(PAGE);
    let readme = require_some(
        dedicated_tabs::tab_rect_for_test(&state.screen_state.tabs, "readme.md"),
        "readme tab rect",
    )?;
    let guide = require_some(
        dedicated_tabs::tab_rect_for_test(&state.screen_state.tabs, "guide.md"),
        "guide tab rect",
    )?;

    assert!(start_tabs_drag_at_for_test(
        &mut state,
        component.x + readme.x + readme.width / 2,
        component.y + readme.y + readme.height / 2,
    ));
    assert_eq!("tab_drag_start", state.screen_state.last_action);
    assert_eq!("closeable_tab_drag_started", state.screen_state.last_event);
    assert!(apply_tabs_drag_at_for_test(
        &mut state,
        component.x + guide.x + guide.width - 1,
        component.y + guide.y + guide.height / 2,
    ));
    assert_eq!("tab_drag_move", state.screen_state.last_action);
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

    assert!(release_tabs_drag_for_test(&mut state));
    assert_eq!("tab_drag_end", state.screen_state.last_action);
    assert_eq!("closeable_tab_drag_ended", state.screen_state.last_event);
    assert_eq!("tabs.dragging=false", state.screen_state.state_label);
    Ok(())
}

#[path = "visual_interaction_tabs_order_tests/pinned_tabs_context.rs"]
mod pinned_tabs_context;
use pinned_tabs_context::{pinned_pair_state, tab_order};
