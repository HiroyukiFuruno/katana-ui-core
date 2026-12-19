use super::*;

use crate::test_assert::KucTestExpect;

const RGB_MASK: u32 = 0x00ff_ffff;

#[test]
fn html_link_text_explicit_height_keeps_underline_clip_guard() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(320, 80, palette.background);
    let root = UiNode::new(UiNodeKind::Text, "Right aligned link")
        .text(UiTextProps {
            role: "html-right".to_string(),
            spans: vec![UiTextSpan {
                text: "Right aligned link".to_string(),
                style: UiTextSpanStyle::default(),
                link_target: "https://example.com/kdv".to_string(),
            }],
            ..UiTextProps::default()
        })
        .height(UiDimension::Px(23));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 320,
            height: 80,
            scroll_y: 0.0,
        },
    );

    assert!(
        foreground_pixels_in_rows(&canvas, palette, 0, 23) > 8,
        "link text should still render inside the explicit node bounds"
    );
    assert!(
        max_link_pixels_in_row(&canvas, palette, 18, 23) > 80,
        "HTML link underline must fit inside the explicit-height text node"
    );
}

fn max_link_pixels_in_row(
    canvas: &Canvas,
    palette: UiTreeCanvasPalette,
    start_y: usize,
    end_y: usize,
) -> usize {
    let link = palette.link & RGB_MASK;
    let width = canvas.width();
    (start_y..end_y.min(canvas.height()))
        .map(|y| {
            (0..canvas.width())
                .filter(|x| {
                    canvas.pixels()[y.saturating_mul(width).saturating_add(*x)] & RGB_MASK == link
                })
                .count()
        })
        .max()
        .unwrap_or(0)
}

#[path = "ui_tree_canvas_text_height_tests/node_text_explicit.rs"]
mod node_text_explicit;
