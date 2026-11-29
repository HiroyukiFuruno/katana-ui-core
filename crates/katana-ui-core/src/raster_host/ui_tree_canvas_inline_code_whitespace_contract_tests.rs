use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;
use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use crate::raster_host::{Canvas, UiTreeCanvasRenderer, UiTreeHostActionHit, UiTreeRenderArea};
use crate::render_model::{UiNode, UiTextSpan, UiTextSpanStyle};
use crate::text_raster::{PlatformTextFaceSelection, PlatformTextRasterConfig};
use crate::theme::ThemeSnapshot;
use crate::{atom::Text, raster_host::text::RichTextStyle};

const AREA_WIDTH: usize = 480;
const AREA_HEIGHT: usize = 128;
const LINK_TARGET: &str = "https://example.test/inline-code";
const CODE_WITH_EDGE_SPACES: &str = " code ";
const VISIBLE_CODE: &str = "code";

#[test]
fn inline_code_link_excludes_both_edge_spaces_from_its_public_hit_rect() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = whitespace_renderer(theme);
    let root = whitespace_link_node();
    let area = render_area();
    let (visible_width, full_width) = code_widths(&renderer, &root, palette.link);
    let hit = inline_code_link_hit(&renderer, &root, area);
    let mut canvas = Canvas::new(AREA_WIDTH, AREA_HEIGHT, palette.background);

    renderer.render(&mut canvas, &root, area);

    assert_hit_excludes_edge_spaces(&hit, visible_width, full_width);
    assert_hit_contains_rendered_code(&canvas, &hit, palette.background);
}

fn whitespace_renderer(theme: ThemeSnapshot) -> UiTreeCanvasRenderer {
    UiTreeCanvasRenderer::new(theme).with_code_text_raster_config(
        PlatformTextRasterConfig::default(),
        PlatformTextFaceSelection::CandidateChain,
    )
}

fn whitespace_link_node() -> UiNode {
    Text::new(CODE_WITH_EDGE_SPACES)
        .text_role("body")
        .text_spans(vec![UiTextSpan {
            text: CODE_WITH_EDGE_SPACES.to_owned(),
            style: UiTextSpanStyle {
                inline_code: true,
                ..UiTextSpanStyle::default()
            },
            link_target: LINK_TARGET.to_owned(),
        }])
        .into()
}

const fn render_area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: AREA_WIDTH,
        height: AREA_HEIGHT,
        scroll_y: 0.0,
    }
}

fn code_widths(renderer: &UiTreeCanvasRenderer, root: &UiNode, color: u32) -> (usize, usize) {
    let metrics = UiTreeTextMetrics::for_node_with_typography(root, renderer.typography);
    let style = RichTextStyle::new(metrics.font_size, color).monospace(true);
    (
        renderer.code_text.measure_width_rich(VISIBLE_CODE, style),
        renderer
            .code_text
            .measure_width_rich(CODE_WITH_EDGE_SPACES, style),
    )
}

fn inline_code_link_hit(
    renderer: &UiTreeCanvasRenderer,
    root: &UiNode,
    area: UiTreeRenderArea,
) -> UiTreeHostActionHit {
    renderer
        .document_host_action_hit_rects(root, area)
        .into_iter()
        .find(|hit| hit.action.payload == LINK_TARGET)
        .expect("inline-code link hit")
}

fn assert_hit_excludes_edge_spaces(
    hit: &UiTreeHostActionHit,
    visible_width: usize,
    full_width: usize,
) {
    assert!(
        hit.rect.x > 0,
        "leading whitespace must be excluded from hit origin"
    );
    assert_eq!(visible_width, hit.rect.width);
    assert!(
        hit.rect.width < full_width,
        "trailing whitespace must be excluded from hit width"
    );
}

fn assert_hit_contains_rendered_code(canvas: &Canvas, hit: &UiTreeHostActionHit, background: u32) {
    assert!(
        (hit.rect.y..hit.rect.y.saturating_add(hit.rect.height)).any(|y| {
            (hit.rect.x..hit.rect.x.saturating_add(hit.rect.width)).any(|x| {
                x < canvas.width()
                    && y < canvas.height()
                    && canvas.pixels()[y * canvas.width() + x] != background
            })
        }),
        "the public hit rect must contain the rendered code glyphs"
    );
}
