use super::super::{StorybookWindowState, apply_click, apply_context_click};

use crate::requirements::StoryRequirements;

use crate::visual::button_options::{StorybookButtonOptionControl, control_rect};

use crate::visual::dedicated_dod_molecule_tree_parts as tree_parts;

use crate::visual::interaction_spec::StorybookInteractionSpec;

use crate::visual::visual_interaction_test_support::rect_non_background_pixels;

use crate::visual::{layout_metrics, palette, preview_detail, render};

const UI_INTERACTION_DIFF_THRESHOLD: usize = 500;

const MIN_HIT_TARGET_PIXELS: usize = 64;

const REPRESENTATIVE_PREVIEW_PAGES: &[&str] = &[
    "toggle",
    "select-box",
    "color-swatch",
    "tooltip",
    "popover",
    "accordion",
    "split-pane",
    "modal-overlay",
    "color-picker-rgba",
    "code-diff",
    "badge",
    "card",
    "side-menu",
];

#[test]
fn every_required_page_preview_hit_target_contains_drawn_component_pixels() {
    for &page in StoryRequirements::required_pages() {
        let canvas = render::render_storybook_canvas_for_preset("dark", page, 0, 0);
        let target = preview_detail::component_action_hit_rect(page);

        assert!(target.width > 0, "{page} lacks preview hit target");
        assert!(
            rect_non_background_pixels(target, &canvas, palette::DEFAULT_BACKGROUND)
                > MIN_HIT_TARGET_PIXELS,
            "{page} hit target does not contain rendered component pixels"
        );
    }
}

#[test]
fn clicking_visible_tree_view_row_uses_the_drawn_row_hit_target() {
    let mut state = StorybookWindowState {
        selected_page: "tree-view",
        ..StorybookWindowState::default()
    };
    let x = preview_detail::HERO_PREVIEW_X_FOR_TEST + tree_parts::LABEL_X + 8;
    let y = preview_detail::HERO_PREVIEW_Y_FOR_TEST
        + tree_parts::TREE_PANEL_Y
        + tree_parts::ROW_HEIGHT / 2;

    assert!(apply_click(&mut state, x, y));
    assert_eq!(1, state.screen_state.action_count);
    assert_eq!("tree_click_toggle", state.screen_state.last_action);
    assert_eq!("tree_toggled", state.screen_state.last_event);
    assert_eq!("open=false", state.screen_state.state_label);
}

#[test]
fn clicking_tree_view_after_preview_scroll_retains_tree_scroll_offset() {
    let mut state = StorybookWindowState {
        selected_page: "tree-view",
        ..StorybookWindowState::default()
    };
    state.screen_state.tree_view_scroll_offset = 96;
    let x = preview_detail::HERO_PREVIEW_X_FOR_TEST + tree_parts::LABEL_X + 8;
    let y = preview_detail::HERO_PREVIEW_Y_FOR_TEST
        + tree_parts::TREE_PANEL_Y
        + tree_parts::ROW_HEIGHT / 2;

    assert!(apply_click(&mut state, x, y));

    assert_eq!(96, state.screen_state.tree_view_scroll_offset);
    assert_eq!("tree_select_file", state.screen_state.last_action);
    assert_eq!("tree_selected", state.screen_state.last_event);
    assert_eq!("katana/nested/b.md", state.screen_state.last_setting_value);
}

#[test]
fn clicking_outside_controls_does_not_mutate_state() {
    let mut state = StorybookWindowState::default();
    let original = state.clone();

    assert!(!apply_click(&mut state, 0, 0));
    assert_eq!(original, state);
}

fn assert_preview_click_updates_state_and_pixels(page: &'static str) {
    let mut state = StorybookWindowState {
        selected_page: page,
        ..StorybookWindowState::default()
    };
    let before = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    let target = preview_detail::component_action_hit_rect(state.selected_page);

    assert!(target.width > 0, "{page} lacks preview action target");
    assert!(
        apply_click(&mut state, target.x + 1, target.y + 1),
        "{page} preview action did not mutate state"
    );
    let spec = StorybookInteractionSpec::for_page(page);
    assert_eq!(1, state.screen_state.action_count, "{page} action count");
    assert_eq!(spec.action, state.screen_state.last_action, "{page} action");
    assert_eq!(spec.event, state.screen_state.last_event, "{page} event");
    assert_eq!(spec.state, state.screen_state.state_label, "{page} state");

    let after = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    assert!(
        pixel_diff(&before, &after) > UI_INTERACTION_DIFF_THRESHOLD,
        "{page} preview action did not repaint canvas"
    );
}

#[path = "preview_action_tests/clicking_button_preview.rs"]
mod clicking_button_preview;
use clicking_button_preview::pixel_diff;
