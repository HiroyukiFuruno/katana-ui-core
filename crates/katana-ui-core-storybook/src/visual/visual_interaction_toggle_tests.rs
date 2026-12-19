use super::interaction_spec::StorybookInteractionSpec;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at, rect_pixel_diff,
};

use super::window_interaction::{StorybookWindowState, apply_hover_at};

use super::{StorybookVisual, palette, preview_detail, storybook_ui_option_contract};

use crate::catalog::StoryPresetLabels;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "toggle";

const OFF_PRESET: usize = 0;

const ON_PRESET: usize = 1;

const DISABLED_PRESET: usize = 2;

const THEME_PRESET: usize = 3;

const REQUIRED_PRESET_COUNT: usize = 4;

const REQUIRED_OPTION_COUNT: usize = 4;

const BODY_DIFF_THRESHOLD: usize = 80;

const ROW_FILL_SAMPLE_X_OFFSET: usize = 4;

const ROW_FILL_SAMPLE_Y_OFFSET: usize = 4;

const ROW_BORDER_SAMPLE_X_OFFSET: usize = 8;

const SWITCH_TRACK_SAMPLE_X_OFFSET: usize = 6;

const ROUNDED_CORNER_SAMPLE_OFFSET: usize = 0;

#[test]
fn toggle_on_preset_click_returns_to_off_on_first_click() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    state.select_preset(ON_PRESET);
    let row = preview_detail::component_action_hit_rect(PAGE);

    assert_eq!(ON_PRESET, state.preset_index);
    assert!(state.screen_state.toggle_checked);
    assert_eq!("checked=true", state.screen_state.state_label);

    assert!(super::window_interaction::apply_click(
        &mut state,
        row.x + row.width / 2,
        row.y + row.height / 2
    ));

    assert!(!state.screen_state.toggle_checked);
    assert_eq!("toggle_change", state.screen_state.last_action);
    assert_eq!("toggle_changed", state.screen_state.last_event);
    assert_eq!("checked=false", state.screen_state.state_label);
}

fn assert_row_tokens(theme_id: &str, theme: ThemeSnapshot) {
    let off = StorybookVisual.render_preset(theme_id, PAGE, OFF_PRESET, 0);
    let on = StorybookVisual.render_preset(theme_id, PAGE, ON_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let row = super::dedicated_dod_atom_buttons::toggle_row_rect_for_test();
    let switch = super::dedicated_dod_atom_buttons::toggle_switch_rect_for_test();

    assert_eq!(
        Some(colors.border),
        pixel_at(&off, row.x + ROW_BORDER_SAMPLE_X_OFFSET, row.y)
    );
    assert_eq!(
        Some(colors.surface),
        pixel_at(
            &off,
            row.x + ROW_FILL_SAMPLE_X_OFFSET,
            row.y + ROW_FILL_SAMPLE_Y_OFFSET
        )
    );
    assert_eq!(
        Some(colors.accent),
        pixel_at(
            &on,
            switch.x + SWITCH_TRACK_SAMPLE_X_OFFSET,
            switch.y + switch.height / 2
        )
    );
}

#[path = "visual_interaction_toggle_tests/toggle_switch_row.rs"]
mod toggle_switch_row;
