use super::*;

pub(super) fn config() -> PlatformTextRasterConfig {
    let mut config = PlatformTextRasterConfig::default();
    config.monospace_candidates = config.proportional_candidates.clone();
    config
}

pub(super) fn text(monospace: bool) -> UiNode {
    UiNode::new(UiNodeKind::Text, "")
        .stable_node_id("body")
        .text(UiTextProps {
            role: "markdown-paragraph".into(),
            wrap: UiTextWrapMode::Wrap,
            spans: vec![UiTextSpan {
                text: "Wide WWW and narrow iii body text ".repeat(12),
                style: UiTextSpanStyle {
                    monospace,
                    ..UiTextSpanStyle::default()
                },
                link_target: String::new(),
            }],
            ..UiTextProps::default()
        })
}

pub(super) fn area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 180,
        height: 140,
        scroll_y: 0.0,
    }
}

pub(super) fn pixels(renderer: &UiTreeCanvasRenderer, node: &UiNode) -> Vec<u32> {
    let mut canvas = Canvas::new(180, 140, 0);
    renderer.render(&mut canvas, node, area());
    assert!(canvas.pixels().iter().any(|pixel| *pixel != 0));
    canvas.pixels().to_vec()
}

#[test]
fn code_face_override_preserves_system_body_renderer() {
    let default = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let configured = UiTreeCanvasRenderer::new(ThemeSnapshot::dark())
        .with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);
    let body = text(false);
    assert_eq!(pixels(&default, &body), pixels(&configured, &body));
    assert_eq!(
        default.document_node_hit_rects(&body, area()),
        configured.document_node_hit_rects(&body, area())
    );
}

#[test]
fn code_override_matches_shared_config_for_draw_wrap_measurement_and_hits() {
    let configured = UiTreeCanvasRenderer::new(ThemeSnapshot::dark())
        .with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);
    let shared = UiTreeCanvasRenderer::with_text_raster_config(
        ThemeSnapshot::dark(),
        config(),
        PlatformTextFaceSelection::CandidateChain,
    );
    let code = text(true);
    assert!(code.props().text.spans[0].style.monospace);
    assert!(pixels(&shared, &code) == pixels(&configured, &code));
    assert_eq!(
        shared.document_node_hit_rects(&code, area()),
        configured.document_node_hit_rects(&code, area())
    );
    assert_eq!(
        shared.viewport_node_hit_rects(&code, area()),
        configured.viewport_node_hit_rects(&code, area())
    );
}

#[test]
fn code_override_recomputes_plain_text_wrapping_and_measurement() {
    let plain_code = UiNode::new(
        UiNodeKind::Text,
        "Wide WWW and narrow iii code text ".repeat(12),
    )
    .font_role("code")
    .text(UiTextProps {
        role: "code".into(),
        wrap: UiTextWrapMode::Wrap,
        ..UiTextProps::default()
    });
    let previous = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let previous_pixels = pixels(&previous, &plain_code);
    let configured =
        previous.with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);
    let fresh = UiTreeCanvasRenderer::new(ThemeSnapshot::dark())
        .with_code_text_raster_config(config(), PlatformTextFaceSelection::CandidateChain);

    let configured_pixels = pixels(&configured, &plain_code);
    let configured_hits = configured.document_node_hit_rects(&plain_code, area());
    assert_ne!(previous_pixels, configured_pixels);
    assert_eq!(pixels(&fresh, &plain_code), configured_pixels);
    assert_eq!(
        fresh.document_node_hit_rects(&plain_code, area()),
        configured_hits
    );
}

pub(super) fn styled_span(text: &str, monospace: bool) -> UiTextSpan {
    UiTextSpan {
        text: text.into(),
        style: UiTextSpanStyle {
            monospace,
            ..UiTextSpanStyle::default()
        },
        link_target: String::new(),
    }
}

pub(super) fn green_pixels(pixels: &[u32]) -> Vec<(usize, usize, u32)> {
    let points = pixels
        .iter()
        .enumerate()
        .filter(|(_, pixel)| **pixel & 0xff00 != 0 && **pixel & 0xff00ff == 0)
        .map(|(index, pixel)| (index % 180, index / 180, *pixel))
        .collect::<Vec<_>>();
    let left = points.iter().map(|(x, _, _)| *x).min().unwrap_or(0);
    points
        .into_iter()
        .map(|(x, y, color)| (x - left, y, color))
        .collect()
}

pub(super) fn red_pixels(pixels: &[u32]) -> Vec<(usize, usize, u32)> {
    let points = pixels
        .iter()
        .enumerate()
        .filter(|(_, pixel)| **pixel & 0x00ffff == 0 && **pixel & 0xff0000 != 0)
        .map(|(index, pixel)| (index % 180, index / 180, *pixel))
        .collect::<Vec<_>>();
    let left = points.iter().map(|(x, _, _)| *x).min().unwrap_or(0);
    points
        .into_iter()
        .map(|(x, y, color)| (x - left, y, color))
        .collect()
}
