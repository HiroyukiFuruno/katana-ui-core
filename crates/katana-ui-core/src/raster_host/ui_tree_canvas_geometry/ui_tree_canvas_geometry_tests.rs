use super::*;
use katana_ui_core::facade::UiCoreFacade;
use katana_ui_core::render_model::{UiCommonProps, UiImageSurfaceProps, UiInteractionState};
use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn geometry_helpers_cover_layout_and_non_layout_nodes() {
    let column = UiNode::new(UiNodeKind::Column, "")
        .common(UiCommonProps::default().gap(UiDimension::px(7)));
    let text = UiNode::new(UiNodeKind::Text, "label");

    assert_eq!(7, column_gap(&column));
    assert_eq!(0, column_gap(&text));
    assert_eq!(20, child_container_x(&column, 20));
    assert_eq!(20 + INDENT, child_container_x(&text, 20));
    let text_override = text
        .clone()
        .common(UiCommonProps::default().child_indent(0));
    assert_eq!(20 + INDENT, child_container_x(&text_override, 20));
    let card_default = UiNode::new(UiNodeKind::Card, "Card");
    let card_unindented = card_default
        .clone()
        .common(UiCommonProps::default().child_indent(0));
    let card_custom = card_default
        .clone()
        .common(UiCommonProps::default().child_indent(24));
    assert_eq!(20 + INDENT, child_container_x(&card_default, 20));
    assert_eq!(20, child_container_x(&card_unindented, 20));
    assert_eq!(44, child_container_x(&card_custom, 20));
    assert_eq!(
        140,
        remaining_width(area(), child_container_x(&card_unindented, 20))
    );
    assert_eq!(
        116,
        remaining_width(area(), child_container_x(&card_custom, 20))
    );
    for kind in [
        UiNodeKind::AlignCenter,
        UiNodeKind::AlignNode,
        UiNodeKind::Column,
        UiNodeKind::Grid,
        UiNodeKind::Row,
        UiNodeKind::Stack,
    ] {
        assert!(is_layout_container(&UiNode::new(kind, "")));
    }
    assert!(!is_layout_container(&text));
}

#[test]
fn label_and_hover_background_draw_inside_remaining_area() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let text = TextRenderer::load(&UiCoreFacade::default(), "body");
    let node = UiNode::new(UiNodeKind::Text, "label").interaction(UiInteractionState {
        hovered: true,
        ..UiInteractionState::default()
    });
    let area = area();
    let mut canvas = Canvas::new(area.width, area.height, palette.background);
    let mut y = 4;

    draw_hover_background(&mut canvas, &node, 8, y, area, palette);
    draw_label(&mut canvas, &text, &node, 8, &mut y, palette);

    assert_eq!(4 + TEXT_HEIGHT, y);
    assert!(canvas.non_background_pixels(palette.background) > 0);
    assert_eq!(area.width - 8, remaining_width(area, 8));
}

#[test]
fn stack_and_media_height_respect_explicit_and_image_dimensions() {
    let explicit = UiNode::new(UiNodeKind::Text, "").height(UiDimension::px(44));
    let image = UiNode::new(UiNodeKind::ImageSurface, "").image_surface(UiImageSurfaceProps {
        display_height: 36,
        display_height_milli: 36_000,
        ..UiImageSurfaceProps::default()
    });
    let stack = UiNode::new(UiNodeKind::Stack, "").child(image.clone());

    assert_eq!(44, child_media_height(&explicit));
    assert_eq!(36, child_media_height(&image));
    assert_eq!(36, stack_frame_height(&stack));
    assert_eq!(
        TEXT_HEIGHT,
        stack_frame_height(&UiNode::new(UiNodeKind::Stack, ""))
    );
    assert_eq!(
        52,
        stack_frame_height(&UiNode::new(UiNodeKind::Stack, "").height(UiDimension::px(52)))
    );
}

#[test]
fn hover_surface_honors_an_explicit_width_without_leaking_into_the_remaining_area() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let node = UiNode::new(UiNodeKind::Stack, "")
        .visual_role(UiVisualRole::HoverSurface)
        .width(UiDimension::px(24));
    let area = area();
    let mut canvas = Canvas::new(area.width, area.height, palette.background);

    draw_hover_surface(&mut canvas, &node, 8, 6, area, palette, 4);

    assert_ne!(palette.background, canvas.pixels()[6 * area.width + 8]);
    assert_eq!(palette.background, canvas.pixels()[6 * area.width + 32]);
}

#[test]
fn hover_paint_height_and_text_inset_do_not_change_flow_height() {
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
    let child = UiNode::new(UiNodeKind::Text, "heading")
        .margin(crate::render_model::UiEdgeInsets {
            left: UiDimension::px(12),
            ..Default::default()
        })
        .hover_paint_height(43);
    let node = UiNode::new(UiNodeKind::Stack, "")
        .visual_role(UiVisualRole::HoverSurface)
        .width(UiDimension::px(100))
        .child(child);
    let area = area();
    let mut canvas = Canvas::new(area.width, area.height, palette.background);

    draw_hover_surface(&mut canvas, &node, 8, 6, area, palette, 32);

    assert_eq!(palette.background, canvas.pixels()[6 * area.width + 19]);
    assert_ne!(palette.background, canvas.pixels()[6 * area.width + 20]);
    assert_ne!(palette.background, canvas.pixels()[48 * area.width + 20]);
    assert_eq!(palette.background, canvas.pixels()[49 * area.width + 20]);
    assert_eq!(palette.background, canvas.pixels()[6 * area.width + 108]);
}

#[test]
fn hovered_text_honors_its_explicit_background_width() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let node = UiNode::new(UiNodeKind::Text, "hover")
        .width(UiDimension::px(24))
        .interaction(UiInteractionState {
            hovered: true,
            ..UiInteractionState::default()
        });
    let area = area();
    let mut canvas = Canvas::new(area.width, area.height, palette.background);

    draw_hover_background(&mut canvas, &node, 8, 6, area, palette);

    assert_eq!(
        palette.hover_background,
        canvas.pixels()[6 * area.width + 8]
    );
    assert_eq!(palette.background, canvas.pixels()[6 * area.width + 32]);
}

fn area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: AREA_WIDTH,
        height: AREA_HEIGHT,
        scroll_y: 0.0,
    }
}

const AREA_WIDTH: usize = 160;
const AREA_HEIGHT: usize = 96;
