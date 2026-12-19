use super::*;

#[test]
fn checkbox_exposes_leaf_presets_options_and_checked_contract() {
    let presets = StoryPresetLabels::for_page(PAGE);
    let options = storybook_ui_option_contract::options_for_page(PAGE);
    let rows = storybook_ui_option_contract::settings_rows_for(PAGE);
    let spec = StorybookInteractionSpec::for_page(PAGE);

    assert!(presets.len() >= REQUIRED_PRESET_COUNT);
    assert!(options.len() >= REQUIRED_OPTION_COUNT);
    assert_eq!(options.len(), rows.len());
    assert_eq!("checkbox_toggle", spec.action);
    assert_eq!("checked_changed", spec.event);
    assert_eq!("checked", spec.option);
    assert_eq!("true", spec.after);
    assert_eq!("before=false after=true", spec.state);
    assert!(options.iter().any(|option| option.setting == "checked"));
    assert!(
        !options
            .iter()
            .any(|option| option.setting == "theme.marker")
    );
}

#[test]
fn checkbox_presets_render_distinct_selection_bodies() {
    let unchecked = StorybookVisual.render_preset(DARK_THEME, PAGE, UNCHECKED_PRESET, 0);
    let checked = StorybookVisual.render_preset(DARK_THEME, PAGE, CHECKED_PRESET, 0);
    let disabled = StorybookVisual.render_preset(DARK_THEME, PAGE, DISABLED_PRESET, 0);
    let focused = StorybookVisual.render_preset(DARK_THEME, PAGE, FOCUS_PRESET, 0);

    assert!(component_body_pixel_diff(PAGE, &unchecked, &checked) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &checked, &disabled) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &checked, &focused) > BODY_DIFF_THRESHOLD);
}

#[test]
fn checkbox_setting_option_updates_selection_state() {
    assert_settings_page_changes_body(PAGE);
}

#[test]
fn checkbox_preview_action_updates_selection_state() {
    assert_clicked_page_changes_body(PAGE);
}

#[test]
fn checkbox_checked_mark_renders_as_diagonal_check_not_horizontal_dash() {
    let checked = StorybookVisual.render_preset(DARK_THEME, PAGE, CHECKED_PRESET, 0);
    let rect = preview_detail::component_action_hit_rect(PAGE);
    let mark =
        super::super::dedicated_dod_form_binary_choice_live::checkbox_mark_rect(0, rect.x, rect.y);
    let (min_x, max_x, min_y, max_y) = color_bounds_in_rect(&checked, mark, CHECK_GLYPH_COLOR)
        .kuc_expect("checked checkbox must render a check glyph");

    assert!(max_x.saturating_sub(min_x) >= 8);
    assert!(max_y.saturating_sub(min_y) >= 6);
    assert!(
        count_color_in_row(&checked, mark, min_y, CHECK_GLYPH_COLOR)
            < count_color_in_rect(&checked, mark, CHECK_GLYPH_COLOR),
        "check glyph must not collapse into a single horizontal dash"
    );
}

#[test]
fn checkbox_rows_controls_and_status_use_rounded_modern_chrome() {
    let unchecked = StorybookVisual.render_preset(DARK_THEME, PAGE, UNCHECKED_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());
    let rect = preview_detail::component_action_hit_rect(PAGE);
    let row =
        super::super::dedicated_dod_form_binary_choice_live::checkbox_row_rect(0, rect.x, rect.y);
    let read = super::super::dedicated_dod_form_binary_choice_live::checkbox_state_read_button_rect(
        rect.x, rect.y,
    );
    let status = super::super::dedicated_dod_form_binary_choice_live::checkbox_state_row_rect(
        rect.x, rect.y,
    );

    assert_rounded_surface(&unchecked, row, colors.surface);
    assert_rounded_surface(&unchecked, read, colors.surface);
    assert_rounded_surface(&unchecked, status, colors.panel);
}

pub(super) fn assert_rounded_surface(
    canvas: &super::super::Canvas,
    rect: super::super::layout_metrics::LayoutRect,
    fill: u32,
) {
    assert!(
        color_count_in_rect(canvas, rect) >= MIN_ROUNDED_CHROME_COLOR_COUNT,
        "rounded chrome must include anti-aliased edge colors instead of a flat rectangle"
    );
    assert_eq!(
        Some(fill),
        pixel_at(
            canvas,
            rect.x + MODERN_CHROME_CORNER_INSET,
            rect.y + MODERN_CHROME_CORNER_INSET
        )
    );
}

pub(super) fn color_count_in_rect(
    canvas: &super::super::Canvas,
    rect: super::super::layout_metrics::LayoutRect,
) -> usize {
    let mut colors = std::collections::BTreeSet::new();
    for y in rect.y..rect.bottom() {
        for x in rect.x..rect.right() {
            if let Some(color) = pixel_at(canvas, x, y) {
                colors.insert(color);
            }
        }
    }
    colors.len()
}

pub(super) fn color_bounds_in_rect(
    canvas: &super::super::Canvas,
    rect: super::super::layout_metrics::LayoutRect,
    color: u32,
) -> Option<(usize, usize, usize, usize)> {
    let mut min_x = usize::MAX;
    let mut max_x = 0;
    let mut min_y = usize::MAX;
    let mut max_y = 0;
    let mut found = false;
    for y in rect.y..rect.bottom() {
        for x in rect.x..rect.right() {
            if pixel_at(canvas, x, y) == Some(color) {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
                found = true;
            }
        }
    }
    found.then_some((min_x, max_x, min_y, max_y))
}

pub(super) fn count_color_in_row(
    canvas: &super::super::Canvas,
    rect: super::super::layout_metrics::LayoutRect,
    y: usize,
    color: u32,
) -> usize {
    (rect.x..rect.right())
        .filter(|x| pixel_at(canvas, *x, y) == Some(color))
        .count()
}

pub(super) fn count_color_in_rect(
    canvas: &super::super::Canvas,
    rect: super::super::layout_metrics::LayoutRect,
    color: u32,
) -> usize {
    (rect.y..rect.bottom())
        .flat_map(|y| (rect.x..rect.right()).map(move |x| (x, y)))
        .filter(|(x, y)| pixel_at(canvas, *x, *y) == Some(color))
        .count()
}
