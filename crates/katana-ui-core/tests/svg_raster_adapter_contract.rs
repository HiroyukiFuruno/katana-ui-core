#![cfg(feature = "svg-raster")]

use katana_ui_core::molecule::RgbaColor;
use katana_ui_core::render_model::UiIconProps;
use katana_ui_core::svg_raster::{UiSvgRasterError, UiSvgRasterRequest, UiSvgRasterizer};

const SIDE_PX: u32 = 16;
const PIXEL_COUNT: usize = 256;
const PIXEL_RGBA: [u8; 4] = [48, 80, 112, 255];
const EXCESSIVE_GROUP_DEPTH: usize = 1_025;
const SOLID_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16" fill="currentColor"/></svg>"#;

#[test]
fn svg_backend_failure_is_kuc_owned_and_does_not_poison_rendering() {
    let mut rasterizer = UiSvgRasterizer::default();
    let excessive = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16">{}<rect width="16" height="16"/>{}</svg>"#,
        "<g>".repeat(EXCESSIVE_GROUP_DEPTH),
        "</g>".repeat(EXCESSIVE_GROUP_DEPTH),
    );
    assert!(matches!(
        rasterizer.rasterize(&request(&excessive)),
        Err(UiSvgRasterError::InvalidSvg(_))
    ));

    let valid = request(SOLID_SVG);
    let rendered = rasterizer.rasterize(&valid).expect("valid KUC SVG request");
    assert_eq!((rendered.width_px, rendered.height_px), (SIDE_PX, SIDE_PX));
    assert_eq!(rendered.rgba_unmultiplied, PIXEL_RGBA.repeat(PIXEL_COUNT));
    assert!(!rendered.metadata.cache_hit);
    let cached = rasterizer
        .rasterize(&valid)
        .expect("cached KUC SVG request");
    assert!(cached.metadata.cache_hit);
    assert_eq!(cached.rgba_unmultiplied, rendered.rgba_unmultiplied);
}

fn request(source: &str) -> UiSvgRasterRequest {
    let [red, green, blue, alpha] = PIXEL_RGBA;
    UiSvgRasterRequest {
        icon: UiIconProps::new(source),
        width_px: SIDE_PX,
        height_px: SIDE_PX,
        color: RgbaColor {
            red,
            green,
            blue,
            alpha,
        },
    }
}
