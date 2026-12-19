use super::*;
use crate::raster_host::text::TextRenderer;
use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;
use crate::raster_host::{
    UiTreeTextRoleTypography, ui_tree_canvas_text_metrics::UiTreeDocumentTypography,
};
use katana_ui_core::atom::Text;
use katana_ui_core::facade::UiCoreFacade;
use katana_ui_core::molecule::Accordion;
use katana_ui_core::render_model::{UiDimension, UiGridProps, UiGridViewport, UiNode, UiTextProps};
use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn measured_height_covers_accordion_tree_label_and_explicit_child_width() {
    let context = text_context();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 120,
        height: 160,
        scroll_y: 0.0,
    };
    let accordion: UiNode = Accordion::new("Details")
        .open(true)
        .child(Text::new("Body"))
        .into();
    assert!(measured_node_height(&accordion, context, 0, area) > TEXT_HEIGHT);

    let tree = UiNode::new(UiNodeKind::TreeView, "Tree");
    assert_eq!(
        ui_tree_canvas_tree_parts::ROW_HEIGHT + NODE_GAP,
        measured_node_height(&tree, context, 0, area)
    );

    let card = UiNode::new(UiNodeKind::Card, "Card");
    assert_eq!(TEXT_HEIGHT, measured_node_height(&card, context, 0, area));

    let child = UiNode::new(UiNodeKind::Text, "child").width(UiDimension::Px(200));
    let child_area = child_render_area(
        area,
        &child,
        8,
        ContainerPadding {
            left: 10,
            right: 20,
            top: 0,
            bottom: 0,
        },
    );
    assert_eq!(90, child_area.width);
    assert_eq!(8, child_area.x);
}

#[test]
fn document_accordion_scroll_measurement_uses_final_typography() {
    let theme = ThemeSnapshot::dark();
    let mut context = text_context();
    context.typography = UiTreeDocumentTypography::from_theme_with_document_typography(
        &theme,
        crate::raster_host::UiTreeDocumentTypography::new()
            .with_body(UiTreeTextRoleTypography::new(10.0, 12, 0)),
    );
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 120,
        height: 160,
        scroll_y: 0.0,
    };
    let child: UiNode = Text::new("Body").text_role("body").into();
    let accordion =
        UiNode::from(Accordion::new("Details").open(true).child(child)).text(UiTextProps {
            role: "html-accordion".to_owned(),
            ..UiTextProps::default()
        });

    assert_eq!(24, measured_node_height(&accordion, context, 0, area));

    let closed = UiNode::from(
        Accordion::new("Details")
            .open(false)
            .child(Text::new("Body").text_role("body")),
    )
    .text(UiTextProps {
        role: "html-accordion".to_owned(),
        ..UiTextProps::default()
    });

    assert_eq!(12, measured_node_height(&closed, context, 0, area));
}

#[test]
fn measurement_covers_incremental_absolute_row_scroll_image_and_padding_paths() {
    use crate::test_assert::KucTestExpect;
    use katana_ui_core::render_model::{
        UiCommonProps, UiEdgeInsets, UiImageSurfaceProps, UiPosition,
    };

    let context = text_context();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 120,
        height: 80,
        scroll_y: 0.0,
    };
    let column = UiNode::new(UiNodeKind::Column, "").child(UiNode::new(UiNodeKind::Text, "row"));
    assert!(can_render_children_incrementally(&column));
    let hover = column.clone().visual_role(UiVisualRole::HoverSurface);
    assert!(!can_render_children_incrementally(&hover));

    let absolute = UiNode::new(UiNodeKind::Button, "overlay").position(UiPosition::Absolute);
    let stack = UiNode::new(UiNodeKind::Stack, "").child(absolute);
    assert!(can_render_partial_media_frame_stack(&stack));
    assert!(!can_render_children_incrementally(&stack));

    let row = UiNode::new(UiNodeKind::Row, "")
        .child(UiNode::new(UiNodeKind::Button, "left"))
        .child(UiNode::new(UiNodeKind::Toggle, "right"));
    assert_eq!(TEXT_HEIGHT, measured_node_height(&row, context, 0, area));
    let scroll = UiNode::new(UiNodeKind::ScrollArea, "");
    assert_eq!(0, measured_node_height(&scroll, context, 0, area));

    let image = UiImageSurfaceProps::new("image", 3, 5, vec![0xff; 3 * 5 * 4])
        .kuc_expect("test image must be valid");
    let image_node = UiNode::new(UiNodeKind::ImageSurface, "").image_surface(image);
    assert_eq!(5, measured_node_height(&image_node, context, 0, area));

    let padded = UiNode::new(UiNodeKind::Card, "Card")
        .common(
            UiCommonProps::default()
                .padding(UiEdgeInsets::axis(UiDimension::Px(3), UiDimension::Px(4))),
        )
        .child(UiNode::new(UiNodeKind::Text, "body"));
    assert_eq!(3, ContainerPadding::from_node(&padded).left);
    assert_eq!(4, ContainerPadding::from_node(&padded).top);
    assert!(measured_node_height(&padded, context, 0, area) > TEXT_HEIGHT);
    assert_eq!(0, container_gap(&padded));
    assert_padded_card_render_area(area, &padded);
}

fn assert_padded_card_render_area(area: UiTreeRenderArea, padded: &UiNode) {
    assert_eq!(
        0,
        child_render_area(area, padded, 0, ContainerPadding::from_node(padded)).x
    );
}

#[test]
fn grid_measurement_uses_viewport_then_total_height_without_incremental_children() {
    let context = text_context();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 120,
        height: 80,
        scroll_y: 0.0,
    };
    let viewport_grid = UiNode::new(UiNodeKind::Grid, "").grid(UiGridProps {
        total_height: 90,
        viewport: UiGridViewport::new(120, 24),
        ..UiGridProps::default()
    });
    let total_grid = UiNode::new(UiNodeKind::Grid, "").grid(UiGridProps {
        total_height: 90,
        ..UiGridProps::default()
    });

    assert_eq!(24, measured_node_height(&viewport_grid, context, 0, area));
    assert_eq!(90, measured_node_height(&total_grid, context, 0, area));
    assert!(!can_render_children_incrementally(&viewport_grid));
}

fn text_context() -> UiTreeTextContext<'static> {
    let theme = ThemeSnapshot::dark();
    UiTreeTextContext {
        text: text_renderer("body"),
        export_text: text_renderer("body"),
        code_text: text_renderer("code"),
        palette: UiTreeCanvasPalette::from_theme(&theme),
        typography: UiTreeDocumentTypography::default(),
    }
}

fn text_renderer(role: &str) -> &'static TextRenderer {
    let facade = Box::leak(Box::new(UiCoreFacade::default()));
    Box::leak(Box::new(TextRenderer::load(facade, role)))
}
