use super::*;
use katana_ui_core::render_model::{UiDimension, UiInteractionState, UiNodeKind};
use katana_ui_core::theme::ThemeSnapshot;

fn progress(kind: &str, tone: UiTone) -> UiNode {
    UiNode::new(UiNodeKind::ProgressBar, "progress")
        .progress(true, HALF_PERCENT)
        .tone(tone)
        .interaction(UiInteractionState {
            value: kind.to_owned(),
            ..UiInteractionState::default()
        })
}

#[test]
fn default_linear_and_radial_progress_use_documented_numeric_dimensions() {
    assert_eq!(
        (DEFAULT_LINEAR_WIDTH, DEFAULT_LINEAR_HEIGHT),
        progress_dimensions(&progress("Linear", UiTone::Neutral))
    );
    assert_eq!(
        (DEFAULT_DIAMETER, DEFAULT_DIAMETER),
        progress_dimensions(&progress("Ring", UiTone::Neutral))
    );
    assert_eq!(
        (DEFAULT_DIAMETER, DEFAULT_DIAMETER),
        progress_dimensions(&progress("Pie", UiTone::Neutral))
    );
}

#[test]
fn success_and_warning_progress_paint_their_semantic_foreground_pixels() {
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
    for (tone, expected) in [
        (UiTone::Success, SUCCESS_COLOR),
        (UiTone::Warning, WARNING_COLOR),
    ] {
        let node = progress("Linear", tone);
        let mut canvas = Canvas::new(
            DEFAULT_LINEAR_WIDTH,
            DEFAULT_LINEAR_HEIGHT,
            palette.background,
        );
        let mut y = 0;
        UiTreeProgressRenderer::draw(&mut canvas, &node, 0, &mut y, palette);
        assert_eq!(DEFAULT_LINEAR_HEIGHT, y);
        assert!(
            canvas.pixels().contains(&expected),
            "{tone:?} must paint its semantic color"
        );
    }
}

#[test]
fn explicit_progress_dimensions_and_danger_color_are_preserved() {
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
    let node = progress("Linear", UiTone::Danger)
        .width(UiDimension::px(32))
        .height(UiDimension::px(8));
    assert_eq!((32, 8), progress_dimensions(&node));
    let mut canvas = Canvas::new(32, 8, palette.background);
    let mut y = 0;
    UiTreeProgressRenderer::draw(&mut canvas, &node, 0, &mut y, palette);
    assert_eq!(8, y);
    assert_eq!(
        32 * 8 / 2,
        canvas
            .pixels()
            .iter()
            .filter(|&&p| p == palette.danger_accent)
            .count()
    );
    assert_eq!(palette.code_background, canvas.pixels()[31]);
}

const HALF_PERCENT: u8 = 50;
