use super::*;
use crate::raster_host::TextRenderer;
use katana_ui_core::facade::UiCoreFacade;
use katana_ui_core::render_model::{UiCursor, UiNodeKind};
use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn link_span_without_a_matching_host_action_does_not_create_a_hit() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let renderer = TextRenderer::load(&facade, "body");
    let node = UiNode::new(UiNodeKind::Text, "link");
    let metrics = UiTreeTextMetrics::for_node(&node);
    let span = UiTextSpan {
        text: "link".to_owned(),
        style: Default::default(),
        link_target: "https://example.test/unplanned".to_owned(),
    };
    let context = LinkHitContext {
        source_actions: &[],
        renderers: SpanTextRenderers::new(&renderer, &renderer),
        metrics,
        preserve_whitespace: false,
        cursor: UiCursor::Pointer,
        line_y: 0,
        line_height: 20,
        height: 20,
    };
    let mut hits = Vec::new();

    push_link_hit(context, &mut hits, &span, None, 0, None);

    assert!(
        hits.is_empty(),
        "an unplanned link must not be externally actionable"
    );
}
