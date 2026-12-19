use super::*;

#[test]
fn centered_fixed_row_uses_fractional_child_offset_for_draw_and_hits() {
    let host = host();
    let root = centered_row(action_text("body", "child", "WWWW"));
    let empty_root = centered_row(empty_text("body"));
    let start_root = start_row(action_text("body", "start-child", "WWWW"));
    let empty_start_root = start_row(empty_text("body"));
    let area = area();
    let mut canvas = Canvas::new_scaled(AREA_WIDTH, AREA_HEIGHT, 2.0, 0);
    let mut empty_canvas = Canvas::new_scaled(AREA_WIDTH, AREA_HEIGHT, 2.0, 0);
    let mut start_canvas = Canvas::new_scaled(AREA_WIDTH, AREA_HEIGHT, 2.0, 0);
    let mut empty_start_canvas = Canvas::new_scaled(AREA_WIDTH, AREA_HEIGHT, 2.0, 0);

    host.render(&mut canvas, &root, area);
    host.render(&mut empty_canvas, &empty_root, area);
    host.render(&mut start_canvas, &start_root, area);
    host.render(&mut empty_start_canvas, &empty_start_root, area);
    let nodes = host.document_node_hits(&root, area);
    let actions = host.document_host_action_hits(&root, area);
    let row = node_hit(&nodes, "row");
    let child = node_hit(&nodes, "child");
    let row_action = action_hit(&actions, "row");
    let child_action = action_hit(&actions, "child");

    assert_eq!(0, row.rect.y);
    assert_eq!(ROW_HEIGHT, row.rect.height);
    assert_eq!(row.rect, row_action.rect);
    assert_eq!(3, child.rect.y);
    assert_eq!(22, child.rect.height);
    assert_eq!(child.rect, child_action.rect);
    assert_eq!(
        7,
        glyph_bounds(&canvas, &empty_canvas)
            .0
            .saturating_sub(glyph_bounds(&start_canvas, &empty_start_canvas).0),
        "2x canvas must retain the 3.5px logical center offset"
    );
}

#[test]
fn centered_row_clamps_large_child_and_keeps_short_child_centered() {
    let host = host();
    let short = centered_row(action_text("body", "short", "short").height(UiDimension::px(10)));
    let large = centered_row(action_text("body", "large", "large\nchild"));

    let short_hits = host.document_node_hits(&short, area());
    let large_hits = host.document_node_hits(&large, area());
    let large_actions = host.document_host_action_hits(&large, area());
    let short_hit = node_hit(&short_hits, "short");
    let large_hit = node_hit(&large_hits, "large");

    assert_eq!(9, short_hit.rect.y);
    assert_eq!(10, short_hit.rect.height);
    assert_eq!(0, large_hit.rect.y);
    assert_eq!(ROW_HEIGHT, large_hit.rect.height);
    assert_eq!(large_hit.rect, action_hit(&large_actions, "large").rect);
}

#[test]
fn fixed_start_row_keeps_existing_child_origin() {
    let host = host();
    let child = action_text("body", "child", "WWWW");
    let row: UiNode = Row::new().child(child).into();
    let row = row.height(UiDimension::px(ROW_HEIGHT as u16));

    let hits = host.document_node_hits(&row, area());
    let child_hit = node_hit(&hits, "child");

    assert_eq!(0, child_hit.rect.y);
    assert_eq!(BODY_LINE_BOX_HEIGHT as usize, child_hit.rect.height);
}

#[test]
fn legacy_center_row_keeps_existing_start_origin_and_row_hit_height() {
    let host = UiTreeSurfaceHost::new(ThemeSnapshot::dark());
    let centered = centered_row(action_text("body", "child", "WWWW"));
    let start = start_row(action_text("body", "start-child", "WWWW"))
        .stable_node_id(UiNodeId::new("start-row"))
        .host_action(UiHostActionSpec::command("start-row", "start-row"));
    let centered_nodes = host.document_node_hits(&centered, area());
    let centered_actions = host.document_host_action_hits(&centered, area());
    let start_nodes = host.document_node_hits(&start, area());
    let start_actions = host.document_host_action_hits(&start, area());

    assert_eq!(0, node_hit(&centered_nodes, "child").rect.y);
    assert_eq!(
        node_hit(&start_nodes, "start-child").rect.y,
        node_hit(&centered_nodes, "child").rect.y,
        "legacy Center must retain Start child placement"
    );
    assert_eq!(
        node_hit(&start_nodes, "start-row").rect.height,
        node_hit(&centered_nodes, "row").rect.height,
        "legacy Center must retain Start row hit height"
    );
    assert_eq!(
        action_hit(&start_actions, "start-row").rect.height,
        action_hit(&centered_actions, "row").rect.height,
    );
}

#[test]
fn centered_row_encloses_fractional_start_in_its_node_and_action_hits() {
    let host = host();
    let leading: UiNode = Text::new("Heading").text_role("heading").into();
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(leading)
        .child(centered_row(action_text("body", "child", "WWWW")));
    let nodes = host.document_node_hits(&root, area());
    let actions = host.document_host_action_hits(&root, area());
    let row = node_hit(&nodes, "row");
    let child = node_hit(&nodes, "child");

    assert_eq!(31, row.rect.y);
    assert_eq!(29, row.rect.height);
    assert_eq!(row.rect, action_hit(&actions, "row").rect);
    assert_eq!(35, child.rect.y);
    assert_eq!(21, child.rect.height);
}

pub(super) fn centered_row(child: UiNode) -> UiNode {
    let row: UiNode = Row::new().align(Alignment::Center).child(child).into();
    row.height(UiDimension::px(ROW_HEIGHT as u16))
        .stable_node_id(UiNodeId::new("row"))
        .host_action(UiHostActionSpec::command("row", "row"))
}

pub(super) fn start_row(child: UiNode) -> UiNode {
    let row: UiNode = Row::new().child(child).into();
    row.height(UiDimension::px(ROW_HEIGHT as u16))
}

pub(super) fn action_text(role: &str, id: &str, value: &str) -> UiNode {
    let node: UiNode = Text::new(value)
        .text_role(role)
        .host_action(UiHostActionSpec::command(id, id))
        .into();
    node.stable_node_id(UiNodeId::new(id))
}

pub(super) fn node_hit<'a>(
    hits: &'a [super::super::UiTreeNodeHit],
    id: &str,
) -> &'a super::super::UiTreeNodeHit {
    hits.iter()
        .find(|hit| hit.node_id.as_str() == id)
        .kuc_expect("row alignment node hit")
}

pub(super) fn action_hit<'a>(
    hits: &'a [super::super::UiTreeHostActionHit],
    action_id: &str,
) -> &'a super::super::UiTreeHostActionHit {
    hits.iter()
        .find(|hit| hit.action.action_id == action_id)
        .kuc_expect("row alignment action hit")
}
