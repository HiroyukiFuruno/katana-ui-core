use super::*;
use katana_ui_core::render_model::UiCommonProps;

#[test]
fn default_and_nested_metrics_cover_unrequested_control_dimensions() {
    let child = UiNode::new(UiNodeKind::Text, "child").height(UiDimension::Px(37));
    let frame = UiNode::new(UiNodeKind::Stack, "").child(child);
    assert_eq!(37, frame_height(&frame));
    assert_eq!(
        TEXT_HEIGHT,
        frame_height(&UiNode::new(UiNodeKind::Stack, ""))
    );

    let button = UiNode::new(UiNodeKind::Button, "button");
    assert_eq!((BUTTON_DRAW_WIDTH, TEXT_HEIGHT), button_dimensions(&button));
    assert_eq!(BUTTON_SLOT_WIDTH, button_slot_width(&button));
    assert_eq!(BUTTON_SLOT_WIDTH, slot_width(&button));

    let explicit = UiNode::new(UiNodeKind::Button, "explicit").width(UiDimension::Px(42));
    assert_eq!(42, button_slot_width(&explicit));
    let hover = UiNode::new(UiNodeKind::Stack, "")
        .visual_role(UiVisualRole::HoverSurface)
        .child(explicit);
    assert_eq!(42, slot_width(&hover));

    let text = UiNode::new(UiNodeKind::Text, "text");
    assert_eq!(26, child_container_x(&text, 10));
    let row = UiNode::new(UiNodeKind::Row, "");
    assert_eq!(10, child_container_x(&row, 10));
    let card_default = UiNode::new(UiNodeKind::Card, "Card");
    let card_unindented = card_default
        .clone()
        .common(UiCommonProps::default().child_indent(0));
    let card_custom = card_default
        .clone()
        .common(UiCommonProps::default().child_indent(24));
    assert_eq!(10 + INDENT, child_container_x(&card_default, 10));
    assert_eq!(10, child_container_x(&card_unindented, 10));
    assert_eq!(34, child_container_x(&card_custom, 10));
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 100,
        height: 40,
        scroll_y: 0.0,
    };
    assert_eq!(
        90,
        remaining_width(area, child_container_x(&card_unindented, 10))
    );
    assert_eq!(
        66,
        remaining_width(area, child_container_x(&card_custom, 10))
    );
}

#[test]
fn metrics_use_progress_slot_and_empty_container_fallbacks() {
    let progress = UiNode::new(UiNodeKind::ProgressBar, "progress");
    assert_eq!(
        crate::raster_host::ui_tree_canvas_progress::progress_dimensions(&progress).0,
        slot_width(&progress)
    );

    let empty_row = UiNode::new(UiNodeKind::Row, "");
    let empty_column = UiNode::new(UiNodeKind::Column, "");
    assert_eq!(73, control_row_width(&empty_row, 73));
    assert_eq!(29, control_row_height(&empty_column, 29));
}

#[test]
fn metrics_cover_absolute_row_column_image_and_scroll_boundaries() {
    assert_absolute_metrics();
    assert_row_and_column_metrics();
    assert_image_and_scroll_metrics();
}

fn assert_absolute_metrics() {
    use katana_ui_core::render_model::{UiEdgeInsets, UiPosition};
    let absolute = UiNode::new(UiNodeKind::Button, "absolute")
        .width(UiDimension::Px(CHILD_WIDTH))
        .height(UiDimension::Px(CHILD_HEIGHT_PX))
        .margin(UiEdgeInsets {
            top: UiDimension::Px(2),
            right: UiDimension::Px(RIGHT_INSET),
            bottom: UiDimension::Px(BOTTOM_INSET),
            left: UiDimension::Px(LEFT_INSET),
        })
        .position(UiPosition::Absolute);
    let rect = absolute_child_rect(PARENT_X, PARENT_Y, 100, PARENT_HEIGHT, &absolute);
    assert_eq!(75, rect.x);
    assert_eq!(53, rect.y);

    let parent = UiNode::new(UiNodeKind::Stack, "").child(absolute.clone());
    assert!(has_absolute_child(&parent));
    assert!(is_absolute(&absolute));
    assert_eq!(3, row_indent(&absolute));
}

fn assert_row_and_column_metrics() {
    use katana_ui_core::render_model::UiCommonProps;
    let row = UiNode::new(UiNodeKind::Row, "")
        .common(UiCommonProps::default().gap(UiDimension::Px(CHILD_GAP)))
        .child(
            UiNode::new(UiNodeKind::Button, "first")
                .width(UiDimension::Px(SIBLING_WIDTH))
                .height(UiDimension::Px(SIBLING_HEIGHT)),
        )
        .child(UiNode::new(UiNodeKind::Checkbox, "second"));
    assert_eq!(41, control_row_width(&row, 1));
    assert_eq!(TEXT_HEIGHT, control_row_height(&row, 1));

    let column = UiNode::new(UiNodeKind::Column, "")
        .common(UiCommonProps::default().gap(UiDimension::Px(2)))
        .child(row.clone())
        .child(UiNode::new(UiNodeKind::Text, "wide"));
    assert_eq!(56, control_row_width(&column, 1));
    assert!(control_row_height(&column, 1) > TEXT_HEIGHT);

    assert!(should_draw_container_label(&UiNode::new(
        UiNodeKind::Card,
        "Card"
    )));
    assert!(!should_draw_container_label(&UiNode::new(
        UiNodeKind::Stack,
        "Stack"
    )));
}

fn assert_image_and_scroll_metrics() {
    use katana_ui_core::render_model::UiImageSurfaceProps;
    let image = UiImageSurfaceProps::new("image", IMAGE_WIDTH, 2, vec![0xff; 4 * 2 * 4])
        .expect("test image must be valid");
    let image_node = UiNode::new(UiNodeKind::ImageSurface, "").image_surface(image);
    assert_eq!(2, child_height(&image_node));
    assert_eq!(0, dimension_px(&UiDimension::Percent(50)));
    assert_eq!(
        1,
        remaining_width(
            UiTreeRenderArea {
                x: 4,
                y: 0,
                width: 8,
                height: 1,
                scroll_y: 0.0,
            },
            20,
        )
    );
    let area = UiTreeRenderArea {
        x: 2,
        y: AREA_Y,
        width: AREA_WIDTH,
        height: AREA_HEIGHT,
        scroll_y: SCROLL_OFFSET,
    };
    assert_eq!(
        5,
        render_origin_y(&UiNode::new(UiNodeKind::Stack, ""), area)
    );
    assert_eq!(
        9,
        render_origin_y(&UiNode::new(UiNodeKind::ScrollArea, ""), area)
    );
}

const CHILD_WIDTH: u16 = 30;
const CHILD_HEIGHT_PX: u16 = 10;
const RIGHT_INSET: u16 = 5;
const BOTTOM_INSET: u16 = 7;
const LEFT_INSET: u16 = 3;
const PARENT_X: usize = 10;
const PARENT_Y: usize = 20;
const AREA_WIDTH: usize = 20;
const AREA_HEIGHT: usize = 10;
const PARENT_HEIGHT: usize = 50;
const SIBLING_HEIGHT: u16 = 11;
const IMAGE_WIDTH: u32 = 4;
const AREA_Y: usize = 9;
const SCROLL_OFFSET: f32 = 4.0;
const CHILD_GAP: u16 = 3;
const SIBLING_WIDTH: u16 = 10;
