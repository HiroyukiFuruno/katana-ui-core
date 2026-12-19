use super::*;

#[test]
fn surface_host_document_typography_shares_raster_and_node_hit_metrics() {
    let document_typography = UiTreeDocumentTypography::new()
        .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.5, 23.0, 18.5))
        .with_heading_1_baseline(UiTreeTextRoleBaselineTypography::new(24.75, 40.0, 30.0));
    let body: UiNode = Text::new("WWWW").text_role("body").into();
    let heading: UiNode = Text::new("WWWW").text_role("heading").into();
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(body.stable_node_id(UiNodeId::new("body")))
        .child(heading.stable_node_id(UiNodeId::new("heading")));
    let host =
        UiTreeSurfaceHost::with_document_typography(ThemeSnapshot::dark(), document_typography);
    let mut canvas = Canvas::new(TEST_AREA_WIDTH, TEST_AREA_HEIGHT, 0);

    host.render(&mut canvas, &root, test_area());
    let hits = host.document_node_hits(&root, test_area());
    let body_hit = hits
        .iter()
        .find(|hit| hit.node_id.as_str() == "body")
        .kuc_expect("body node hit");
    let heading_hit = hits
        .iter()
        .find(|hit| hit.node_id.as_str() == "heading")
        .kuc_expect("heading node hit");

    assert_eq!(23, body_hit.rect.height);
    assert_eq!(23, heading_hit.rect.y);
    assert_eq!(40, heading_hit.rect.height);
    assert!(non_background_width(&canvas, 0, 23) > 0);
    assert!(non_background_width(&canvas, 23, 63) > non_background_width(&canvas, 0, 23));
}

#[test]
fn surface_host_action_hits_advance_fractional_text_cursor_without_rounding_each_node() {
    let document_typography = UiTreeDocumentTypography::new()
        .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5));
    let first: UiNode = Text::new("First")
        .text_role("body")
        .host_action(UiHostActionSpec::command("first", "First"))
        .into();
    let second: UiNode = Text::new("Second")
        .text_role("body")
        .text_spans(vec![UiTextSpan {
            text: "Second".to_owned(),
            style: Default::default(),
            link_target: "https://example.test/second".to_owned(),
        }])
        .into();
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(first)
        .child(second);
    let host =
        UiTreeSurfaceHost::with_document_typography(ThemeSnapshot::dark(), document_typography);

    let hits = host.document_host_action_hits(&root, test_area());
    let second = hits
        .iter()
        .find(|hit| hit.action.action_id == "ui.link.open")
        .kuc_expect("second linked text action hit");

    assert_eq!(31, second.rect.y);
}

#[test]
fn surface_host_action_hits_keep_fractional_cursor_across_non_text_siblings() {
    let document_typography = UiTreeDocumentTypography::new()
        .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5));
    let first: UiNode = Text::new("First").text_role("body").into();
    let input: UiNode =
        UiNode::from(Input::new("Query")).host_action(UiHostActionSpec::command("query", "Query"));
    let accordion = UiNode::from(Accordion::new("Details").open(false));
    let trailing: UiNode = Text::new("Trailing")
        .text_role("body")
        .host_action(UiHostActionSpec::command("trailing", "Trailing"))
        .into();
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(first)
        .child(input)
        .child(accordion)
        .child(trailing);
    let host =
        UiTreeSurfaceHost::with_document_typography(ThemeSnapshot::dark(), document_typography);

    let hits = host.document_host_action_hits(&root, test_area());
    let query = hits
        .iter()
        .find(|hit| hit.action.action_id == "query")
        .kuc_expect("input action hit");
    let disclosure = hits
        .iter()
        .find(|hit| hit.action.action_id == "ui.disclosure.toggle")
        .kuc_expect("accordion action hit");
    let trailing = hits
        .iter()
        .find(|hit| hit.action.action_id == "trailing")
        .kuc_expect("trailing action hit");

    assert_eq!(31, query.rect.y);
    assert_eq!(51, disclosure.rect.y);
    assert_eq!(71, trailing.rect.y);
}

#[test]
fn surface_host_document_typography_keeps_sub_legacy_line_heights_in_action_layout() {
    let document_typography =
        UiTreeDocumentTypography::new().with_body(UiTreeTextRoleTypography::new(10.0, 12, 0));
    let root = sub_legacy_action_root();
    let host =
        UiTreeSurfaceHost::with_document_typography(ThemeSnapshot::dark(), document_typography);
    let action_hits = host.document_host_action_hits(&root, test_area());
    let node_hits = host.document_node_hits(&root, test_area());
    let body_action = action_hits
        .iter()
        .find(|hit| hit.action.action_id == "body")
        .kuc_expect("body action hit");
    let accordion_action = action_hits
        .iter()
        .find(|hit| hit.action.action_id == "ui.disclosure.toggle")
        .kuc_expect("accordion action hit");
    let child_action = action_hits
        .iter()
        .find(|hit| hit.action.action_id == "child")
        .kuc_expect("accordion child action hit");
    let body_node = node_hits
        .iter()
        .find(|hit| hit.node_id.as_str() == "body")
        .kuc_expect("body node hit");
    let child_node = node_hits
        .iter()
        .find(|hit| hit.node_id.as_str() == "child")
        .kuc_expect("accordion child node hit");

    assert_eq!(12, body_action.rect.height);
    assert_eq!(12, accordion_action.rect.y);
    assert_eq!(12, accordion_action.rect.height);
    assert_eq!(24, child_action.rect.y);
    assert_eq!(12, child_action.rect.height);
    assert_eq!(body_action.rect, body_node.rect);
    assert_eq!(child_action.rect, child_node.rect);
}

pub(super) fn test_area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: TEST_AREA_WIDTH,
        height: TEST_AREA_HEIGHT,
        scroll_y: 0.0,
    }
}
