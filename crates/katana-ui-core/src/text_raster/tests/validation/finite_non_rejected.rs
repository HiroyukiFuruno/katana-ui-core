use super::*;

#[test]
fn appending_editor_input_keeps_existing_grapheme_bounds_and_pixels_stable()
-> Result<(), Box<dyn std::error::Error>> {
    let before = "入力: かな⭐️ ";
    let after = format!("{before}Markdown");
    let mut before_request = PlatformTextRasterRequest::from_text(before, font(), TEXT_COLOR);
    before_request.max_width_px = Some(900.0);
    before_request.scale_factor = 2.0;
    let mut after_request = PlatformTextRasterRequest::from_text(&after, font(), TEXT_COLOR);
    after_request.max_width_px = before_request.max_width_px;
    after_request.scale_factor = before_request.scale_factor;
    let mut rasterizer = PlatformTextRasterizer::new(PlatformTextRasterConfig::default());

    let before_raster = match rasterizer.rasterize(&before_request) {
        Ok(raster) => raster,
        Err(PlatformTextRasterError::ColorEmojiUnavailable { face }) => {
            assert!(!face.is_available());
            return Ok(());
        }
        Err(error) => return Err(error.into()),
    };
    let after_raster = rasterizer.rasterize(&after_request)?;

    for before_bounds in &before_raster.grapheme_bounds {
        let after_bounds = after_raster
            .grapheme_bounds
            .iter()
            .find(|candidate| {
                candidate.byte_start == before_bounds.byte_start
                    && candidate.byte_end == before_bounds.byte_end
            })
            .ok_or("existing grapheme bound missing after input")?;
        assert_eq!(
            before_bounds, after_bounds,
            "input changed an existing glyph position"
        );
        assert_eq!(
            grapheme_pixels(&before_raster, before_bounds, before_request.scale_factor),
            grapheme_pixels(&after_raster, after_bounds, after_request.scale_factor),
            "input changed an existing grapheme's color glyph or pixel output"
        );
    }
    Ok(())
}

#[test]
fn non_finite_wrap_width_uses_the_safe_fallback_width() -> Result<(), Box<dyn std::error::Error>> {
    let mut request = PlatformTextRasterRequest::from_text("safe width", font(), TEXT_COLOR);
    request.max_width_px = Some(f32::INFINITY);
    let mut rasterizer = PlatformTextRasterizer::new(PlatformTextRasterConfig::default());

    let raster = match rasterizer.rasterize(&request) {
        Ok(raster) => raster,
        Err(PlatformTextRasterError::ColorEmojiUnavailable { face }) => {
            assert!(!face.is_available());
            return Ok(());
        }
        Err(error) => return Err(error.into()),
    };

    assert!(raster.width > 0);
    assert!(raster.height > 0);
    Ok(())
}

#[test]
fn non_finite_scale_factor_is_rejected_before_pixel_buffer_allocation() {
    let mut request = PlatformTextRasterRequest::from_text("safe scale", font(), TEXT_COLOR);
    request.scale_factor = f32::INFINITY;
    let mut rasterizer = PlatformTextRasterizer::new(PlatformTextRasterConfig::default());

    assert_eq!(
        rasterizer.rasterize(&request).unwrap_err(),
        PlatformTextRasterError::NonFiniteLayoutExtent
    );
}

#[test]
fn empty_text_is_rejected_without_changing_rasterizer_stats() {
    let request = PlatformTextRasterRequest::from_text("", font(), TEXT_COLOR);
    let mut rasterizer = PlatformTextRasterizer::new(PlatformTextRasterConfig::default());
    let before = rasterizer.stats();

    assert_eq!(
        rasterizer.rasterize(&request).unwrap_err(),
        PlatformTextRasterError::EmptyText
    );
    assert_eq!(rasterizer.stats(), before);
}

#[test]
fn metrics_reject_empty_text_and_frame_scale_drift() {
    let mut rasterizer = PlatformTextRasterizer::new(PlatformTextRasterConfig::default());
    let empty = PlatformTextMetricsRequest::from_text("", font(), 1.0);
    assert_eq!(
        rasterizer.measure_text(&empty),
        Err(PlatformTextRasterError::EmptyText)
    );

    let mut frame = PlatformTextMetricsFrame::new();
    frame.begin(1.0).expect("valid frame scale");
    let drifted = PlatformTextMetricsRequest::from_text("scale drift", font(), 2.0);
    let error = frame
        .measure_text(&mut rasterizer, &drifted)
        .expect_err("frame scale drift must fail closed");
    assert!(matches!(
        error,
        PlatformTextRasterError::MetricsFrameScaleMismatch { .. }
    ));
    assert!(error.to_string().contains("scale changed"));
}

#[test]
fn metrics_frame_reuses_records_and_utf8_ranges_clamp_to_char_boundaries()
-> Result<(), Box<dyn std::error::Error>> {
    let mut rasterizer = PlatformTextRasterizer::new(PlatformTextRasterConfig::default());
    let request = PlatformTextMetricsRequest::from_text("metrics", font(), 1.0);
    let mut frame = PlatformTextMetricsFrame::new();
    let first = frame.measure_text(&mut rasterizer, &request)?;
    let second = frame.measure_text(&mut rasterizer, &request)?;
    assert_eq!(first, second);
    assert_eq!(frame.records().len(), 1);

    assert!(crate::text_raster::PlatformTextGraphemeRange::previous("é", 1).is_none());
    assert_eq!(
        crate::text_raster::PlatformTextGraphemeRange::next("é", 1),
        Some(crate::text_raster::PlatformTextGraphemeRange {
            byte_start: 0,
            byte_end: "é".len(),
        })
    );
    Ok(())
}
