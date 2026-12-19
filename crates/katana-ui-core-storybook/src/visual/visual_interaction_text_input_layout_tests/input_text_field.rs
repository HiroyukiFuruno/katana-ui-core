use super::*;

#[test]
fn text_input_focus_cursor_blinks_inside_field() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let origin = preview_detail::component_action_hit_rect(PAGE);
    let value_width = measured_body_width(state.screen_state.text_input_value());
    let caret = super::super::dedicated_dod_form_input_live::text_input_caret_rect_for_test(
        origin.x,
        origin.y,
        value_width,
    );
    let colors = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());

    let inactive = render_with_state(&state);
    assert_eq!(Some(colors.surface), pixel_at(&inactive, caret.x, caret.y));

    let field = text_input_field_rect();
    assert!(apply_click(&mut state, field.x + 1, field.y + 1));
    let active = render_with_state(&state);
    assert_eq!(Some(colors.accent), pixel_at(&active, caret.x, caret.y));

    assert!(
        state
            .screen_state
            .update_text_input_caret_visibility(CARET_HIDDEN_FRAME)
    );
    let hidden = render_with_state(&state);
    assert_eq!(Some(colors.surface), pixel_at(&hidden, caret.x, caret.y));
}

#[test]
fn text_input_caret_touches_measured_value_edge() {
    let origin = preview_detail::component_action_hit_rect(PAGE);
    let value_width = measured_body_width("abcdefb");
    let caret = super::super::dedicated_dod_form_input_live::text_input_caret_rect_for_test(
        origin.x,
        origin.y,
        value_width,
    );

    assert_eq!(
        origin.x + super::super::dedicated_dod_form_input_live::FIELD_TEXT_X + value_width,
        caret.x
    );
}

#[test]
fn text_input_default_origin_uses_two_px_field_padding() {
    let origin = preview_detail::component_action_hit_rect(PAGE);
    let field = super::super::dedicated_dod_form_input_live::search_field_rect(origin.x, origin.y);
    let text_x = super::super::dedicated_dod_form_input_live::text_input_text_x(origin.x, false);

    assert_eq!(
        field.x + FIELD_BORDER_WIDTH + FIELD_INNER_LEFT_MARGIN,
        text_x
    );
}

#[test]
fn text_input_reserved_icon_space_keeps_legacy_left_slot_width() {
    let origin = preview_detail::component_action_hit_rect(PAGE);
    let value_width = measured_body_width("search");
    let text_x = super::super::dedicated_dod_form_input_live::text_input_text_x(origin.x, true);
    let clip_width =
        super::super::dedicated_dod_form_input_live::text_input_text_clip_width(true, false, false);
    let caret =
        super::super::dedicated_dod_form_input_live::text_input_caret_rect_with_layout_for_test(
            text_x,
            origin.y,
            clip_width,
            value_width,
        );

    assert_eq!(
        origin.x + super::super::dedicated_dod_form_input_live::FIELD_TEXT_X_WITH_LEADING_SLOT,
        text_x
    );
    assert_eq!(text_x + value_width, caret.x);
}

#[test]
fn text_input_status_chips_and_runtime_marker_do_not_overlap() {
    let origin = preview_detail::component_action_hit_rect(PAGE);
    assert_status_rects_fit_without_overlap(origin);
    assert_runtime_marker_updates(origin);
}

fn assert_status_rects_fit_without_overlap(origin: LayoutRect) {
    let frame = LayoutRect::new(
        origin.x,
        origin.y,
        super::super::dedicated_dod_common::AREA_WIDTH,
        super::super::dedicated_dod_common::AREA_HEIGHT,
    );

    assert_eq!(
        super::super::dedicated_dod_common::AREA_HEIGHT,
        origin.height
    );
    for rect in
        super::super::dedicated_dod_form_input_live::text_input_status_rects(origin.x, origin.y)
    {
        assert!(rect_inside(rect, frame));
    }
    for rect in
        super::super::dedicated_dod_form_input_live::text_input_chip_rects(origin.x, origin.y)
    {
        assert!(rect_inside(rect, frame));
    }
    for status in
        super::super::dedicated_dod_form_input_live::text_input_status_rects(origin.x, origin.y)
    {
        for chip in
            super::super::dedicated_dod_form_input_live::text_input_chip_rects(origin.x, origin.y)
        {
            assert!(!status.overlaps(chip));
        }
    }
}

fn assert_runtime_marker_updates(origin: LayoutRect) {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let before = render_with_state(&state);
    let field = text_input_field_rect();
    assert!(apply_click(&mut state, field.x + 1, field.y + 1));
    assert!(window_interaction::apply_text_input_key(
        &mut state,
        TextInputKey::Character('x')
    ));
    let after = render_with_state(&state);
    let marker = LayoutRect::new(
        origin.x,
        origin.bottom() - RUNTIME_MARKER_HEIGHT,
        origin.width,
        1,
    );
    let outside = LayoutRect::new(origin.x, origin.bottom(), origin.width, 1);

    assert!(rect_pixel_diff(marker, &before, &after) > 0);
    assert_eq!(0, rect_pixel_diff(outside, &before, &after));
}

pub(super) fn render_with_state(state: &StorybookWindowState) -> super::super::Canvas {
    render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    )
}

pub(super) fn text_input_field_rect() -> LayoutRect {
    let rect = preview_detail::component_action_hit_rect(PAGE);
    super::super::dedicated_dod_form_input_live::search_field_rect(rect.x, rect.y)
}

pub(super) fn measured_body_width(value: &str) -> usize {
    let facade = UiCoreFacade::default();
    let text = super::super::text::TextRenderer::load(&facade, "body");
    text.measure_width(value, LABEL_SIZE)
}

pub(super) fn rect_inside(inner: LayoutRect, outer: LayoutRect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.right() <= outer.right()
        && inner.bottom() <= outer.bottom()
}
