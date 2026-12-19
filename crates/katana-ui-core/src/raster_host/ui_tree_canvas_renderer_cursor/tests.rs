use super::{
    Canvas, UiNode, UiNodeKind, UiTreeCanvasPalette, UiTreeCanvasRenderer, UiTreeRenderArea,
};

use crate::raster_host::{UiTreeDocumentTypography, UiTreeTextRoleBaselineTypography};

use crate::render_model::{
    UiCommonProps, UiDimension, UiEdgeInsets, UiInteractionState, UiPosition, UiTextProps,
    UiVisualRole,
};

use crate::theme::ThemeSnapshot;

const ACCORDION_CANVAS_WIDTH: usize = 240;

const ACCORDION_CANVAS_HEIGHT: usize = 120;

const ACCORDION_SCALE: f32 = 2.0;

const INTEGRAL_ACCORDION_Y: f32 = 31.0;

const FRACTIONAL_ACCORDION_Y: f32 = 31.5;

const CONTAINER_CANVAS_WIDTH: usize = 180;

const CONTAINER_CANVAS_HEIGHT: usize = 80;

const CONTAINER_CONTENT_HEIGHT: u16 = 10;

const CONTAINER_SAMPLE_X: usize = 100;

const INTEGRAL_CONTAINER_ROW: usize = 62;

const FRACTIONAL_CONTAINER_ROW: usize = 63;

#[test]
fn fixed_hover_surface_clip_margin_does_not_shift_following_button_bounds() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = fractional_renderer(theme);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 240,
        height: 120,
        scroll_y: 0.0,
    };
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(
            UiNode::new(UiNodeKind::Stack, "")
                .visual_role(UiVisualRole::HoverSurface)
                .height(UiDimension::px(10))
                .child(UiNode::new(UiNodeKind::Text, "hover child")),
        )
        .child(UiNode::new(UiNodeKind::Button, "following").height(UiDimension::px(10)));
    let mut canvas = Canvas::new_scaled(240, 120, 2.0, palette.background);
    let mut logical_y = 0.5;

    renderer.render_node_with_logical_cursor(&mut canvas, &root, 0, &mut logical_y, area, palette);

    let width = canvas.width();
    assert_ne!(
        palette.selection,
        canvas.pixels()[20 * width],
        "the following button must not start before the declared hover height"
    );
    assert_eq!(
        palette.selection,
        canvas.pixels()[21 * width],
        "the following button must begin at the fixed hover surface boundary"
    );
    assert_eq!(20.5, logical_y);
}

#[path = "tests/cursor_logical_absolute.rs"]
mod cursor_logical_absolute;

#[path = "tests/fractional_cursor_hover.rs"]
mod fractional_cursor_hover;
use fractional_cursor_hover::fractional_renderer;

#[path = "tests/accordion_fractional_paint.rs"]
mod accordion_fractional_paint;

#[path = "tests/container_fixed_at.rs"]
mod container_fixed_at;
use container_fixed_at::render_container_at;
