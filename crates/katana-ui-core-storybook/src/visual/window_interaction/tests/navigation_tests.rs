use super::super::{StorybookWindowState, apply_click, click_content_y};

use crate::catalog::story_map::{StoryGroup, StorySection};

use crate::visual::navigation_tree::{NavigationRow, row_from_click};

use crate::visual::panel_scroll_state::{
    PanelScrollOffsets, PanelScrollOverflowModel, PanelScrollRegion,
};

use crate::visual::{layout_metrics, render};

const DIFF_THRESHOLD: usize = 8_000;

#[test]
fn navigation_scroll_retained_when_selecting_tree_view_after_deep_scroll() {
    let mut state = StorybookWindowState::default();
    let Some((x, logical_y)) = logical_target_for_page("tree-view", &state) else {
        assert!(
            logical_target_for_page("tree-view", &state).is_some(),
            "tree-view row must exist in navigation tree"
        );
        return;
    };
    let panel = layout_metrics::navigation_menu_panel_rect();
    let max_scroll = PanelScrollOverflowModel::max_scroll_y_for(
        PanelScrollRegion::Navigation,
        state.selected_page,
        state.tree_expansion,
    );
    state.panel_scroll.navigation_y = logical_y
        .saturating_sub(panel.bottom().saturating_sub(layout_metrics::NAV_ROW_STEP))
        .min(max_scroll);
    let before_scroll = state.panel_scroll.navigation_y;
    let visible_y =
        logical_y.saturating_sub(state.panel_scroll.navigation_y + state.panel_scroll.root_y);
    let content_y = click_content_y(&state, x, visible_y);

    assert!(before_scroll > 0);
    assert!(panel.contains(x, visible_y));
    assert!(apply_click(&mut state, x, content_y));

    assert_eq!("tree-view", state.selected_page);
    assert_eq!(
        before_scroll, state.panel_scroll.navigation_y,
        "selecting tree-view after deep navigation scroll must not jump back to the top"
    );
    let visible_after =
        logical_y.saturating_sub(state.panel_scroll.navigation_y + state.panel_scroll.root_y);
    assert!(panel.contains(x, visible_after));
}

#[test]
fn navigation_page_row_hit_target_accepts_last_pixel_and_rejects_outside_x() {
    let mut state = StorybookWindowState::default();
    let target = click_target_for_page("tree-view");
    assert!(target.is_some());
    if let Some((_, y)) = target {
        let hit_x = layout_metrics::NAV_ROW_X + layout_metrics::NAV_ROW_WIDTH - 1;
        let outside_x = layout_metrics::NAV_ROW_X + layout_metrics::NAV_ROW_WIDTH;
        assert!(apply_click(&mut state, hit_x, y));
        assert_eq!("tree-view", state.selected_page);
        assert!(!apply_click(&mut state, outside_x, y));
    }
}

fn logical_target_for_page(page: &str, state: &StorybookWindowState) -> Option<(usize, usize)> {
    let x = layout_metrics::NAV_ROW_X + 1;
    let max_y = PanelScrollOverflowModel::max_scroll_y_for(
        PanelScrollRegion::Navigation,
        state.selected_page,
        state.tree_expansion,
    ) + layout_metrics::CONTENT_HEIGHT;
    for logical_y in 0..max_y {
        if let Some(row) = row_from_click(x, logical_y, state.tree_expansion) {
            let is_target = matches!(
                row,
                NavigationRow::Page { page: found, .. }
                | NavigationRow::PageWithoutSection { page: found, .. }
                    if found == page
            );
            if is_target {
                return Some((x, logical_y));
            }
        }
    }
    None
}

#[path = "navigation_tests/click_page_mapping.rs"]
mod click_page_mapping;
use click_page_mapping::{click_target_for_page, click_target_for_page_in_state};

#[path = "navigation_tests/click_navigation_mapping.rs"]
mod click_navigation_mapping;
