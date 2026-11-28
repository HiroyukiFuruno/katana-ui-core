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

fn area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 320,
        height: 200,
        scroll_y: 0.0,
    }
}

fn paint(renderer: &UiTreeCanvasRenderer, node: &UiNode, scale: f32) -> Canvas {
    let mut canvas = Canvas::new_scaled(320, 200, scale, BACKGROUND);
    renderer.render(&mut canvas, node, area());
    canvas
}

fn changed_pixels(left: &Canvas, right: &Canvas) -> usize {
    left.pixels()
        .iter()
        .zip(right.pixels())
        .filter(|(left, right)| left != right)
        .count()
}

fn status_meter(shape: ProgressMeterShape, percent: u8) -> UiNode {
    StatusBar::new("")
        .mode(StatusBarMode::MultiSegment)
        .common(
            UiCommonProps::default()
                .width(UiDimension::px(160))
                .height(UiDimension::px(48)),
        )
        .segment(
            StatusBarSegment::new("meter", "")
                .progress(ProgressMeterSpec::new(shape, percent).tone(UiTone::Success)),
        )
        .into()
}

fn progress_nodes<'node>(node: &'node UiNode, output: &mut Vec<&'node UiNode>) {
    if node.kind() == UiNodeKind::ProgressBar {
        output.push(node);
    }
    for child in node.children() {
        progress_nodes(child, output);
    }
}

#[test]
fn neutral_status_meter_projects_shape_percent_pixels_and_hits_at_all_scales() {
    for theme in [ThemeSnapshot::light(), ThemeSnapshot::dark()] {
        let renderer = UiTreeCanvasRenderer::new(theme);
        for scale in [1.0, 2.0] {
            for (shape, name) in [
                (ProgressMeterShape::Linear, "Linear"),
                (ProgressMeterShape::Ring, "Ring"),
                (ProgressMeterShape::Pie, "Pie"),
            ] {
                let zero = status_meter(shape, 0);
                let fifty = status_meter(shape, 50);
                let full = status_meter(shape, 100);
                let mut projected = Vec::new();
                progress_nodes(&fifty, &mut projected);
                assert_eq!(1, projected.len());
                assert!(projected[0].props().determinate);
                assert_eq!(50, projected[0].props().progress_percent);
                assert_eq!(name, projected[0].props().interaction.value);

                let projected_pixels = paint(&renderer, projected[0], scale);
                assert!(
                    projected_pixels.non_background_pixels(BACKGROUND) > 0,
                    "direct {name} {scale}"
                );

                let zero_pixels = paint(&renderer, &zero, scale);
                let fifty_pixels = paint(&renderer, &fifty, scale);
                let full_pixels = paint(&renderer, &full, scale);
                assert!(
                    changed_pixels(&zero_pixels, &fifty_pixels) > 0,
                    "{name} {scale}: zero={} fifty={} delta={}",
                    zero_pixels.non_background_pixels(BACKGROUND),
                    fifty_pixels.non_background_pixels(BACKGROUND),
                    changed_pixels(&zero_pixels, &fifty_pixels),
                );
                assert!(
                    changed_pixels(&fifty_pixels, &full_pixels) > 0,
                    "{name} {scale}"
                );
                assert!(
                    renderer
                        .document_node_hit_rects(&fifty, area())
                        .iter()
                        .any(|hit| hit.rect.width > 0 && hit.rect.height > 0)
                );
            }
        }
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

#[test]
fn empty_scrolled_column_keeps_paint_and_hit_cursor_identical() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::light());
    let tree = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 240,
            viewport_height: 201,
            content_width: 240,
            content_height: 1016,
            offset_y: 815,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .child(UiNode::new(UiNodeKind::Column, ""))
                .child(UiNode::new(UiNodeKind::Column, "").height(UiDimension::px(956)))
                .child(
                    UiNode::new(UiNodeKind::Stack, "")
                        .width(UiDimension::px(240))
                        .height(UiDimension::px(44))
                        .child(
                            UiNode::new(UiNodeKind::Button, "Send")
                                .stable_node_id("control")
                                .host_action(UiHostActionSpec::command("control.send", "Send"))
                                .width(UiDimension::px(96))
                                .height(UiDimension::px(44))
                                .variant(UiVariant::Filled)
                                .position(UiPosition::Absolute),
                        ),
                )
                .child(UiNode::new(UiNodeKind::Column, "").height(UiDimension::px(16))),
        );
    let viewport = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 240,
        height: 201,
        scroll_y: 0.0,
    };
    for scale in [1.0, 2.0] {
        let mut canvas = Canvas::new_scaled(240, 201, scale, BACKGROUND);
        renderer.render(&mut canvas, &tree, viewport);
        let (_, hits) = renderer.viewport_interaction_hit_rects(&tree, viewport);
        let hit = hits
            .iter()
            .find(|hit| hit.node_id.as_str() == "control")
            .unwrap_or_else(|| panic!("control hit missing: {hits:?}"));
        let physical_x = (48.0 * canvas.scale_factor()).round() as usize;
        let rows = (0..canvas.logical_height())
            .filter(|row| {
                let physical_y = (*row as f32 * canvas.scale_factor()).round() as usize;
                canvas.pixels()[physical_y * canvas.width() + physical_x] != BACKGROUND
            })
            .collect::<Vec<_>>();
        assert_eq!(Some(&hit.rect.y), rows.first());
        assert_eq!(hit.rect.height, rows.len());
    }
}
