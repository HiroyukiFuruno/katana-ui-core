use super::super::UiTreeSurfaceHost;

use super::*;

const NESTED_SCROLL_VIEWPORT_WIDTH: u32 = 120;

const NESTED_SCROLL_VIEWPORT_HEIGHT: u32 = 20;

const NESTED_SCROLL_CONTENT_HEIGHT: u32 = 40;

const NESTED_SCROLL_POINTER_X: f32 = 60.0;

const NESTED_SCROLL_POINTER_Y: f32 = 10.0;

#[test]
fn fixed_height_incremental_scroll_container_stops_child_hit_collection_at_its_bottom() {
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 120,
            viewport_height: 40,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .height(UiDimension::px(10))
                .child(
                    UiNode::from(Button::new("visible"))
                        .height(UiDimension::px(10))
                        .host_action(UiHostActionSpec::command("visible", "visible")),
                )
                .child(
                    UiNode::from(Button::new("clipped"))
                        .height(UiDimension::px(10))
                        .host_action(UiHostActionSpec::command("clipped", "clipped")),
                ),
        );
    let hits = UiTreeHostActionHitCollector::collect(
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 120,
            height: 40,
            scroll_y: 0.0,
        },
    );
    assert_eq!(vec!["visible"], action_ids(&hits));
}

#[test]
fn automatic_scroll_container_stops_hits_at_the_viewport_without_content_height() {
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 120,
            viewport_height: 40,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .child(
                    UiNode::from(Button::new("visible"))
                        .height(UiDimension::px(40))
                        .host_action(UiHostActionSpec::command("visible", "visible")),
                )
                .child(
                    UiNode::from(Button::new("outside viewport"))
                        .height(UiDimension::px(40))
                        .host_action(UiHostActionSpec::command("outside", "outside")),
                ),
        );
    let hits = UiTreeHostActionHitCollector::collect(
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 120,
            height: 40,
            scroll_y: 0.0,
        },
    );
    assert_eq!(vec!["visible"], action_ids(&hits));
    assert_eq!(40, hits[0].rect.height);
}

#[test]
fn viewport_interaction_hits_preserve_a_nonzero_horizontal_origin() {
    let root = UiNode::from(Button::new("embedded"))
        .height(UiDimension::px(20))
        .host_action(UiHostActionSpec::command("embedded", "embedded"));
    let area = UiTreeRenderArea {
        x: 10,
        y: 0,
        width: 120,
        height: 20,
        scroll_y: 0.0,
    };
    let host = UiTreeSurfaceHost::new(ThemeSnapshot::dark());
    let (actions, nodes) = host.viewport_interaction_hits(&root, area);
    assert_eq!(10, actions[0].rect.x);
    assert_eq!(10, nodes[0].rect.x);
    assert!(actions[0].rect.contains_point(15.0, 10.0));
    assert!(nodes[0].rect.contains_point(15.0, 10.0));
}

#[test]
fn nested_viewport_scroll_hit_collection_reports_the_inner_visited_nodes() {
    let mut column = UiNode::new(UiNodeKind::Column, "");
    for index in 0..1_000 {
        column = column.child(
            UiNode::from(Button::new(format!("button-{index}")))
                .height(UiDimension::px(40))
                .host_action(UiHostActionSpec::command(
                    format!("button-{index}"),
                    "button",
                )),
        );
    }
    let inner = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 120,
            viewport_height: 40,
            content_height: 40_000,
            ..UiScrollAreaProps::default()
        })
        .child(column);
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 120,
            viewport_height: 40,
            content_height: 40,
            ..UiScrollAreaProps::default()
        })
        .child(inner);

    let (hits, visited_node_count) = UiTreeHostActionHitCollector::collect_with_visit_count(
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 120,
            height: 40,
            scroll_y: 0.0,
        },
    );

    assert_eq!(vec!["button-0"], action_ids(&hits));
    assert!(
        (3..10).contains(&visited_node_count),
        "nested viewport traversal must propagate its counted nodes without visiting the tail; visited={visited_node_count}"
    );
}

#[path = "ui_tree_canvas_hit_scroll_boundary_tests/at_does_interaction.rs"]
mod at_does_interaction;
