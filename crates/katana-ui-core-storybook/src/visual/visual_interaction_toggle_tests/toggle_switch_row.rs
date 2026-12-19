use super::*;

#[test]
fn toggle_exposes_leaf_presets_options_and_checked_contract() {
    let presets = StoryPresetLabels::for_page(PAGE);
    let options = storybook_ui_option_contract::options_for_page(PAGE);
    let rows = storybook_ui_option_contract::settings_rows_for(PAGE);
    let spec = StorybookInteractionSpec::for_page(PAGE);

    assert!(presets.len() >= REQUIRED_PRESET_COUNT);
    assert!(options.len() >= REQUIRED_OPTION_COUNT);
    assert_eq!(options.len(), rows.len());
    assert_eq!("toggle_change", spec.action);
    assert_eq!("toggle_changed", spec.event);
    assert_eq!("checked", spec.option);
    assert_eq!("true", spec.after);
    assert_eq!("checked=true", spec.state);
}

#[test]
fn toggle_presets_render_distinct_switch_and_row_bodies() {
    let off = StorybookVisual.render_preset(DARK_THEME, PAGE, OFF_PRESET, 0);
    let on = StorybookVisual.render_preset(DARK_THEME, PAGE, ON_PRESET, 0);
    let disabled = StorybookVisual.render_preset(DARK_THEME, PAGE, DISABLED_PRESET, 0);
    let themed = StorybookVisual.render_preset(DARK_THEME, PAGE, THEME_PRESET, 0);
    let row = super::super::dedicated_dod_atom_buttons::toggle_row_rect_for_test();

    assert!(component_body_pixel_diff(PAGE, &off, &on) > BODY_DIFF_THRESHOLD);
    assert!(rect_pixel_diff(row, &off, &disabled) > BODY_DIFF_THRESHOLD);
    assert!(rect_pixel_diff(row, &disabled, &themed) > BODY_DIFF_THRESHOLD);
}

#[test]
fn toggle_setting_option_updates_switch_state() {
    assert_settings_page_changes_body(PAGE);
}

#[test]
fn toggle_preview_action_updates_switch_state() {
    assert_clicked_page_changes_body(PAGE);
}

#[test]
fn toggle_preview_action_rect_matches_rendered_row_body() {
    assert_eq!(
        super::super::dedicated_dod_atom_buttons::toggle_row_rect_for_test(),
        preview_detail::component_action_hit_rect(PAGE)
    );
}

#[test]
fn toggle_runtime_label_does_not_overlap_switch() {
    let mut state = super::super::window_interaction::StorybookWindowState {
        selected_page: PAGE,
        ..super::super::window_interaction::StorybookWindowState::default()
    };
    let rect = preview_detail::component_action_hit_rect(PAGE);

    assert!(super::super::window_interaction::apply_click(
        &mut state,
        rect.x + 1,
        rect.y + 1
    ));
    let rendered = super::super::render::render_storybook_canvas_with_screen_state(
        DARK_THEME,
        PAGE,
        state.preset_index,
        state.screen_state,
    );

    assert!(
        rendered
            .text_runs()
            .iter()
            .all(|run| !run.text().starts_with("clicked ")),
        "toggle owns its inline state surface; Storybook runtime clicked label must not overlap the switch"
    );
}

#[test]
fn toggle_hover_uses_checkbox_style_row_border() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let row = super::super::dedicated_dod_atom_buttons::toggle_row_rect_for_test();
    let colors = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());

    assert!(apply_hover_at(&mut state, row.x + 1, row.y + 1));
    let rendered = super::super::render::render_storybook_canvas_with_screen_state(
        DARK_THEME,
        PAGE,
        state.preset_index,
        state.screen_state,
    );

    assert!(
        count_color_in_rect(&rendered, row, colors.hover_border) > 0,
        "toggle hover must use the same hover_border token as checkbox rows"
    );
    assert_ne!(
        Some(colors.hover_border),
        pixel_at(
            &rendered,
            row.x + ROUNDED_CORNER_SAMPLE_OFFSET,
            row.y + ROUNDED_CORNER_SAMPLE_OFFSET,
        ),
        "toggle row hover chrome must keep the rounded checkbox-style corner"
    );
}

#[test]
fn toggle_preview_does_not_render_storybook_status_boxes_inside_component() {
    let rendered = StorybookVisual.render_preset(DARK_THEME, PAGE, OFF_PRESET, 0);

    for label in ["toggle_change", "toggle_changed", "checked=false"] {
        assert!(
            rendered.text_runs().iter().all(|run| run.text() != label),
            "toggle component preview must not render Storybook action/status box label {label}"
        );
    }
}

pub(super) fn count_color_in_rect(
    canvas: &super::super::Canvas,
    rect: super::super::layout_metrics::LayoutRect,
    color: u32,
) -> usize {
    let mut count = 0;
    for y in rect.y..rect.bottom() {
        for x in rect.x..rect.right() {
            if pixel_at(canvas, x, y) == Some(color) {
                count += 1;
            }
        }
    }
    count
}

#[test]
fn toggle_light_and_dark_rows_use_theme_tokens() {
    assert_row_tokens(DARK_THEME, ThemeSnapshot::dark());
    assert_row_tokens(LIGHT_THEME, ThemeSnapshot::light());
}
