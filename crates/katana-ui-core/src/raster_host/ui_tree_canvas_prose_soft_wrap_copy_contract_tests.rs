use crate::raster_host::ui_tree_canvas_text_line_width::preserves_whitespace;

use crate::raster_host::ui_tree_canvas_types::CanvasBlitRequest;

use crate::raster_host::{Canvas, UiTreeCanvasRenderer, UiTreeRenderArea};

use katana_ui_core::atom::Text;

use katana_ui_core::render_model::{UiNode, UiTextSpan, UiTextSpanStyle, UiTextWrapMode};

use katana_ui_core::text_selection::UiTextSelectionRange;

use katana_ui_core::theme::ThemeSnapshot;

const COPY_AREA_HEIGHT: usize = 1_200;

const BLIT_COPY_WIDTH: usize = 120;

#[test]
fn prose_copy_preserves_explicit_newlines() {
    let node: UiNode = Text::new("alpha\nbeta")
        .text_role("markdown-paragraph")
        .wrap(UiTextWrapMode::Wrap)
        .into();
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let width = 120;
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width,
        height: COPY_AREA_HEIGHT,
        scroll_y: 0.0,
    };
    let mut canvas = Canvas::new(width, area.height, 0);

    renderer.render(&mut canvas, &node, area);

    assert_eq!(
        Some("alpha\nbeta".to_owned()),
        canvas.copy_text_in_selection(Some((0, 0)), Some((width, area.height)))
    );
}

#[test]
fn prose_copy_preserves_same_span_space_before_explicit_newline() {
    let node: UiNode = Text::new("alpha \nbeta")
        .text_role("markdown-paragraph")
        .wrap(UiTextWrapMode::Wrap)
        .into();
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let width = 120;
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width,
        height: COPY_AREA_HEIGHT,
        scroll_y: 0.0,
    };
    let mut canvas = Canvas::new(width, area.height, 0);

    renderer.render(&mut canvas, &node, area);

    assert_eq!(
        Some("alpha \nbeta".to_owned()),
        canvas.copy_text_in_selection(Some((0, 0)), Some((width, area.height)))
    );
}

#[test]
fn scaled_blit_preserves_soft_wrap_copy_whitespace() {
    assert_soft_wrap_copy_after_blit(2.0);
}

fn assert_copy_after_blit(root: &UiNode, width: usize, scale_factor: f32, expected: &str) {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width,
        height: COPY_AREA_HEIGHT,
        scroll_y: 0.0,
    };
    let mut source = Canvas::new(area.width, area.height, 0);
    renderer.render(&mut source, root, area);

    let mut target = Canvas::new_scaled(area.width, area.height, scale_factor, 0);
    target.blit_canvas(
        &source,
        CanvasBlitRequest {
            dest_x: 0,
            dest_y: 0,
            width: area.width,
            height: area.height,
            source_y: 0,
        },
    );

    assert_eq!(
        Some(expected.to_owned()),
        target.copy_text_in_selection(Some((0, 0)), Some((area.width, area.height))),
        "blit at scale {scale_factor} must preserve source whitespace across visual lines"
    );
}

#[path = "ui_tree_canvas_prose_soft_wrap_copy_contract_tests/prose_copy_preserves.rs"]
mod prose_copy_preserves;
use prose_copy_preserves::assert_soft_wrap_copy_after_blit;
