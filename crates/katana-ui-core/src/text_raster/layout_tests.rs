use super::*;

use crate::text_raster::{
    PlatformColorEmojiAvailability, PlatformColorEmojiUnavailableReason,
    PlatformFontCatalogFingerprint, PlatformFontProfile, PlatformTextRasterError,
};

use cosmic_text::skrifa::{MetadataProvider, instance::Size};

const TEST_FONT_SIZE_PX: f32 = 16.0;

const TEST_SHA256_BYTE_COUNT: usize = 32;

const TEST_LAYOUT_WIDTH: f32 = 4096.0;

const TEST_COLOR: [u8; RGBA_CHANNEL_COUNT] = [255; RGBA_CHANNEL_COUNT];

#[test]
fn direct_line_metrics_rejects_empty_and_nonfinite_requests_before_shaping() {
    let mut font_system = cosmic_text::FontSystem::new();
    let empty = PlatformTextRasterRequest::from_text("", font(), TEST_COLOR);

    assert_eq!(
        TextLayoutRasterizer::line_metrics(
            &mut font_system,
            &empty,
            &unavailable_emoji_face(),
            &ResolvedTextFaces::default(),
        ),
        Err(PlatformTextRasterError::EmptyText)
    );

    let mut nonfinite = PlatformTextRasterRequest::from_text("coverage", font(), TEST_COLOR);
    nonfinite.font.size = f32::NAN;

    assert_eq!(
        TextLayoutRasterizer::line_metrics(
            &mut font_system,
            &nonfinite,
            &unavailable_emoji_face(),
            &ResolvedTextFaces::default(),
        ),
        Err(PlatformTextRasterError::NonFiniteLayoutExtent)
    );
}

#[test]
fn invalid_face_data_is_reported_as_catalog_access() {
    assert_eq!(
        super::face_metrics::invalid_face_data(),
        Err(PlatformTextRasterError::CatalogAccess)
    );
}

#[test]
fn line_metrics_matches_cosmic_render_run_baseline_and_box() {
    let request = PlatformTextRasterRequest::from_text("baseline", font(), TEST_COLOR);
    let mut font_system = cosmic_text::FontSystem::new();
    font_system
        .db_mut()
        .load_font_data(include_bytes!("../../tests/fixtures/kuc-leading.ttc").to_vec());
    let metrics = cosmic_text::Metrics::new(request.font.size, request.line_height_px);
    let emoji_face = unavailable_emoji_face();
    let text_faces = fixture_text_faces();
    let expected = fixture_baseline_run(
        &mut font_system,
        &request,
        &emoji_face,
        &text_faces,
        metrics,
    );

    let actual =
        TextLayoutRasterizer::line_metrics(&mut font_system, &request, &emoji_face, &text_faces)
            .expect("line metrics");
    assert!((actual.baseline_from_raster_origin_px - expected.1).abs() < 0.001);
    assert!((expected.1 - expected.0).abs() > 0.001);
    assert!((actual.line_box_height_px - expected.2).abs() < 0.001);
}

fn fixture_text_faces() -> ResolvedTextFaces {
    ResolvedTextFaces::from_first_candidates(
        Some("KucLeadingTwo".to_owned()),
        Some("KucLeadingTwo".to_owned()),
    )
}

fn fixture_baseline_run(
    font_system: &mut cosmic_text::FontSystem,
    request: &PlatformTextRasterRequest,
    emoji_face: &PlatformColorEmojiFaceRecord,
    text_faces: &ResolvedTextFaces,
    metrics: cosmic_text::Metrics,
) -> (f32, f32, f32) {
    let mut buffer = cosmic_text::Buffer::new(font_system, metrics);
    let mut buffer = buffer.borrow_with(font_system);
    buffer.set_wrap(cosmic_text::Wrap::Word);
    buffer.set_size(Some(TEST_LAYOUT_WIDTH), Some(TEST_LAYOUT_WIDTH));
    let rich_text = request
        .spans
        .iter()
        .map(|span| {
            attrs_for_span(
                &request.font,
                span,
                request.fallback_color_rgba,
                emoji_face,
                text_faces,
            )
            .map(|attrs| (span.text.as_str(), attrs))
        })
        .collect::<Result<Vec<_>, _>>()
        .expect("test text has no unavailable emoji");
    buffer.set_rich_text(
        rich_text,
        &cosmic_text::Attrs::new(),
        cosmic_text::Shaping::Advanced,
        None,
    );
    let max_ascent = buffer
        .line_layout(0)
        .and_then(|lines| lines.first())
        .expect("layout line")
        .max_ascent;
    let run = buffer.layout_runs().next().expect("render run");
    (run.line_top + max_ascent, run.line_y, run.line_height)
}

#[path = "layout_tests/face_measure_before.rs"]
mod face_measure_before;
use face_measure_before::{font, unavailable_emoji_face};
