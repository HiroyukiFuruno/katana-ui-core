#![cfg(feature = "raster-host")]

use katana_ui_core::raster_host::{Canvas, UiTreeCanvasRenderer, UiTreeRenderArea};

use katana_ui_core::render_model::{
    UiNode, UiNodeKind, UiScrollAreaProps, UiTextProps, UiTextSpan, UiTextSpanStyle, UiTextWrapMode,
};

use katana_ui_core::text_raster::{PlatformTextFaceSelection, PlatformTextRasterConfig};

use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn mixed_bidi_link_keeps_internal_fragment_whitespace_clickable() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark())
        .with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);
    let link_target = "https://example.test/mixed";
    let node = UiNode::new(UiNodeKind::Text, "").text(UiTextProps {
        spans: vec![
            UiTextSpan {
                text: "abc אבג def".into(),
                style: UiTextSpanStyle::default(),
                link_target: link_target.into(),
            },
            styled_span("CODE", true),
        ],
        ..UiTextProps::default()
    });
    let single_line_area = UiTreeRenderArea {
        width: 10_000,
        ..area()
    };
    let mut canvas = Canvas::new(single_line_area.width, single_line_area.height, 0);
    renderer.render(&mut canvas, &node, single_line_area);
    let hits = renderer
        .document_host_action_hit_rects(&node, single_line_area)
        .into_iter()
        .filter(|hit| hit.action.payload == link_target)
        .collect::<Vec<_>>();

    for text in ["abc ", " def"] {
        let run = canvas
            .text_runs()
            .iter()
            .find(|run| run.text() == text)
            .expect("split link raster run");
        assert!(
            hits.iter().any(|hit| {
                hit.rect.x <= run.x() && run.right() <= hit.rect.x + hit.rect.width + 1
            }),
            "link hit must cover the full visual fragment including internal whitespace: {text:?}",
        );
    }
}

#[path = "code_text_raster_config_contract/code_inline_mixed.rs"]
mod code_inline_mixed;

#[path = "code_text_raster_config_contract/code_baseline_inline.rs"]
mod code_baseline_inline;

#[path = "code_text_raster_config_contract/code_plain_mixed.rs"]
mod code_plain_mixed;

#[path = "code_text_raster_config_contract/pixels_code_override.rs"]
mod pixels_code_override;
use pixels_code_override::{area, config, green_pixels, pixels, red_pixels, styled_span, text};
