use super::layout_metrics::LayoutRect;

use super::visual_interaction_test_support::{pixel_at, rect_pixel_diff};

use super::window_interaction::{StorybookWindowState, TextInputKey, apply_click};

use super::{Canvas, palette, preview_detail, render, window_interaction};

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::theme::ThemeSnapshot;

const PAGE: &str = "text-input";

const CARET_HIDDEN_FRAME: usize = 30;

const RUNTIME_MARKER_HEIGHT: usize = 4;

const LABEL_SIZE: f32 = 10.0;

const CHIP_TEST_WIDTH: usize = 68;

const CHIP_TEST_HEIGHT: usize = 18;

const CHIP_TEST_MIN_PADDING: usize = 2;

const FIELD_BORDER_WIDTH: usize = 1;

const FIELD_INNER_LEFT_MARGIN: usize = 2;

const TRAILING_BUTTON_LABELS: [&str; 3] = [".*", "ab", "Aa"];

#[test]
fn text_input_empty_caret_uses_two_px_inner_left_margin() {
    let origin = preview_detail::component_action_hit_rect(PAGE);
    let field = super::dedicated_dod_form_input_live::search_field_rect(origin.x, origin.y);
    let text_x = super::dedicated_dod_form_input_live::text_input_text_x(origin.x, false);
    let clip_width =
        super::dedicated_dod_form_input_live::text_input_text_clip_width(false, false, false);
    let caret = super::dedicated_dod_form_input_live::text_input_caret_rect_with_layout_for_test(
        text_x, origin.y, clip_width, 0,
    );

    assert_eq!(
        field.x + FIELD_BORDER_WIDTH + FIELD_INNER_LEFT_MARGIN,
        caret.x
    );
}

#[test]
fn text_input_leading_icon_is_vertically_centered_with_text_field() {
    let origin = preview_detail::component_action_hit_rect(PAGE);
    let field = super::dedicated_dod_form_input_live::search_field_rect(origin.x, origin.y);
    let icon = super::dedicated_dod_form_input_live::text_input_search_icon_visual_rect_for_test(
        origin.x, origin.y,
    );

    assert!(
        center_y_twice(field).abs_diff(center_y_twice(icon)) <= 1,
        "icon center must align with text field center"
    );
}

#[test]
fn text_input_chip_labels_keep_inner_vertical_padding() {
    let facade = UiCoreFacade::default();
    let text = super::text::TextRenderer::load(&facade, "body");
    let palette = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());
    let rect = super::dedicated_dod_common::Rect::new(4, 4, CHIP_TEST_WIDTH, CHIP_TEST_HEIGHT);
    let mut canvas = Canvas::new(96, 40, palette.surface);

    super::dedicated_dod_common::chip(&mut canvas, &text, &palette, rect, "IME", palette.accent);

    let (top, bottom) = non_chip_fill_bounds(&canvas, rect, palette.accent, palette.border);
    assert!(top <= bottom);
    assert!(top >= rect.y + CHIP_TEST_MIN_PADDING);
    assert!(bottom + CHIP_TEST_MIN_PADDING <= rect.y + rect.height);
}

#[test]
fn text_input_trailing_icon_button_labels_use_centered_text_box_layout() {
    let facade = UiCoreFacade::default();
    let text = super::text::TextRenderer::load(&facade, "body");
    let origin = preview_detail::component_action_hit_rect(PAGE);

    for (rect, label) in
        super::dedicated_dod_form_input_live::text_input_trailing_icon_button_rects(
            origin.x, origin.y,
        )
        .into_iter()
        .zip(TRAILING_BUTTON_LABELS)
    {
        let size = super::dedicated_dod_metrics::FONT_8;
        let origin = text.origin_in_box_for_test(
            label,
            super::text::TextBox::centered(rect.x, rect.y, rect.width, rect.height),
            size,
        );

        assert_eq!(
            rect.x + rect.width.saturating_sub(text.measure_width(label, size)) / 2,
            origin.x,
            "horizontal centering must be computed from the button rect and measured label width"
        );
        assert_eq!(
            rect.y, origin.y,
            "vertical centering must use the button rect as the text line box"
        );
    }
}

fn center_y_twice(rect: LayoutRect) -> usize {
    rect.y * 2 + rect.height
}

fn non_chip_fill_bounds(
    canvas: &Canvas,
    rect: super::dedicated_dod_common::Rect,
    fill: u32,
    border: u32,
) -> (usize, usize) {
    let mut top = rect.y + rect.height;
    let mut bottom = rect.y;
    for y in rect.y + 1..rect.y + rect.height - 1 {
        for x in rect.x + 1..rect.x + rect.width - 1 {
            let pixel = canvas.pixels()[y * canvas.width() + x];
            if pixel != fill && pixel != border {
                top = top.min(y);
                bottom = bottom.max(y);
            }
        }
    }
    (top, bottom)
}

#[path = "visual_interaction_text_input_layout_tests/input_text_field.rs"]
mod input_text_field;
