use super::{UiTreeTextLineContext, UiTreeTextLines};
use crate::raster_host::canvas::Canvas;
use crate::raster_host::text::TextRenderer;
use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;
use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use crate::raster_host::ui_tree_canvas_types::UiTreeRenderArea;
use katana_ui_core::atom::Text;
use katana_ui_core::facade::UiCoreFacade;
use katana_ui_core::render_model::{UiNode, UiTextSpan, UiTextSpanStyle};
use katana_ui_core::theme::ThemeSnapshot;

const WIDTH: usize = 160;
const HEIGHT: usize = 120;
const TEST_BACKGROUND: u32 = 0x151515;
const CURRENT_HIGHLIGHT_BACKGROUND: u32 = 0x654100;

#[test]
fn legacy_rich_text_keeps_fractional_origin_until_scaled_draw() {
    let (renderer, node, area, palette, metrics) = fractional_rich_text_context();
    let integer = render_fractional_rich_text(&renderer, &node, area, palette, metrics, 31.0);
    let fractional = render_fractional_rich_text(&renderer, &node, area, palette, metrics, 31.5);

    assert_eq!(first_glyph_row(&integer) + 1, first_glyph_row(&fractional));
}

fn fractional_rich_text_context() -> (
    TextRenderer,
    UiNode,
    UiTreeRenderArea,
    UiTreeCanvasPalette,
    UiTreeTextMetrics,
) {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let renderer = TextRenderer::load(&facade, "body");
    let node: UiNode = Text::new("Current")
        .text_role("body")
        .text_spans(vec![UiTextSpan {
            text: "Current".into(),
            style: UiTextSpanStyle {
                current_highlight: true,
                color_rgba: [255, 0, 0, 255],
                ..UiTextSpanStyle::default()
            },
            link_target: String::new(),
        }])
        .into();
    let metrics = UiTreeTextMetrics::for_node(&node);
    assert!(metrics.baseline_from_line_box_top.is_none());
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: WIDTH,
        height: HEIGHT,
        scroll_y: 0.0,
    };
    (renderer, node, area, palette, metrics)
}

fn render_fractional_rich_text(
    renderer: &TextRenderer,
    node: &UiNode,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
    metrics: UiTreeTextMetrics,
    y: f32,
) -> Canvas {
    let mut canvas = Canvas::new_scaled(WIDTH, HEIGHT, 2.0, TEST_BACKGROUND);
    UiTreeTextLines::draw_spans_at_logical_y(
        &mut canvas,
        UiTreeTextLineContext {
            renderer,
            code_renderer: renderer,
            node,
            area,
            palette,
            metrics,
        },
        0,
        y,
    );
    canvas
}

fn first_glyph_row(canvas: &Canvas) -> usize {
    (0..canvas.height())
        .find(|row| {
            (0..canvas.width()).any(|column| {
                let pixel = canvas.pixels()[row * canvas.width() + column];
                pixel != TEST_BACKGROUND && pixel != CURRENT_HIGHLIGHT_BACKGROUND
            })
        })
        .expect("rich text glyphs should be visible")
}
