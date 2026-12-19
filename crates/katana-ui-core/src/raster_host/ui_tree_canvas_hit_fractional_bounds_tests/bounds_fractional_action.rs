use super::*;

#[test]
fn fractional_heading_bounds_include_the_last_scaled_paint_row_for_node_and_action() {
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(heading("leading"))
        .child(action_heading("target"));
    let (node, action) = target_bounds(&root, "target");

    assert_eq!(FRACTIONAL_TOP, node.rect.y);
    assert_eq!(FRACTIONAL_HEIGHT, node.rect.height);
    assert_eq!(node.rect, action.rect);
    assert!(node.rect.y * RETINA_SCALE <= 63);
    assert!((node.rect.y + node.rect.height) * RETINA_SCALE > 63);
}

#[test]
fn fractional_two_line_body_bounds_include_hover_surface_end_without_changing_advance() {
    let root = UiNode::new(UiNodeKind::Column, "")
        .common(UiCommonProps::default().padding(UiEdgeInsets {
            top: UiDimension::px(ROOT_PADDING_TOP),
            ..UiEdgeInsets::default()
        }))
        .child(heading("leading"))
        .child(UiNode::from(Spacer::new("")).height(UiDimension::px(SPACER_HEIGHT)))
        .child(action_body("target"));
    let (node, action) = target_bounds(&root, "target");

    assert_eq!(TWO_LINE_TOP, node.rect.y);
    assert_eq!(TWO_LINE_HEIGHT, node.rect.height);
    assert_eq!(node.rect, action.rect);
}

#[test]
fn explicit_document_text_height_expands_only_its_fractional_hit_boundary() {
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(heading("leading"))
        .child(action_heading("target").height(UiDimension::px(ONE_PIXEL_HEIGHT)))
        .child(heading("following"));
    let (node, action) = target_bounds(&root, "target");

    assert_eq!(FRACTIONAL_TOP, node.rect.y);
    assert_eq!(2, node.rect.height);
    assert_eq!(node.rect, action.rect);
    assert_eq!(
        FRACTIONAL_TOP + ONE_PIXEL_HEIGHT as usize,
        node_hit(&root, "following").rect.y,
        "the requested logical height must keep the following origin unchanged"
    );
}

#[test]
fn integer_two_line_body_keeps_its_existing_hit_height() {
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(UiNode::from(Spacer::new("")).height(UiDimension::px(INTEGER_TOP)))
        .child(action_body("target"));
    let (node, action) = target_bounds(&root, "target");

    assert_eq!(INTEGER_TOP as usize, node.rect.y);
    assert_eq!(INTEGER_HEIGHT, node.rect.height);
    assert_eq!(node.rect, action.rect);
}

#[test]
fn legacy_text_bounds_include_the_last_fractional_hover_background_row() {
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(heading("leading"))
        .child(
            UiNode::from(Text::new("legacy").text_role("legacy"))
                .stable_node_id(UiNodeId::new("target"))
                .interaction(UiInteractionState {
                    hovered: true,
                    ..UiInteractionState::default()
                })
                .host_action(UiHostActionSpec::command("target", "target")),
        );
    let (node, action) = target_bounds(&root, "target");
    let mut canvas = Canvas::new(AREA_WIDTH, AREA_HEIGHT, 0);
    renderer().render(&mut canvas, &root, area());

    assert_eq!(FRACTIONAL_TOP, node.rect.y);
    assert_eq!(LEGACY_FRACTIONAL_TEXT_HEIGHT, node.rect.height);
    assert_eq!(node.rect, action.rect);
    assert_ne!(
        0,
        canvas.pixels()[LEGACY_LAST_HOVER_ROW * canvas.width() + AREA_WIDTH - 1],
        "legacy hover background must remain inside its action hit"
    );
    assert_eq!(
        LEGACY_INTEGER_TEXT_HEIGHT,
        renderer().document_node_hit_rects(
            &UiNode::from(Text::new("legacy").text_role("legacy"))
                .stable_node_id(UiNodeId::new("integer")),
            area(),
        )[0]
        .rect
        .height,
    );
}

#[test]
fn absolute_document_text_keeps_the_fractional_container_origin_in_its_bounds() {
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: AREA_WIDTH as u32,
            viewport_height: AREA_HEIGHT as u32,
            content_height: AREA_HEIGHT as u32,
            offset_y: ONE_PIXEL_HEIGHT as u32,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .child(heading("leading"))
                .child(
                    UiNode::from(
                        Stack::new().child(action_heading("target").position(UiPosition::Absolute)),
                    )
                    .height(UiDimension::px(AREA_HEIGHT as u16)),
                ),
        );
    let (node, action) = target_bounds(&root, "target");

    assert_eq!(FRACTIONAL_TOP, node.rect.y);
    assert_eq!(FRACTIONAL_HEIGHT, node.rect.height);
    assert_eq!(node.rect, action.rect);
}

pub(super) fn heading(id: &str) -> UiNode {
    UiNode::from(Text::new("Heading").text_role("heading")).stable_node_id(UiNodeId::new(id))
}

pub(super) fn action_heading(id: &str) -> UiNode {
    UiNode::from(Text::new("Heading").text_role("heading"))
        .stable_node_id(UiNodeId::new(id))
        .host_action(UiHostActionSpec::command(id, id))
}

pub(super) fn action_body(id: &str) -> UiNode {
    UiNode::from(
        Text::new("First document row.\nSecond document row.")
            .text_role("body")
            .wrap(UiTextWrapMode::Wrap),
    )
    .stable_node_id(UiNodeId::new(id))
    .host_action(UiHostActionSpec::command(id, id))
}

pub(super) fn target_bounds(root: &UiNode, target: &str) -> (UiTreeNodeHit, UiTreeHostActionHit) {
    let renderer = renderer();
    let node = node_hit(root, target);
    let action = renderer
        .document_host_action_hit_rects(root, area())
        .into_iter()
        .find(|hit| hit.action.action_id == target)
        .kuc_expect("target action hit");
    (node, action)
}
