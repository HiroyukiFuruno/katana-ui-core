use super::*;
use katana_ui_core::render_model::{UiInteractionState, UiNodeKind};
use katana_ui_core::theme::ThemeSnapshot;

fn radial(kind: &str, determinate: bool, percent: u8) -> UiNode {
    UiNode::new(UiNodeKind::ProgressBar, "progress")
        .progress(determinate, percent)
        .interaction(UiInteractionState {
            value: kind.to_owned(),
            ..UiInteractionState::default()
        })
}

#[test]
fn ring_and_pie_render_determinate_and_indeterminate_radial_paths() {
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
    for node in [radial("Ring", true, 50), radial("Pie", false, 80)] {
        let (width, height) = progress_dimensions(&node);
        let mut canvas = Canvas::new(width, height, palette.background);
        let mut y = 0;
        UiTreeProgressRenderer::draw(&mut canvas, &node, 0, &mut y, palette);
        assert_eq!(height, y);
        assert!(canvas.pixels().contains(&palette.code_background));
    }
}

#[test]
fn unknown_progress_interaction_uses_the_linear_fallback_and_clamps_percent() {
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
    let node = radial("unknown", true, 200).tone(UiTone::Accent);
    let (width, height) = progress_dimensions(&node);
    let mut canvas = Canvas::new(width, height, palette.background);
    let mut y = 0;
    UiTreeProgressRenderer::draw(&mut canvas, &node, 0, &mut y, palette);
    assert_eq!(height, y);
    assert!(canvas.pixels().contains(&palette.visual.hover_border));
}
