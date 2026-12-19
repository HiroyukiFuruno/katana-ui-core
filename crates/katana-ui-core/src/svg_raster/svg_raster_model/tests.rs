use super::*;

use crate::molecule::RgbaColor;

use crate::render_model::{UiIconProps, UiSvgPaintPolicy};

const ICON: &str =
    "<svg viewBox=\"0 0 10 10\"><path fill=\"currentColor\" d=\"M0 0h10v10H0z\"/></svg>";

#[test]
fn stroke_and_fill_policy_recolors_only_declared_paint_targets() {
    let icon = UiIconProps::new(
        "<svg><path fill=\"currentColor\" stroke=\"currentColor\" d=\"M0 0h1v1H0z\"/></svg>",
    )
    .paint_policy(UiSvgPaintPolicy::StrokeAndFill);
    let painted = SvgPaintProcessor::apply_paint_policy(&icon, RgbaColor::new(18, 171, 52, 255));
    assert!(painted.contains("fill=\"#12AB34\""));
    assert!(painted.contains("stroke=\"#12AB34\""));
    let fill_only = UiIconProps::new(
        "<svg><path fill=\"currentColor\" stroke=\"#FFFFFF\" d=\"M0 0h1v1H0z\"/></svg>",
    )
    .paint_policy(UiSvgPaintPolicy::FillOnly);
    let painted_fill =
        SvgPaintProcessor::apply_paint_policy(&fill_only, RgbaColor::new(18, 171, 52, 255));
    assert!(painted_fill.contains("fill=\"#12AB34\""));
    assert!(painted_fill.contains("stroke=\"#FFFFFF\""));
    let stroke_only = UiIconProps::new(
        "<svg><path fill=\"#FFFFFF\" stroke=\"currentColor\" d=\"M0 0h1v1H0z\"/></svg>",
    )
    .paint_policy(UiSvgPaintPolicy::StrokeOnly);
    let painted_stroke =
        SvgPaintProcessor::apply_paint_policy(&stroke_only, RgbaColor::new(18, 171, 52, 255));
    assert!(painted_stroke.contains("fill=\"#FFFFFF\""));
    assert!(painted_stroke.contains("stroke=\"#12AB34\""));
}

#[test]
fn render_reports_pixmap_allocation_failure_for_an_unrepresentable_axis() {
    let oversized = request(u32::MAX, 1);
    assert!(matches!(
        render(&oversized, "oversized".to_string()),
        Err(UiSvgRasterError::AllocationFailed {
            width_px: u32::MAX,
            height_px: 1,
        })
    ));
}

#[test]
fn paint_processor_handles_alpha_math_and_unpremultiply() {
    let source = vec![0, 0, 0, 0, 64, 32, 16, 128, 255, 255, 255, 255];
    let unpremultiplied = SvgPaintProcessor::unpremultiply(&source);
    assert_eq!(
        unpremultiplied,
        vec![0, 0, 0, 0, 127, 63, 31, 128, 255, 255, 255, 255]
    );
    let half_alpha = SvgPaintProcessor::apply_alpha(unpremultiplied.clone(), 128);
    assert_eq!(
        half_alpha,
        vec![0, 0, 0, 0, 127, 63, 31, 64, 255, 255, 255, 128]
    );
    assert_eq!(
        SvgPaintProcessor::apply_alpha(half_alpha, u8::MAX),
        vec![0, 0, 0, 0, 127, 63, 31, 64, 255, 255, 255, 128]
    );
}

#[path = "tests/color_request_current.rs"]
mod color_request_current;
use color_request_current::request;
