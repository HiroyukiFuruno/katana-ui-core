use super::*;

#[test]
fn checkbox_presets_render_distinct_states_for_unchecked_checked_disabled() {
    let unchecked = StorybookVisual.render_preset(DARK_THEME, CHECKBOX_PAGE, DEFAULT_PRESET, 0);
    let checked = StorybookVisual.render_preset(DARK_THEME, CHECKBOX_PAGE, CHECKED_PRESET, 0);
    let disabled = StorybookVisual.render_preset(DARK_THEME, CHECKBOX_PAGE, DISABLED_PRESET, 0);

    assert!(
        component_body_pixel_diff(CHECKBOX_PAGE, &unchecked, &checked)
            > COMPONENT_BODY_DIFF_THRESHOLD
    );
    assert!(
        component_body_pixel_diff(CHECKBOX_PAGE, &unchecked, &disabled)
            > COMPONENT_BODY_DIFF_THRESHOLD
    );
}

#[test]
fn clicked_operable_pages_update_preview_body() {
    for page in [
        INPUT_PAGE,
        SEARCH_PAGE,
        SELECT_BOX_PAGE,
        SEGMENTED_PAGE,
        COLOR_SWATCH_PAGE,
        TOOLTIP_PAGE,
        POPOVER_PAGE,
        ACCORDION_PAGE,
        SPLIT_PANE_PAGE,
        MODAL_PAGE,
        MODAL_OVERLAY_PAGE,
        COLOR_PICKER_PAGE,
        CODE_DIFF_PAGE,
        BADGE_PAGE,
        KEY_CAP_PAGE,
        CARD_PAGE,
    ] {
        assert_clicked_page_changes_body(page);
    }
}

#[test]
fn primitive_presets_render_distinct_bodies() {
    for page in [
        THEME_PAGE,
        TEXT_PAGE,
        ICON_PAGE,
        DIVIDER_PAGE,
        SPACER_PAGE,
        INPUT_PAGE,
    ] {
        let first = StorybookVisual.render_preset(DARK_THEME, page, 0, 0);
        let second = StorybookVisual.render_preset(DARK_THEME, page, 1, 0);
        let third = StorybookVisual.render_preset(DARK_THEME, page, 2, 0);
        let fourth = StorybookVisual.render_preset(DARK_THEME, page, 3, 0);

        assert!(component_body_pixel_diff(page, &first, &second) > COMPONENT_BODY_DIFF_THRESHOLD);
        assert!(component_body_pixel_diff(page, &second, &third) > COMPONENT_BODY_DIFF_THRESHOLD);
        assert!(component_body_pixel_diff(page, &third, &fourth) > COMPONENT_BODY_DIFF_THRESHOLD);
    }
}

#[test]
fn tree_view_preview_has_independent_vertical_scroll_thumb() {
    let before = StorybookVisual.render_preset(DARK_THEME, TREE_VIEW_PAGE, DEFAULT_PRESET, 0);
    let after = StorybookVisual.render_preset(DARK_THEME, TREE_VIEW_PAGE, EDGE_PRESET, 0);
    let rect = preview_detail::component_action_hit_rect(TREE_VIEW_PAGE);
    let thumb_x = rect.x + TREE_SCROLL_TRACK_X_OFFSET;
    let thumb_y = rect.y + TREE_SCROLL_TRACK_Y_OFFSET + TREE_SCROLL_THUMB_EDGE_OFFSET;

    assert_eq!(
        Some(palette::VisualPalette::from_theme(&ThemeSnapshot::dark()).accent),
        pixel_at(&after, thumb_x, thumb_y)
    );
    assert!(
        component_body_pixel_diff(TREE_VIEW_PAGE, &before, &after) > COMPONENT_BODY_DIFF_THRESHOLD
    );
}
