use super::interaction_spec::StorybookInteractionSpec;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::window_interaction::{
    StorybookWindowState, apply_clickable_keyboard_activation_for_audit, apply_hover_at,
    apply_selection_list_scroll_for_audit, focus_clickable_at_for_audit,
};

use super::{
    StorybookVisual, palette, preview_detail, selection_control_metrics as sm,
    storybook_ui_option_contract,
};

use crate::catalog::StoryPresetLabels;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "selection-list";

const ITEMS_PRESET: usize = 0;

const SELECT_PRESET: usize = 1;

const MULTI_PRESET: usize = 2;

const THEME_PRESET: usize = 3;

const REQUIRED_PRESET_COUNT: usize = 4;

const REQUIRED_OPTION_COUNT: usize = 4;

const BODY_DIFF_THRESHOLD: usize = 80;

const LIST_FILL_SAMPLE_X_OFFSET: usize = 4;

const LIST_FILL_SAMPLE_Y_OFFSET: usize = 4;

#[test]
fn selection_list_light_and_dark_rows_use_theme_tokens() {
    assert_list_tokens(DARK_THEME, ThemeSnapshot::dark());
    assert_list_tokens(LIGHT_THEME, ThemeSnapshot::light());
}

fn assert_list_tokens(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, ITEMS_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let component = preview_detail::component_action_hit_rect(PAGE);
    let list_x = component.x + sm::TRIGGER_X;
    let list_y = component.y + sm::SELECTION_LIST_Y;
    let border_y = list_y + sm::SELECTION_LIST_ROW_HEIGHT - 1;

    assert_eq!(Some(colors.border), pixel_at(&canvas, list_x, border_y));
    assert_eq!(
        Some(colors.surface),
        pixel_at(
            &canvas,
            list_x + LIST_FILL_SAMPLE_X_OFFSET,
            list_y + LIST_FILL_SAMPLE_Y_OFFSET
        )
    );
}

fn page_state() -> StorybookWindowState {
    StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    }
}

#[path = "visual_interaction_selection_list_tests/list_selection_assert.rs"]
mod list_selection_assert;
