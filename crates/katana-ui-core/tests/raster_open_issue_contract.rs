#![cfg(feature = "raster-host")]

use katana_ui_core::molecule::{
    ProgressMeterShape, ProgressMeterSpec, StatusBar, StatusBarMode, StatusBarSegment,
};

use katana_ui_core::raster_host::{Canvas, UiTreeCanvasRenderer, UiTreeRenderArea};

use katana_ui_core::render_model::{
    UiCommonProps, UiDimension, UiHostActionSpec, UiInteractionState, UiNode, UiNodeKind,
    UiPosition, UiScrollAreaProps, UiTone, UiVariant,
};

use katana_ui_core::theme::ThemeSnapshot;

const BACKGROUND: u32 = 0x102030;

fn progress_nodes<'node>(node: &'node UiNode, output: &mut Vec<&'node UiNode>) {
    if node.kind() == UiNodeKind::ProgressBar {
        output.push(node);
    }
    for child in node.children() {
        progress_nodes(child, output);
    }
}

#[test]
fn explicit_entry_bounds_match_raster_and_interaction_hit_bounds() {
    for theme in [ThemeSnapshot::light(), ThemeSnapshot::dark()] {
        let renderer = UiTreeCanvasRenderer::new(theme);
        for scale in [1.0, 2.0] {
            let entry = UiNode::new(UiNodeKind::SelectBox, "選択")
                .stable_node_id("entry")
                .common(
                    UiCommonProps::default()
                        .width(UiDimension::px(240))
                        .height(UiDimension::px(44)),
                )
                .interaction(UiInteractionState {
                    value: "長い選択値".repeat(20),
                    focused: true,
                    open: true,
                    ..UiInteractionState::default()
                })
                .host_action(UiHostActionSpec::command("entry.open", "Open"));
            let canvas = paint(&renderer, &entry, scale);
            let node_hit = renderer
                .document_node_hit_rects(&entry, area())
                .into_iter()
                .find(|hit| hit.node_id.as_str() == "entry")
                .expect("entry node hit");
            let action_hit = renderer
                .viewport_host_action_hit_rects(&entry, area())
                .into_iter()
                .find(|hit| hit.action.action_id == "entry.open")
                .expect("entry action hit");
            assert_eq!((240, 44), (node_hit.rect.width, node_hit.rect.height));
            assert_eq!(node_hit.rect, action_hit.rect);
            assert!(canvas.non_background_pixels(BACKGROUND) > 0);
        }
    }
}

#[test]
fn filled_card_surface_preserves_child_hit_and_action_geometry() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let card = |variant| {
        UiNode::new(UiNodeKind::Card, "カード")
            .variant(variant)
            .common(
                UiCommonProps::default()
                    .width(UiDimension::px(240))
                    .height(UiDimension::px(60))
                    .border(katana_ui_core::render_model::UiBorder::solid(
                        2, 12, "border",
                    )),
            )
            .child(
                UiNode::new(UiNodeKind::Button, "action")
                    .stable_node_id("card.action")
                    .host_action(UiHostActionSpec::command("card.action", "Action")),
            )
    };
    for scale in [1.0, 2.0] {
        let plain = card(UiVariant::Plain);
        let filled = card(UiVariant::Filled);
        assert!(
            changed_pixels(
                &paint(&renderer, &plain, scale),
                &paint(&renderer, &filled, scale)
            ) > 0
        );
        let child = |node: &UiNode| {
            renderer
                .document_node_hit_rects(node, area())
                .into_iter()
                .find(|hit| hit.node_id.as_str() == "card.action")
                .expect("card child hit")
                .rect
        };
        assert_eq!(child(&plain), child(&filled));
    }
}

#[path = "raster_open_issue_contract/paint_pixels_meter.rs"]
mod paint_pixels_meter;
use paint_pixels_meter::{area, changed_pixels, paint};
