use super::{
    Canvas, UiTreeDocumentTypography, UiTreeRenderArea, UiTreeSurfaceHost,
    UiTreeTextRoleBaselineTypography, UiTreeTextRoleTypography,
};

use crate::test_assert::KucTestExpect;

use katana_ui_core::atom::{Input, Text};

use katana_ui_core::layout::{ScrollArea, ScrollAxis};

use katana_ui_core::molecule::Accordion;

use katana_ui_core::render_model::{
    UiDimension, UiHostActionSpec, UiNode, UiNodeId, UiNodeKind, UiTextProps, UiTextSpan,
};

use katana_ui_core::theme::ThemeSnapshot;

const TEST_AREA_WIDTH: usize = 240;

const TEST_AREA_HEIGHT: usize = 80;

#[test]
fn document_scroll_keeps_explicit_text_height_for_semantic_hit() {
    let document_typography = UiTreeDocumentTypography::new()
        .with_body_baseline(UiTreeTextRoleBaselineTypography::new(14.0, 21.0, 12.5));
    let description: UiNode = Text::new("Windows native body").text_role("body").into();
    let description_common = description
        .props()
        .common
        .clone()
        .semantic_node_id("sample-description");
    let description = description
        .common(description_common)
        .width(UiDimension::Px(1187))
        .height(UiDimension::Px(42))
        .stable_node_id(UiNodeId::new("sample-description-rendered"));
    let content = UiNode::new(UiNodeKind::Column, "").child(description);
    let root: UiNode = ScrollArea::new()
        .axis(ScrollAxis::Vertical)
        .viewport(1187, 2225)
        .content_extent(1187, 2225)
        .child(content)
        .into();
    let host =
        UiTreeSurfaceHost::with_document_typography(ThemeSnapshot::dark(), document_typography);

    let hit = host
        .document_node_hits(
            &root,
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: 1187,
                height: 2225,
                scroll_y: 0.0,
            },
        )
        .into_iter()
        .find(|hit| {
            hit.semantic_node_id
                .as_ref()
                .is_some_and(|id| id.as_str() == "sample-description")
        })
        .kuc_expect("semantic description node hit");

    assert_eq!(42, hit.rect.height);
}

fn sub_legacy_action_root() -> UiNode {
    let body: UiNode = Text::new("Body").text_role("body").into();
    let body = body
        .stable_node_id(UiNodeId::new("body"))
        .host_action(UiHostActionSpec::command("body", "Body"));
    let child: UiNode = Text::new("Child").text_role("body").into();
    let child = child
        .stable_node_id(UiNodeId::new("child"))
        .host_action(UiHostActionSpec::command("child", "Child"));
    let accordion = UiNode::from(Accordion::new("Details").open(true).child(child))
        .text(UiTextProps {
            role: "html-accordion".to_owned(),
            ..UiTextProps::default()
        })
        .stable_node_id(UiNodeId::new("accordion"));
    UiNode::new(UiNodeKind::Column, "")
        .child(body)
        .child(accordion)
}

#[test]
fn surface_host_document_typography_applies_preview_accordion_hit_metrics() {
    let document_typography =
        UiTreeDocumentTypography::new().with_body(UiTreeTextRoleTypography::new(10.0, 12, 0));
    let body: UiNode = Text::new("Body").text_role("body").into();
    let body = body
        .stable_node_id(UiNodeId::new("body"))
        .host_action(UiHostActionSpec::command("body", "Body"));
    let child: UiNode = Text::new("Child").text_role("body").into();
    let child = child
        .stable_node_id(UiNodeId::new("child"))
        .host_action(UiHostActionSpec::command("child", "Child"));
    let accordion = UiNode::from(Accordion::new("Details").open(true).child(child))
        .text(UiTextProps {
            role: "html-accordion-preview".to_owned(),
            ..UiTextProps::default()
        })
        .stable_node_id(UiNodeId::new("accordion"));
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(body)
        .child(accordion);
    let host =
        UiTreeSurfaceHost::with_document_typography(ThemeSnapshot::dark(), document_typography);
    let action_hits = host.document_host_action_hits(&root, test_area());
    let node_hits = host.document_node_hits(&root, test_area());
    let accordion_action = action_hits
        .iter()
        .find(|hit| hit.action.action_id == "ui.disclosure.toggle")
        .kuc_expect("preview accordion action hit");
    let child_action = action_hits
        .iter()
        .find(|hit| hit.action.action_id == "child")
        .kuc_expect("preview accordion child action hit");
    let child_node = node_hits
        .iter()
        .find(|hit| hit.node_id.as_str() == "child")
        .kuc_expect("preview accordion child node hit");

    assert_eq!(12, accordion_action.rect.y);
    assert_eq!(12, accordion_action.rect.height);
    assert_eq!(24, child_action.rect.y);
    assert_eq!(12, child_action.rect.height);
    assert_eq!(child_action.rect, child_node.rect);
}

fn non_background_width(canvas: &Canvas, start_y: usize, end_y: usize) -> usize {
    let mut min_x = canvas.width();
    let mut max_x = 0;
    for (index, pixel) in canvas.pixels().iter().enumerate() {
        let x = index % canvas.width();
        let y = index / canvas.width();
        if *pixel != 0 && y >= start_y && y < end_y {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
        }
    }
    if min_x == canvas.width() {
        return 0;
    }
    max_x.saturating_sub(min_x).saturating_add(1)
}

#[path = "ui_tree_surface_host_document_typography_tests/host_surface_action.rs"]
mod host_surface_action;
use host_surface_action::test_area;
