use super::{SpanTextRenderers, span_rich_text_style, span_visible_part_bounds_with_edges};
use crate::raster_host::text::TextRenderer;
use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use katana_ui_core::facade::UiCoreFacade;
use katana_ui_core::render_model::{UiNode, UiNodeKind, UiTextSpan, UiTextSpanStyle};
use katana_ui_core::text_raster::{PlatformTextFaceSelection, PlatformTextRasterConfig};

#[test]
fn inline_code_and_monospace_spans_retain_their_raster_face_request() {
    let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "span"));
    let inline_code = UiTextSpan {
        text: "code".to_owned(),
        style: UiTextSpanStyle {
            inline_code: true,
            ..UiTextSpanStyle::default()
        },
        link_target: String::new(),
    };
    let monospace = UiTextSpan {
        text: "mono".to_owned(),
        style: UiTextSpanStyle {
            monospace: true,
            ..UiTextSpanStyle::default()
        },
        link_target: String::new(),
    };

    assert!(span_rich_text_style(&inline_code, metrics, 0).uses_monospace());
    assert!(span_rich_text_style(&monospace, metrics, 0).uses_monospace());
    assert!(!span_rich_text_style(&UiTextSpan::plain("plain"), metrics, 0).uses_monospace());
}

#[test]
fn span_renderers_report_an_independent_code_raster_config() {
    let facade = UiCoreFacade::default();
    let text = TextRenderer::load(&facade, "body");
    let code = TextRenderer::load(&facade, "code").with_raster_config(
        PlatformTextRasterConfig::default(),
        PlatformTextFaceSelection::System,
    );
    assert!(SpanTextRenderers::new(&text, &code).has_independent_code_raster_config());
    assert!(!SpanTextRenderers::new(&text, &text).has_independent_code_raster_config());
}

#[test]
fn visible_span_bounds_cover_whitespace_and_untrimmed_edges() {
    let facade = UiCoreFacade::default();
    let text = TextRenderer::load(&facade, "body");
    let code = TextRenderer::load(&facade, "code");
    let renderers = SpanTextRenderers::new(&text, &code);
    let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "span"));

    let whitespace = UiTextSpan::plain(" ");
    let (_, whitespace_width) =
        span_visible_part_bounds_with_edges(renderers, &whitespace, metrics, false, true, true);
    assert!(whitespace_width > 0);

    let word = UiTextSpan::plain("word");
    assert_eq!(
        span_visible_part_bounds_with_edges(renderers, &word, metrics, false, false, false).0,
        0
    );
}
