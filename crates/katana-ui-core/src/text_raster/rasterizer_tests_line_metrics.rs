use super::*;

#[test]
fn line_metrics_preserve_the_requested_fractional_line_box() {
    let mut request =
        PlatformTextRasterRequest::from_text("Hg", font(FontFamily::Proportional), TEXT_COLOR);
    request.line_height_px = 31.5;
    let mut rasterizer = PlatformTextRasterizer::new(PlatformTextRasterConfig::default());

    let metrics = rasterizer
        .measure_line_metrics(&request)
        .expect("installed font catalog must measure a line box");

    assert_eq!(31.5, metrics.line_box_height_px);
    assert!(metrics.baseline_from_raster_origin_px.is_finite());
    assert!(metrics.baseline_from_raster_origin_px > 0.0);
}

#[test]
fn line_metrics_use_the_render_baseline_at_both_scale_factors() {
    let mut rasterizer = PlatformTextRasterizer::new(PlatformTextRasterConfig::default());
    let mut request = PlatformTextRasterRequest::from_text(
        "Latin 日本語",
        font(FontFamily::Proportional),
        TEXT_COLOR,
    );
    request.line_height_px = 31.5;
    request.scale_factor = 1.0;
    let one = rasterizer
        .measure_line_metrics(&request)
        .expect("scale 1 metrics");
    request.scale_factor = 2.0;
    let two = rasterizer
        .measure_line_metrics(&request)
        .expect("scale 2 metrics");

    assert!(one.baseline_from_raster_origin_px > 0.0);
    assert!(one.baseline_from_raster_origin_px < one.line_box_height_px);
    assert_eq!(one.line_box_height_px, two.line_box_height_px);
    assert!((one.baseline_from_raster_origin_px - two.baseline_from_raster_origin_px).abs() < 0.01);
}
