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

fn font() -> crate::theme::FontToken {
    crate::theme::FontToken {
        name: "coverage".to_string(),
        family: crate::theme::FontFamily::Monospace,
        size: TEST_FONT_SIZE_PX,
        weight: REGULAR_WEIGHT,
    }
}

fn unavailable_emoji_face() -> PlatformColorEmojiFaceRecord {
    PlatformColorEmojiFaceRecord {
        platform_profile: PlatformFontProfile::Unsupported,
        family_identity: String::new(),
        source_file_path: None,
        raw_file_sha256: None,
        catalog_fingerprint: PlatformFontCatalogFingerprint::from_bytes(
            [0; TEST_SHA256_BYTE_COUNT],
        ),
        availability: PlatformColorEmojiAvailability::Unavailable(
            PlatformColorEmojiUnavailableReason::NoCandidates,
        ),
    }
}

#[test]
fn direct_layout_measure_rejects_empty_text_before_shaping() {
    let mut font_system = cosmic_text::FontSystem::new();
    let request = PlatformTextMetricsRequest::from_text("", font(), 1.0);

    assert_eq!(
        TextLayoutRasterizer::measure(
            &mut font_system,
            &request,
            &unavailable_emoji_face(),
            &ResolvedTextFaces::default(),
        ),
        Err(PlatformTextRasterError::EmptyText)
    );
}

#[test]
fn direct_layout_measure_rejects_nonfinite_scale_factor_before_shaping() {
    let mut font_system = cosmic_text::FontSystem::new();
    let request = PlatformTextMetricsRequest::from_text("coverage", font(), f32::NAN);

    assert_eq!(
        TextLayoutRasterizer::measure(
            &mut font_system,
            &request,
            &unavailable_emoji_face(),
            &ResolvedTextFaces::default(),
        ),
        Err(PlatformTextRasterError::NonFiniteLayoutExtent)
    );
}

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
fn unknown_face_id_is_reported_as_catalog_access() {
    let database = cosmic_text::fontdb::Database::new();
    assert_eq!(
        super::face_metrics::collect_face_line_heights(
            &database,
            vec![(cosmic_text::fontdb::ID::dummy(), 16.0)],
        ),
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

#[test]
fn measure_text_includes_the_selected_face_leading() {
    let request = PlatformTextMetricsRequest::from_text("ab中", font(), 2.0);
    let mut font_system = cosmic_text::FontSystem::new();
    font_system
        .db_mut()
        .load_font_data(include_bytes!("../../tests/fixtures/kuc-leading.ttc").to_vec());
    let emoji_face = unavailable_emoji_face();
    let text_faces = ResolvedTextFaces::from_first_candidates(
        Some("KucLeadingTwo".to_owned()),
        Some("KucLeadingTwo".to_owned()),
    );
    let (old_line_height, glyph_metrics, saw_nonzero_face_index) =
        fixture_leading_metrics(&mut font_system, &request, &emoji_face, &text_faces);
    let actual =
        TextLayoutRasterizer::measure(&mut font_system, &request, &emoji_face, &text_faces)
            .expect("text metrics");
    assert!(glyph_metrics > request.font.size + 0.01);
    assert!(saw_nonzero_face_index, "TTC second face must be selected");
    let expected_logical = glyph_metrics / request.scale_factor;
    assert!(expected_logical > old_line_height / request.scale_factor + 0.001);
    assert!((actual.line_height_px - expected_logical).abs() < 0.001);
    let request_scale_one = PlatformTextMetricsRequest::from_text("ab中", font(), 1.0);
    let actual_scale_one = TextLayoutRasterizer::measure(
        &mut font_system,
        &request_scale_one,
        &emoji_face,
        &text_faces,
    )
    .expect("scale one text metrics");
    assert!((actual_scale_one.line_height_px - expected_logical).abs() < 0.001);
}

fn fixture_leading_metrics(
    font_system: &mut cosmic_text::FontSystem,
    request: &PlatformTextMetricsRequest,
    emoji_face: &PlatformColorEmojiFaceRecord,
    text_faces: &ResolvedTextFaces,
) -> (f32, f32, bool) {
    let physical_size = request.font.size * request.scale_factor;
    let metrics = cosmic_text::Metrics::new(physical_size, physical_size);
    let (old, glyphs) = {
        let mut buffer = cosmic_text::Buffer::new(font_system, metrics);
        let mut buffer = buffer.borrow_with(font_system);
        buffer.set_wrap(cosmic_text::Wrap::None);
        buffer.set_size(Some(TEST_LAYOUT_WIDTH), None);
        let span = crate::render_model::UiTextSpan::plain(request.text.clone());
        let attrs = attrs_for_span(&request.font, &span, TEST_COLOR, emoji_face, text_faces)
            .expect("fixture text has no unavailable emoji");
        buffer.set_rich_text(
            vec![(span.text.as_str(), attrs)],
            &cosmic_text::Attrs::new(),
            cosmic_text::Shaping::Advanced,
            Some(cosmic_text::Align::Left),
        );
        let old = buffer
            .line_layout(0)
            .and_then(|lines| lines.first())
            .map(|line| line.max_ascent + line.max_descent)
            .expect("old line height");
        let glyphs = buffer
            .layout_runs()
            .next()
            .expect("render run")
            .glyphs
            .iter()
            .map(|g| (g.font_id, g.font_size))
            .collect::<Vec<_>>();
        (old, glyphs)
    };
    let mut nonzero = false;
    let height = glyphs
        .into_iter()
        .filter_map(|(id, size)| {
            font_system.db().with_face_data(id, |data, index| {
                nonzero |= index > 0;
                let face = cosmic_text::skrifa::FontRef::from_index(data, index).ok()?;
                let m = face.metrics(
                    Size::unscaled(),
                    &[] as &[cosmic_text::skrifa::instance::NormalizedCoord],
                );
                Some((m.ascent - m.descent + m.leading) * size / f32::from(m.units_per_em).max(1.0))
            })
        })
        .flatten()
        .fold(0.0_f32, f32::max);
    (old, height, nonzero)
}
