use super::*;
use crate::test_assert::KucTestExpect;
use katana_ui_core::render_model::{UiCursor, UiHostActionPlan, UiHostActionSpec, UiNodeId};

const SCROLL_AREA_WIDTH: usize = 100;
const SCROLL_AREA_HEIGHT: usize = 40;
const SCROLL_OFFSET_Y: f32 = 3.5;
const CLIP_X: usize = 10;
const CLIP_Y: usize = 20;
const CLIP_WIDTH: usize = 16;
const CLIP_HEIGHT: usize = 10;
const CLIP_SCROLL_OFFSET_Y: f32 = 8.0;
const REQUESTED_WIDTH: u16 = 30;
const CHILD_X: usize = 5;
const HORIZONTAL_PADDING: usize = 2;

#[test]
fn hit_geometry_covers_duplicate_scroll_clip_and_requested_width() {
    assert_duplicate_panel_label_contract();
    let area = scroll_area();
    assert_scroll_hit_clipping(area);
    assert_requested_child_width(area);
}

fn assert_duplicate_panel_label_contract() {
    let parent = UiNode::new(UiNodeKind::Panel, "same");
    let child = UiNode::new(UiNodeKind::Text, "same");
    assert!(duplicate_panel_label(&parent, &child));
    assert!(!duplicate_panel_label(
        &parent,
        &UiNode::new(UiNodeKind::Button, "same")
    ));
}

fn scroll_area() -> UiTreeRenderArea {
    let node = UiNode::new(UiNodeKind::ScrollArea, "");
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: SCROLL_AREA_WIDTH,
        height: SCROLL_AREA_HEIGHT,
        scroll_y: SCROLL_OFFSET_Y,
    };
    assert_eq!(SCROLL_OFFSET_Y, scroll_source_y(&node, area));
    area
}

fn assert_scroll_hit_clipping(_area: UiTreeRenderArea) {
    let hit = UiTreeHostActionHit {
        action: UiHostActionPlan::new(
            UiNodeId::new("target"),
            UiHostActionSpec::command("test", "Test"),
        ),
        rect: UiTreeHitRect {
            x: 2,
            y: HIT_Y,
            width: CLIP_WIDTH + HORIZONTAL_PADDING * 2,
            height: CLIP_HEIGHT * 2,
        },
        cursor: UiCursor::Pointer,
    };
    let clipped = clip_scroll_hit(
        hit.clone(),
        CLIP_X,
        CLIP_Y,
        CLIP_WIDTH,
        CLIP_HEIGHT,
        CLIP_SCROLL_OFFSET_Y,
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
    assert!(clip_scroll_hit(hit, 0, 0, 1, 1, SCROLL_AREA_WIDTH as f32).is_none());
}

fn assert_requested_child_width(area: UiTreeRenderArea) {
    let requested = UiNode::new(UiNodeKind::Column, "").width(
        katana_ui_core::render_model::UiDimension::px(REQUESTED_WIDTH),
    );
    assert_eq!(
        usize::from(REQUESTED_WIDTH),
        child_render_area(
            area,
            &requested,
            CHILD_X,
            ContainerPadding {
                left: HORIZONTAL_PADDING,
                right: HORIZONTAL_PADDING,
                top: 0,
                bottom: 0,
            },
        )
        .width
    );
}

const HIT_Y: usize = 5;
