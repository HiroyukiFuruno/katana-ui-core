use super::*;

use crate::test_assert::KucTestExpect;

#[test]
fn document_alert_icons_use_kdv_export_surface_shapes() {
    let theme = ThemeSnapshot::light();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(260, 180, palette.background);
    let root = UiNode::from(
        Column::new()
            .child(
                alert_with_tone("Tip\nBody", UiTone::Success).border(UiBorder::solid(
                    5,
                    0,
                    "alert-tip",
                )),
            )
            .child(
                alert_with_tone("Caution\nBody", UiTone::Danger).border(UiBorder::solid(
                    5,
                    0,
                    "alert-caution",
                )),
            ),
    );

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 56,
            y: 0,
            width: 204,
            height: 180,
            scroll_y: 0.0,
        },
    );

    assert_eq!(Some(palette.alert_tip_accent), pixel_at(&canvas, 94, 20));
    assert_ne!(Some(palette.alert_tip_accent), pixel_at(&canvas, 87, 31));
    assert_eq!(
        Some(palette.alert_caution_accent),
        pixel_at(&canvas, 91, 66)
    );
    assert_ne!(
        Some(palette.alert_caution_accent),
        pixel_at(&canvas, 94, 82)
    );
}

#[path = "ui_tree_canvas_document_alert_tests/alert_document_uses.rs"]
mod alert_document_uses;
