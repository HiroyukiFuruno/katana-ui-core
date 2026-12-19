use super::ui_tree_canvas_hit_scroll_scenario::{
    assert_scrolled_hit, assert_scrolled_render, scrolled_area, scrolled_root,
};

use super::*;

use crate::test_assert::KucTestExpect;

#[test]
fn scroll_area_document_hit_rects_include_offscreen_children_without_viewport_clip() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 120,
            viewport_height: 20,
            content_height: 60,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .child(
                    UiNode::from(Button::new("first"))
                        .width(UiDimension::px(80))
                        .height(UiDimension::px(20))
                        .host_action(UiHostActionSpec::command("first", "first")),
                )
                .child(
                    UiNode::from(Button::new("second"))
                        .width(UiDimension::px(80))
                        .height(UiDimension::px(20))
                        .host_action(UiHostActionSpec::command("second", "second")),
                )
                .child(
                    UiNode::from(Button::new("third"))
                        .width(UiDimension::px(80))
                        .height(UiDimension::px(20))
                        .host_action(UiHostActionSpec::command("third", "third")),
                ),
        );
    let area = UiTreeRenderArea {
        x: 4,
        y: 8,
        width: 120,
        height: 20,
        scroll_y: 0.0,
    };

    let clipped = renderer.host_action_hit_rects(&root, area);
    let document = renderer.document_host_action_hit_rects(&root, area);

    assert_eq!(vec!["first"], action_ids(&clipped));
    assert_eq!(vec!["first", "second", "third"], action_ids(&document));
    assert_eq!(8, document[0].rect.y);
    assert_eq!(28, document[1].rect.y);
    assert_eq!(48, document[2].rect.y);
}

#[test]
fn explicit_button_width_is_used_for_row_slot_layout() {
    let root = UiNode::from(
        Row::new()
            .child(
                UiNode::from(Button::new("left"))
                    .width(UiDimension::px(36))
                    .height(UiDimension::px(20))
                    .host_action(UiHostActionSpec::command("left", "left")),
            )
            .child(
                UiNode::from(Button::new("right"))
                    .width(UiDimension::px(44))
                    .height(UiDimension::px(20))
                    .host_action(UiHostActionSpec::command("right", "right")),
            ),
    );
    assert_eq!(
        UiDimension::Px(36),
        root.children()[0].props().common.width,
        "first button width should be explicitly set"
    );
    assert_eq!(
        UiDimension::Px(44),
        root.children()[1].props().common.width,
        "second button width should be explicitly set"
    );

    let hits = UiTreeHostActionHitCollector::collect(
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 240,
            height: 80,
            scroll_y: 0.0,
        },
    );

    assert_eq!(2, hits.len());
    assert_eq!(0, hits[0].rect.x);
    assert_eq!(36, hits[1].rect.x);
    assert_eq!(44, hits[1].rect.width);
}

#[path = "ui_tree_canvas_hit_scroll_tests/hit_area_origin.rs"]
mod hit_area_origin;
