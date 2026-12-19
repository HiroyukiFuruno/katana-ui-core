use super::*;

#[test]
fn icon_text_button_presets_render_distinct_icon_text_button_bodies() {
    assert_button_family_presets_render_distinct(ICON_TEXT_BUTTON_PAGE);
}

#[test]
fn clicked_button_updates_visible_button_body() {
    let before = StorybookVisual.render_preset(DARK_THEME, BUTTON_PAGE, DEFAULT_PRESET, 0);
    let after = StorybookVisual.render_clicked_preset_with_scrollbar(
        DARK_THEME,
        BUTTON_PAGE,
        DEFAULT_PRESET,
        0,
        true,
    );
    let rect = preview_detail::button_action_hit_rect(BUTTON_PAGE);

    assert!(rect.width >= MIN_BUTTON_WIDTH);
    assert!(rect.height >= MIN_BUTTON_HEIGHT);
    assert_eq!(
        Some(BUTTON_PRESSED_FILL),
        pixel_at(
            &after,
            rect.x + BUTTON_FILL_PROBE_OFFSET,
            rect.y + BUTTON_FILL_PROBE_OFFSET
        )
    );
    assert!(
        component_body_pixel_diff(BUTTON_PAGE, &before, &after) > COMPONENT_BODY_DIFF_THRESHOLD
    );
}

#[test]
fn button_text_button_and_svg_button_have_distinct_material_shapes() {
    let button = StorybookVisual.render_preset(DARK_THEME, BUTTON_PAGE, DEFAULT_PRESET, 0);
    let text_button =
        StorybookVisual.render_preset(DARK_THEME, TEXT_BUTTON_PAGE, DEFAULT_PRESET, 0);
    let svg_button = StorybookVisual.render_preset(DARK_THEME, SVG_BUTTON_PAGE, DEFAULT_PRESET, 0);
    let button_rect = preview_detail::button_action_hit_rect(BUTTON_PAGE);
    let text_rect = preview_detail::button_action_hit_rect(TEXT_BUTTON_PAGE);
    let svg_rect = preview_detail::button_action_hit_rect(SVG_BUTTON_PAGE);

    assert!(button_rect.width > svg_rect.width);
    assert!(text_rect.width > svg_rect.width);
    assert!(
        rect_pixel_diff(button_rect, &button, &text_button) > COMPONENT_BODY_DIFF_THRESHOLD,
        "contained button and text button must not share the same surface"
    );
    assert!(
        rect_non_background_pixels(svg_rect, &svg_button, palette::DEFAULT_BACKGROUND)
            < rect_non_background_pixels(button_rect, &button, palette::DEFAULT_BACKGROUND),
        "svg button must stay icon-only instead of rendering a text-button sized body"
    );
}

#[test]
fn button_status_rows_use_compact_labels_that_fit() {
    let pressed = button_status_scenario("button_press", "button_clicked", "pressed=true");
    let option_changed =
        button_status_scenario("button_option_apply", "button_option_changed", "label=ja");

    assert!(super::super::dedicated_dod_atom_button_live_status::status_rows_fit_for_test(pressed));
    assert!(
        super::super::dedicated_dod_atom_button_live_status::status_rows_fit_for_test(
            option_changed
        )
    );
    assert!(
        super::super::dedicated_dod_atom_button_live_status::status_rows_have_frame_padding_for_test()
    );
    assert!(
        super::super::dedicated_dod_atom_button_live_status::status_rows_start_x_for_test()
            >= BUTTON_MAX_CONFIGURED_RIGHT + BUTTON_STATUS_GAP
    );
}

#[test]
fn button_layout_presets_change_button_body_size() {
    let modern = preview_detail::button_action_hit_rect(BUTTON_PAGE);
    let classic = StorybookVisual.render_preset(DARK_THEME, BUTTON_PAGE, INTERACTIVE_PRESET, 0);
    let basic = StorybookVisual.render_preset(DARK_THEME, BUTTON_PAGE, EDGE_PRESET, 0);

    assert!(modern.width >= MIN_BUTTON_WIDTH);
    assert!(
        component_body_pixel_diff(BUTTON_PAGE, &classic, &basic) > COMPONENT_BODY_DIFF_THRESHOLD
    );
}

pub(super) fn button_status_scenario(
    last_action: &'static str,
    last_event: &'static str,
    state_label: &'static str,
) -> ScenarioContext<'static> {
    let screen_state = Box::leak(Box::new(super::super::screen_state::StorybookScreenState {
        last_action,
        last_event,
        state_label,
        button_options: StorybookButtonOptions::default(),
        ..Default::default()
    }));
    ScenarioContext {
        selected_page: BUTTON_PAGE,
        selected_instance_id: crate::visual::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index: DEFAULT_PRESET,
        preset_tab_scroll_x: 0,
        tree_expansion: Default::default(),
        scrollbar_visible: true,
        panel_scroll: Default::default(),
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
        screen_state,
    }
}
