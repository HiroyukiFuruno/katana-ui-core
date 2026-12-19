use super::*;

pub(super) fn request(width_px: u32, height_px: u32) -> UiSvgRasterRequest {
    UiSvgRasterRequest {
        icon: UiIconProps::new(ICON).paint_policy(UiSvgPaintPolicy::CurrentColor),
        width_px,
        height_px,
        color: RgbaColor::new(18, 171, 52, 255),
    }
}

#[test]
fn rasterizes_current_color_to_unmultiplied_rgba() {
    let mut rasterizer = UiSvgRasterizer::default();
    let raster = rasterizer
        .rasterize(&request(8, 6))
        .expect("raster must succeed");
    assert_eq!((8, 6), (raster.width_px, raster.height_px));
    assert_eq!(
        usize::from(8_u8) * usize::from(6_u8) * 4,
        raster.rgba_unmultiplied.len()
    );
    let (pixel_chunks, remainder) = raster.rgba_unmultiplied.as_chunks::<4>();
    assert!(remainder.is_empty());
    assert!(
        pixel_chunks
            .iter()
            .any(|pixel| pixel[3] != 0 && pixel[1] > pixel[0])
    );
}

#[test]
fn current_color_policy_recolors_white_host_icon_and_applies_alpha() {
    let mut rasterizer = UiSvgRasterizer::default();
    let mut white = request(8, 8);
    white.icon.svg_source =
        "<svg viewBox=\"0 0 10 10\"><path fill=\"#FFFFFF\" d=\"M0 0h10v10H0z\"/></svg>".to_string();
    white.color = RgbaColor::new(18, 171, 52, 128);
    let raster = rasterizer.rasterize(&white).expect("raster must succeed");
    let (pixel_chunks, remainder) = raster.rgba_unmultiplied.as_chunks::<4>();
    assert!(remainder.is_empty());
    assert!(
        pixel_chunks
            .iter()
            .any(|pixel| pixel[3] > 0 && pixel[3] <= 128 && pixel[1] > pixel[0])
    );
}

#[test]
fn stable_request_reuses_cached_pixels() {
    let mut rasterizer = UiSvgRasterizer::default();
    let first = rasterizer.rasterize(&request(8, 8)).expect("first raster");
    let second = rasterizer.rasterize(&request(8, 8)).expect("second raster");
    assert_eq!(first.rgba_unmultiplied, second.rgba_unmultiplied);
    assert!(!first.metadata.cache_hit);
    assert!(second.metadata.cache_hit);
    assert_eq!(1, rasterizer.stats().cache_hits);
}

#[test]
fn color_and_policy_split_cache_identity() {
    let mut rasterizer = UiSvgRasterizer::default();
    let first = rasterizer.rasterize(&request(8, 8)).expect("first raster");
    let mut second_request = request(8, 8);
    second_request.color = RgbaColor::new(171, 18, 52, 255);
    let second = rasterizer
        .rasterize(&second_request)
        .expect("second raster");
    assert_ne!(first.rgba_unmultiplied, second.rgba_unmultiplied);
    let mut policy_request = request(8, 8);
    policy_request.icon.paint_policy = UiSvgPaintPolicy::FillOnly;
    let third = rasterizer
        .rasterize(&policy_request)
        .expect("policy raster");
    assert!(!third.metadata.cache_hit);
    assert_eq!(3, rasterizer.stats().cache_misses);
}

#[test]
fn least_recently_used_entry_is_evicted_at_capacity() {
    let mut rasterizer = UiSvgRasterizer::new(UiSvgRasterConfig {
        cache_capacity: 1,
        max_dimension_px: 16,
    });
    rasterizer.rasterize(&request(8, 8)).expect("first raster");
    rasterizer.rasterize(&request(7, 7)).expect("second raster");
    assert_eq!(1, rasterizer.stats().evictions);
    let third = rasterizer.rasterize(&request(8, 8)).expect("third raster");
    assert!(!third.metadata.cache_hit);
}

#[test]
fn invalid_requests_are_typed_errors_without_glyph_fallback() {
    let mut rasterizer = UiSvgRasterizer::default();
    let mut empty = request(8, 8);
    empty.icon.svg_source = "  ".to_string();
    assert!(matches!(
        rasterizer.rasterize(&empty),
        Err(UiSvgRasterError::EmptySource)
    ));
    assert!(matches!(
        rasterizer.rasterize(&request(0, 8)),
        Err(UiSvgRasterError::InvalidDimensions { .. })
    ));
    let oversized = request(DEFAULT_MAX_DIMENSION_PX + 1, 8);
    assert!(matches!(
        rasterizer.rasterize(&oversized),
        Err(UiSvgRasterError::DimensionsExceedMaximum { .. })
    ));
    let mut invalid = request(8, 8);
    invalid.icon.svg_source = "<svg><path>".to_string();
    assert!(matches!(
        rasterizer.rasterize(&invalid),
        Err(UiSvgRasterError::InvalidSvg(_))
    ));
}

#[test]
fn invalid_configuration_is_typed_error() {
    let mut rasterizer = UiSvgRasterizer::new(UiSvgRasterConfig {
        cache_capacity: 0,
        max_dimension_px: 0,
    });
    assert!(matches!(
        rasterizer.rasterize(&request(8, 8)),
        Err(UiSvgRasterError::InvalidConfiguration {
            cache_capacity: 0,
            max_dimension_px: 0,
        })
    ));
}

#[test]
fn impossible_pixel_buffer_allocation_is_detected_before_render() {
    let mut rasterizer = UiSvgRasterizer::new(UiSvgRasterConfig {
        cache_capacity: 8,
        max_dimension_px: u32::MAX,
    });
    let oversized = request(u32::MAX, u32::MAX);
    assert!(matches!(
        rasterizer.rasterize(&oversized),
        Err(UiSvgRasterError::PixelBufferOverflow {
            width_px: u32::MAX,
            height_px: u32::MAX,
        })
    ));
}
