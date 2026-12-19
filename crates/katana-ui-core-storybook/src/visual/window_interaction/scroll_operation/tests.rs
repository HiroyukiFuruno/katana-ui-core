use super::*;
use crate::visual::preview_detail;

#[test]
fn component_wheel_routes_cover_specialized_scroll_actions() {
    for page in [
        "list",
        "select-box",
        "code-diff",
        "selection-list",
        "side-menu",
        "shortcut-cheatsheet",
        "settings-list",
        "diagnostics-list",
        "virtualization",
    ] {
        let rect = preview_detail::component_action_hit_rect(page);
        let mut state = StorybookWindowState {
            selected_page: page,
            ..StorybookWindowState::default()
        };

        assert!(
            apply_scroll_delta_at(&mut state, rect.x + 1, rect.y + 1, -1.0),
            "{page} must consume wheel input inside its component surface"
        );
        assert_ne!("none", state.screen_state.last_action, "{page}");
    }
}

#[test]
fn zero_deltas_and_root_drag_boundaries_are_explicit() {
    let mut state = StorybookWindowState::default();
    assert!(!apply_scroll_delta_at(&mut state, 0, 0, 0.0));
    assert!(!apply_scroll_delta_x_at(&mut state, 0, 0, 0.0));

    let changed = apply_scrollbar_drag(&mut state, PanelScrollRegion::Root, usize::MAX);
    assert!(changed);
    assert_eq!(state.panel_scroll.root_y, state.scroll_y);
}

#[test]
fn horizontal_wheel_over_overflowing_preset_tabs_changes_only_tab_offset() {
    let mut state = StorybookWindowState {
        selected_page: "text-input",
        ..StorybookWindowState::default()
    };
    let viewport = crate::visual::preset_tab_scroll::viewport_rect();

    assert!(apply_scroll_delta_x_at(
        &mut state,
        viewport.x + 1,
        viewport.y + 1,
        -1.0,
    ));
    assert!(state.preset_tab_scroll_x > 0);
    assert_eq!(0, state.scroll_y);
}
