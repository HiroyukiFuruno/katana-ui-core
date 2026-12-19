use super::palette::VisualPalette;

use super::visual_interaction_test_support::require_some;

use super::window_interaction::{
    StorybookWindowState, apply_click, apply_scroll_delta_at_for_test,
};

use super::{Canvas, StorybookVisual, layout_metrics, preset_tab_scroll, preview_detail};

use crate::catalog::StoryPresetLabels;

use katana_ui_core::theme::ThemeSnapshot;

const PAGE: &str = "text-input";

#[test]
fn preset_tab_hit_bounds_reject_gap_and_clipped_edges() -> Result<(), String> {
    let viewport = preset_tab_scroll::viewport_rect();
    let scroll_x = 1;
    let first_visible = require_some(
        preset_tab_scroll::visual_rect_for_index(PAGE, 1, false, scroll_x),
        "first fully visible tab should be exposed after a partial scroll",
    )?;
    let hit_y = first_visible.y + first_visible.height / 2;

    assert_eq!(
        None,
        preset_tab_scroll::hit_index_at(PAGE, viewport.x, hit_y, scroll_x)
    );
    assert_eq!(
        Some(1),
        preset_tab_scroll::hit_index_at(PAGE, first_visible.x, hit_y, scroll_x)
    );
    assert_eq!(
        None,
        preset_tab_scroll::hit_index_at(PAGE, viewport.right(), hit_y, scroll_x)
    );
    assert_eq!(
        None,
        preset_tab_scroll::hit_index_at(PAGE, first_visible.x, viewport.y - 1, scroll_x)
    );
    Ok(())
}

#[test]
fn wheel_over_preset_tabs_scrolls_tabs_without_scrolling_root() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let viewport = preset_tab_scroll::viewport_rect();

    assert!(apply_scroll_delta_at_for_test(
        &mut state,
        viewport.x + 1,
        viewport.y + 1,
        -1.0
    ));

    assert_eq!(layout_metrics::PRESET_WIDTH, state.preset_tab_scroll_x);
    assert_eq!(0, state.scroll_y);
}

#[test]
fn preset_tab_scroll_handles_empty_pages_zero_delta_reverse_wheel_and_missing_labels() {
    let viewport = preset_tab_scroll::viewport_rect();
    assert_eq!(0, preset_tab_scroll::ensure_index_visible("unknown", 4, 8));
    assert_eq!(0, preset_tab_scroll::max_scroll_x_for_page("unknown"));
    assert_eq!(0, preset_tab_scroll::scroll_delta("unknown", 8, -1.0));
    assert_eq!(10, preset_tab_scroll::scroll_delta(PAGE, 10, 0.0));
    assert_eq!(
        0,
        preset_tab_scroll::scroll_delta(PAGE, layout_metrics::PRESET_WIDTH, 1.0)
    );
    assert_eq!(
        Some(0),
        preset_tab_scroll::hit_index_at("unknown", viewport.x + 1, viewport.y + 1, 0)
    );
    assert_eq!(
        None,
        preset_tab_scroll::hit_index_at("unknown", viewport.right() - 1, viewport.y + 1, 0)
    );
}

#[path = "visual_preset_tab_scroll_tests/preset_tab_viewport.rs"]
mod preset_tab_viewport;
