use super::*;
use katana_ui_core::render_model::{UiBorder, UiDimension, UiNodeKind};
use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn important_icon_and_remaining_tone_fallbacks_are_drawn() {
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::light());
    assert_eq!(
        palette.alert_tip_accent,
        alert_accent_from_tone(UiTone::Success, palette)
    );
    assert_eq!(
        palette.alert_note_accent,
        alert_accent_from_tone(UiTone::Accent, palette)
    );

    let mut canvas = Canvas::new(48, 48, palette.background);
    draw_important_icon(&mut canvas, 4, 4, palette.alert_important_accent);

    assert!(
        canvas.non_background_pixels(palette.background) > 20,
        "important icon must paint its outline, stem, and dot"
    );
}

#[test]
fn alert_tokens_cover_all_export_icon_shapes_and_tone_fallbacks() {
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::light());
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 96,
        height: 72,
        scroll_y: 0.0,
    };
    assert_alert_token_shapes(palette, area);
    assert_alert_tone_fallbacks(palette);
}

fn assert_alert_token_shapes(palette: UiTreeCanvasPalette, area: UiTreeRenderArea) {
    for (token, tone, expected) in [
        ("alert-tip", UiTone::Success, palette.alert_tip_accent),
        (
            "alert-important",
            UiTone::Accent,
            palette.alert_important_accent,
        ),
        (
            "alert-warning",
            UiTone::Warning,
            palette.alert_warning_accent,
        ),
        (
            "alert-caution",
            UiTone::Danger,
            palette.alert_caution_accent,
        ),
        ("alert-note", UiTone::Neutral, palette.alert_note_accent),
    ] {
        let node = UiNode::new(UiNodeKind::Text, "Alert")
            .severity(tone)
            .border(UiBorder::solid(1, 0, token))
            .height(UiDimension::Px(ALERT_HEIGHT));
        let mut canvas = Canvas::new(CANVAS_WIDTH, CANVAS_HEIGHT, palette.background);
        draw_alert(
            &mut canvas,
            &node,
            INSET,
            INSET,
            area,
            palette,
            UiTreeTextMetrics::for_node(&node),
        );

        assert_eq!(expected, alert_accent(&node, palette));
        assert!(canvas.pixels().contains(&expected));
    }
}

fn assert_alert_tone_fallbacks(palette: UiTreeCanvasPalette) {
    for (tone, expected) in [
        (UiTone::Success, palette.alert_tip_accent),
        (UiTone::Warning, palette.alert_warning_accent),
        (UiTone::Danger, palette.alert_caution_accent),
        (UiTone::Accent, palette.alert_note_accent),
        (UiTone::Neutral, palette.alert_note_accent),
    ] {
        assert_eq!(expected, alert_accent_from_tone(tone, palette));
    }
}

const ALERT_HEIGHT: u16 = 64;
const CANVAS_WIDTH: usize = 96;
const CANVAS_HEIGHT: usize = 72;
const INSET: usize = 4;
