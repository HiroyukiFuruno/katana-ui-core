use super::*;

#[test]
fn settings_change_updates_passive_atom_preview_bodies() {
    for page in [
        THEME_PAGE,
        TEXT_PAGE,
        ICON_PAGE,
        DIVIDER_PAGE,
        SPACER_PAGE,
        LOADING_DOTS_PAGE,
        SPINNER_PAGE,
        PROGRESS_PAGE,
        KEY_CAP_PAGE,
    ] {
        assert_settings_page_changes_body(page);
    }
}

#[test]
fn clicked_toggle_updates_visible_row_and_switch_body() {
    let before = StorybookVisual.render_preset(DARK_THEME, TOGGLE_PAGE, DEFAULT_PRESET, 0);
    let after = StorybookVisual.render_clicked_preset_with_scrollbar(
        DARK_THEME,
        TOGGLE_PAGE,
        DEFAULT_PRESET,
        0,
        true,
    );
    let rect = preview_detail::component_action_hit_rect(TOGGLE_PAGE);
    let row_rect = super::super::dedicated_dod_atom_buttons::toggle_row_rect_for_test();
    let switch_rect = super::super::dedicated_dod_atom_buttons::toggle_switch_rect_for_test();

    assert_eq!(row_rect, rect);
    assert!(
        left_bright_pixel_count(switch_rect, &before)
            > right_bright_pixel_count(switch_rect, &before)
    );
    assert!(
        right_bright_pixel_count(switch_rect, &after)
            > left_bright_pixel_count(switch_rect, &after)
    );
    assert!(
        component_body_pixel_diff(TOGGLE_PAGE, &before, &after) > COMPONENT_BODY_DIFF_THRESHOLD
    );
}

#[test]
fn checkbox_and_radio_clicks_change_material_control_bodies() {
    for page in [CHECKBOX_PAGE, RADIO_PAGE] {
        assert_clicked_page_changes_body(page);
    }
}

#[test]
fn text_input_light_theme_uses_light_field_background() -> Result<(), String> {
    let canvas = StorybookVisual.render_preset("light", INPUT_PAGE, 3, 0);
    let rect = preview_detail::component_action_hit_rect(INPUT_PAGE);
    let field = super::super::dedicated_dod_form_input_live::search_field_rect(rect.x, rect.y);
    let sample = require_some(
        pixel_at(
            &canvas,
            field.x + field.width / 2,
            field.y + field.height / 2,
        ),
        "input field sample pixel",
    )?;

    assert!(luminance(sample) > BRIGHT_PIXEL_THRESHOLD);
    Ok(())
}

#[test]
fn theme_tokens_light_theme_uses_light_background_token() -> Result<(), String> {
    let canvas = StorybookVisual.render_preset("light", THEME_PAGE, DEFAULT_PRESET, 0);
    let rect = preview_detail::component_action_hit_rect(THEME_PAGE);
    let sample = require_some(
        pixel_at(
            &canvas,
            rect.x + THEME_BACKGROUND_SAMPLE_X_OFFSET,
            rect.y + THEME_BACKGROUND_SAMPLE_Y_OFFSET,
        ),
        "theme token background sample pixel",
    )?;

    assert!(luminance(sample) > BRIGHT_PIXEL_THRESHOLD);
    Ok(())
}

#[test]
fn text_and_icon_light_theme_use_light_preview_surface_token() -> Result<(), String> {
    for page in [TEXT_PAGE, ICON_PAGE, DIVIDER_PAGE, SPACER_PAGE] {
        let canvas = StorybookVisual.render_preset("light", page, DEFAULT_PRESET, 0);
        let rect = preview_detail::component_action_hit_rect(page);
        let sample = require_some(
            pixel_at(
                &canvas,
                rect.x + TEXT_SURFACE_SAMPLE_X_OFFSET,
                rect.y + TEXT_SURFACE_SAMPLE_Y_OFFSET,
            ),
            "preview surface sample pixel",
        )?;

        assert!(luminance(sample) > BRIGHT_PIXEL_THRESHOLD);
    }
    Ok(())
}

pub(super) fn left_bright_pixel_count(
    rect: super::super::layout_metrics::LayoutRect,
    canvas: &super::super::Canvas,
) -> usize {
    bright_pixel_count(rect.x, rect.y, rect.width / 2, rect.height, canvas)
}

pub(super) fn right_bright_pixel_count(
    rect: super::super::layout_metrics::LayoutRect,
    canvas: &super::super::Canvas,
) -> usize {
    bright_pixel_count(
        rect.x + rect.width / 2,
        rect.y,
        rect.width / 2,
        rect.height,
        canvas,
    )
}

pub(super) fn bright_pixel_count(
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    canvas: &super::super::Canvas,
) -> usize {
    let mut count = 0;
    for current_y in y..y + height {
        for current_x in x..x + width {
            let index = current_y * canvas.width() + current_x;
            if luminance(canvas.pixels()[index]) > BRIGHT_PIXEL_THRESHOLD {
                count += 1;
            }
        }
    }
    count
}

pub(super) fn luminance(color: u32) -> u32 {
    let red = (color >> RED_SHIFT) & CHANNEL_MASK;
    let green = (color >> GREEN_SHIFT) & CHANNEL_MASK;
    let blue = (color >> BLUE_SHIFT) & CHANNEL_MASK;
    (red * LUMINANCE_RED_WEIGHT + green * LUMINANCE_GREEN_WEIGHT + blue * LUMINANCE_BLUE_WEIGHT)
        / LUMINANCE_SCALE
}
