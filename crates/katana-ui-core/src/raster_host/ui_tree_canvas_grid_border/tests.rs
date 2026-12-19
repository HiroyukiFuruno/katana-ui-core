use super::{line_pixel_visible, parse_color};
use crate::render_model::UiGridBorderLineStyle;

const EXPECTED_COLOR: u32 = 0xAABBCC;
const DOTTED_HIDDEN_OFFSET: usize = 1;
const DASHED_HIDDEN_OFFSET: usize = 7;

#[test]
fn grid_border_patterns_and_colors_cover_supported_input_forms() {
    let styles = [
        UiGridBorderLineStyle::Hair,
        UiGridBorderLineStyle::Thin,
        UiGridBorderLineStyle::Medium,
        UiGridBorderLineStyle::Thick,
        UiGridBorderLineStyle::Double,
        UiGridBorderLineStyle::Dotted,
        UiGridBorderLineStyle::Dashed,
        UiGridBorderLineStyle::DashDot,
        UiGridBorderLineStyle::DashDotDot,
        UiGridBorderLineStyle::MediumDashed,
        UiGridBorderLineStyle::MediumDashDot,
        UiGridBorderLineStyle::MediumDashDotDot,
        UiGridBorderLineStyle::SlantDashDot,
        UiGridBorderLineStyle::Solid,
    ];

    assert!(!line_pixel_visible(UiGridBorderLineStyle::None, 0));
    assert_eq!(Some(EXPECTED_COLOR), parse_color(Some("#ABC")));
    assert_eq!(Some(EXPECTED_COLOR), parse_color(Some("#AABBCC")));
    assert_eq!(None, parse_color(Some("invalid")));
    assert!(styles.iter().all(|style| line_pixel_visible(*style, 0)));
    assert!(!line_pixel_visible(
        UiGridBorderLineStyle::Dotted,
        DOTTED_HIDDEN_OFFSET
    ));
    assert!(!line_pixel_visible(
        UiGridBorderLineStyle::Dashed,
        DASHED_HIDDEN_OFFSET
    ));
}
