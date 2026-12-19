use super::*;

#[test]
fn interaction_target_at_does_not_visit_the_offscreen_content_tail() {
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
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 120,
            viewport_height: 40,
            content_height: 40_000,
            ..UiScrollAreaProps::default()
        })
        .child(column);

    let target = UiTreeSurfaceHost::new(ThemeSnapshot::dark())
        .interaction_target_at(
            &root,
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: 120,
                height: 40,
                scroll_y: 0.0,
            },
            60.0,
            20.0,
        )
        .expect("visible button interaction target");
    assert_eq!(
        "button-0",
        target.action.expect("visible button action").action_id
    );
    let visited_node_count = UiTreeHostActionHitCollector::viewport_interaction_visit_count();
    assert!(
        (2..10).contains(&visited_node_count),
        "interaction collection must stop before building the 1,000-child tail; visited={visited_node_count}"
    );
}

#[test]
fn interaction_target_at_keeps_a_deep_scrolled_action_after_viewport_clipping() {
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
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 120,
            viewport_height: 40,
            content_height: 40_000,
            ..UiScrollAreaProps::default()
        })
        .child(column);

    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 120,
        height: 40,
        scroll_y: 5_901.5,
    };
    let host = UiTreeSurfaceHost::new(ThemeSnapshot::dark());
    let target = host
        .interaction_target_at(&root, area, 60.0, 10.0)
        .expect("deep visible button interaction target");

    assert_eq!(
        "button-147",
        target.action.expect("deep visible button action").action_id
    );
}

#[test]
fn outer_scroll_does_not_shift_a_visible_nested_scroll_area() {
    let root = nested_scroll_root();

    let target = UiTreeSurfaceHost::new(ThemeSnapshot::dark())
        .interaction_target_at(
            &root,
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: NESTED_SCROLL_VIEWPORT_WIDTH as usize,
                height: NESTED_SCROLL_VIEWPORT_HEIGHT as usize,
                scroll_y: 0.0,
            },
            NESTED_SCROLL_POINTER_X,
            NESTED_SCROLL_POINTER_Y,
        )
        .expect("visible nested button interaction target");

    assert_eq!("first", target.action.expect("nested action").action_id);
}

pub(super) fn nested_scroll_root() -> UiNode {
    let inner = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: NESTED_SCROLL_VIEWPORT_WIDTH,
            viewport_height: NESTED_SCROLL_VIEWPORT_HEIGHT,
            content_height: NESTED_SCROLL_CONTENT_HEIGHT,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .child(
                    UiNode::from(Button::new("first"))
                        .height(UiDimension::px(NESTED_SCROLL_VIEWPORT_HEIGHT as u16))
                        .host_action(UiHostActionSpec::command("first", "first")),
                )
                .child(
                    UiNode::from(Button::new("second"))
                        .height(UiDimension::px(NESTED_SCROLL_VIEWPORT_HEIGHT as u16))
                        .host_action(UiHostActionSpec::command("second", "second")),
                ),
        );
    UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: NESTED_SCROLL_VIEWPORT_WIDTH,
            viewport_height: NESTED_SCROLL_VIEWPORT_HEIGHT,
            offset_y: NESTED_SCROLL_VIEWPORT_HEIGHT,
            content_height: NESTED_SCROLL_CONTENT_HEIGHT,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .child(
                    UiNode::new(UiNodeKind::Text, "spacer")
                        .height(UiDimension::px(NESTED_SCROLL_VIEWPORT_HEIGHT as u16)),
                )
                .child(inner),
        )
}
