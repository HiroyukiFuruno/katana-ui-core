use super::*;

#[test]
fn checkbox_control_and_row_meet_modern_hit_target_size() {
    let rect = preview_detail::component_action_hit_rect(PAGE);
    let row =
        super::super::dedicated_dod_form_binary_choice_live::checkbox_row_rect(0, rect.x, rect.y);
    let mark =
        super::super::dedicated_dod_form_binary_choice_live::checkbox_mark_rect(0, rect.x, rect.y);
    let label =
        super::super::dedicated_dod_form_binary_choice_live::checkbox_label_rect(0, rect.x, rect.y);
    let read = super::super::dedicated_dod_form_binary_choice_live::checkbox_state_read_button_rect(
        rect.x, rect.y,
    );
    let status = super::super::dedicated_dod_form_binary_choice_live::checkbox_state_row_rect(
        rect.x, rect.y,
    );

    assert!(
        mark.width >= MIN_CHECKBOX_MARK_SIZE,
        "checkbox mark width must be at least {MIN_CHECKBOX_MARK_SIZE}: actual={}",
        mark.width
    );
    assert!(
        mark.height >= MIN_CHECKBOX_MARK_SIZE,
        "checkbox mark height must be at least {MIN_CHECKBOX_MARK_SIZE}: actual={}",
        mark.height
    );
    assert!(row.height >= MIN_CHECKBOX_ROW_HEIGHT);
    assert!(row.width >= MIN_CHECKBOX_ROW_WIDTH);
    assert!(
        label.x >= mark.right() + MIN_CHECKBOX_LABEL_GAP_AFTER_MARK,
        "checkbox label must not visually crowd the mark"
    );
    assert!(
        status.x >= row.right() + MIN_CHECKBOX_ROW_STATUS_GAP,
        "checkbox status column must not visually crowd the interactive row"
    );
    assert!(read.height >= MIN_CHECKBOX_CONTROL_HEIGHT);
    assert!(status.width >= MIN_CHECKBOX_STATUS_WIDTH);
}

#[test]
fn checkbox_light_and_dark_rows_use_theme_tokens() {
    assert_row_tokens(DARK_THEME, ThemeSnapshot::dark());
    assert_row_tokens(LIGHT_THEME, ThemeSnapshot::light());
}

#[test]
fn checkbox_rows_do_not_overlap_action_controls() {
    let rect = preview_detail::component_action_hit_rect(PAGE);
    let second_row =
        super::super::dedicated_dod_form_binary_choice_live::checkbox_row_rect(1, rect.x, rect.y);
    let read = super::super::dedicated_dod_form_binary_choice_live::checkbox_state_read_button_rect(
        rect.x, rect.y,
    );
    let toggle = super::super::dedicated_dod_form_binary_choice_live::checkbox_toggle_button_rect(
        rect.x, rect.y,
    );
    let reset = super::super::dedicated_dod_form_binary_choice_live::checkbox_reset_button_rect(
        rect.x, rect.y,
    );

    assert!(!second_row.overlaps(read));
    assert!(!second_row.overlaps(toggle));
    assert!(!second_row.overlaps(reset));
}

pub(super) fn assert_row_tokens(theme_id: &str, theme: ThemeSnapshot) {
    let unchecked = StorybookVisual.render_preset(theme_id, PAGE, UNCHECKED_PRESET, 0);
    let checked = StorybookVisual.render_preset(theme_id, PAGE, CHECKED_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let rect = preview_detail::component_action_hit_rect(PAGE);
    let row =
        super::super::dedicated_dod_form_binary_choice_live::checkbox_row_rect(0, rect.x, rect.y);
    let mark =
        super::super::dedicated_dod_form_binary_choice_live::checkbox_mark_rect(0, rect.x, rect.y);

    assert_eq!(
        Some(colors.border),
        pixel_at(&unchecked, row.x + ROW_BORDER_SAMPLE_X_OFFSET, row.y)
    );
    assert_eq!(
        Some(colors.surface),
        pixel_at(
            &unchecked,
            row.x + ROW_FILL_SAMPLE_X_OFFSET,
            row.y + ROW_FILL_SAMPLE_Y_OFFSET
        )
    );
    assert_eq!(
        Some(colors.accent),
        pixel_at(
            &checked,
            mark.x + MARK_FILL_SAMPLE_X_OFFSET,
            mark.y + MARK_FILL_SAMPLE_Y_OFFSET
        )
    );
    assert_eq!(
        Some(CHECK_GLYPH_COLOR),
        pixel_at(
            &checked,
            mark.x + CHECK_GLYPH_SAMPLE_X_OFFSET,
            mark.y + CHECK_GLYPH_SAMPLE_Y_OFFSET
        )
    );
}
