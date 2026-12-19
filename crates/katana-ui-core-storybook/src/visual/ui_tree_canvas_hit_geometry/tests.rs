const HIT_AREA_HEIGHT: usize = 40;
const HIT_SCROLL_Y: f32 = 3.5;
const HIT_RECT_Y: usize = 5;
const HIT_RECT_SIZE: usize = 20;
const CLIP_X: usize = 10;
const CLIP_Y: usize = 20;
const CLIP_WIDTH: usize = 16;
const CLIP_HEIGHT: usize = 10;
const CLIP_PADDING: usize = 8;
const REQUESTED_WIDTH: u16 = 30;
use super::*;
use crate::test_assert::KucTestExpect;
use katana_ui_core::render_model::{UiCursor, UiHostActionPlan, UiHostActionSpec, UiNodeId};

#[test]
fn hit_geometry_covers_whitespace_duplicate_scroll_clip_and_requested_width() {
    assert_whitespace_and_duplicate_label_behavior();
    assert_scroll_hit_clipping();
    assert_requested_child_width();
}

fn assert_whitespace_and_duplicate_label_behavior() {
    assert!(whitespace_width(14.0, true) > whitespace_width(14.0, false));

    let parent = UiNode::new(UiNodeKind::Panel, "same");
    let child = UiNode::new(UiNodeKind::Text, "same");
    assert!(duplicate_panel_label(&parent, &child));
    assert!(!duplicate_panel_label(
        &parent,
        &UiNode::new(UiNodeKind::Button, "same")
    ));
}

fn assert_scroll_hit_clipping() {
    let node = UiNode::new(UiNodeKind::ScrollArea, "");
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 100,
        height: HIT_AREA_HEIGHT,
        scroll_y: HIT_SCROLL_Y,
    };
    assert_eq!(4, scroll_source_y(&node, area));

    let hit = UiTreeHostActionHit {
        action: UiHostActionPlan::new(
            UiNodeId::new("target"),
            UiHostActionSpec::command("test", "Test"),
        ),
        rect: UiTreeHitRect {
            x: 2,
            y: HIT_RECT_Y,
            width: HIT_RECT_SIZE,
            height: HIT_RECT_SIZE,
        },
        cursor: UiCursor::Pointer,
    };
    let clipped = clip_scroll_hit(
        hit.clone(),
        CLIP_X,
        CLIP_Y,
        CLIP_WIDTH,
        CLIP_HEIGHT,
        CLIP_PADDING,
    )
    .kuc_unwrap();
    assert_eq!(
        (12, 20, 14, 10),
        (
            clipped.rect.x,
            clipped.rect.y,
            clipped.rect.width,
            clipped.rect.height
        )
    );
    assert!(clip_scroll_hit(hit, 0, 0, 1, 1, 100).is_none());
}

fn assert_requested_child_width() {
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 100,
        height: HIT_AREA_HEIGHT,
        scroll_y: HIT_SCROLL_Y,
    };
    let requested = UiNode::new(UiNodeKind::Column, "").width(
        katana_ui_core::render_model::UiDimension::px(REQUESTED_WIDTH),
    );
    assert_eq!(
        30,
        child_render_area(
            area,
            &requested,
            5,
            ContainerPadding {
                left: 2,
                right: 2,
                top: 0,
                bottom: 0,
            },
        )
        .width
    );
}
