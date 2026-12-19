use super::super::underline_y_offset;

use super::*;

use crate::test_assert::KucTestExpect;

#[path = "ui_tree_canvas_text_lines_decoration_assertions.rs"]
mod decoration_assertions;

use decoration_assertions::assert_html_right_link_bounds;

#[test]
fn html_link_underline_uses_aligned_text_bounds() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let renderer = TextRenderer::load(&facade, "body");
    let node = html_right_link_node();
    let metrics = UiTreeTextMetrics::for_node(&node);
    let mut canvas = Canvas::new(360, 96, TEST_BACKGROUND);
    let area = UiTreeRenderArea {
        x: 24,
        y: 0,
        width: 300,
        height: 96,
        scroll_y: 0.0,
    };

    let palette = crate::visual::ui_tree_canvas_palette::UiTreeCanvasPalette::from_theme(
        &ThemeSnapshot::dark(),
    );

    UiTreeTextLines::draw_spans(
        &mut canvas,
        UiTreeTextLineContext {
            renderer: &renderer,
            code_renderer: &renderer,
            node: &node,
            area,
            palette,
            metrics,
        },
        area.x,
        20,
    );

    let underline_y = 20 + underline_y_offset(metrics, &node);
    let (min_x, max_x) = row_color_bounds(&canvas, underline_y, palette.link).kuc_unwrap();
    let renderers = SpanTextRenderers::new(&renderer, &renderer);
    let span_width = span_part_width(renderers, &node.props().text.spans[0], metrics, false);
    assert_html_right_link_bounds(
        &canvas,
        underline_y,
        palette.link,
        area,
        span_width,
        min_x,
        max_x,
        metrics,
        &node,
    );
}

#[test]
fn html_link_underline_uses_visible_text_bounds() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let renderer = TextRenderer::load(&facade, "body");
    let node = html_padded_link_node();
    let metrics = UiTreeTextMetrics::for_node(&node);
    let mut canvas = Canvas::new(420, 96, TEST_BACKGROUND);
    let area = UiTreeRenderArea {
        x: 24,
        y: 0,
        width: 360,
        height: 96,
        scroll_y: 0.0,
    };

    let palette = crate::visual::ui_tree_canvas_palette::UiTreeCanvasPalette::from_theme(
        &ThemeSnapshot::dark(),
    );

    UiTreeTextLines::draw_spans(
        &mut canvas,
        UiTreeTextLineContext {
            renderer: &renderer,
            code_renderer: &renderer,
            node: &node,
            area,
            palette,
            metrics,
        },
        area.x,
        20,
    );

    let underline_y = 20 + underline_y_offset(metrics, &node);
    let (min_x, max_x) = row_color_bounds(&canvas, underline_y, palette.link).kuc_unwrap();
    let renderers = SpanTextRenderers::new(&renderer, &renderer);
    let span = &node.props().text.spans[0];
    let (visible_x, visible_width) = span_visible_part_bounds(renderers, span, metrics, false);
    let painted_width = max_x - min_x + 1;

    assert_eq!(
        area.x + visible_x,
        min_x,
        "HTML link underline should start at the visible text origin"
    );
    assert!(
        painted_width <= visible_width + 2,
        "HTML link underline must trim trailing whitespace like KatanA RichText links: painted={painted_width} visible={visible_width}"
    );
}

#[test]
fn link_span_uses_theme_link_token() {
    let mut theme = ThemeSnapshot::dark();
    theme.colors.push(ColorToken {
        name: "link".to_string(),
        rgba: [88, 166, 255, 255],
    });
    let palette = crate::visual::ui_tree_canvas_palette::UiTreeCanvasPalette::from_theme(&theme);
    let span = UiTextSpan {
        text: "Link".to_string(),
        style: UiTextSpanStyle::default(),
        link_target: "https://example.com".to_string(),
    };

    assert_eq!(0x58a6ff, span_color(&span, palette));
}

#[path = "ui_tree_canvas_text_lines_decoration_tests/text_underline_draws.rs"]
mod text_underline_draws;
