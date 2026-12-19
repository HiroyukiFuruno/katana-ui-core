use super::*;

pub(super) fn area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 320,
        height: 200,
        scroll_y: 0.0,
    }
}

pub(super) fn paint(renderer: &UiTreeCanvasRenderer, node: &UiNode, scale: f32) -> Canvas {
    let mut canvas = Canvas::new_scaled(320, 200, scale, BACKGROUND);
    renderer.render(&mut canvas, node, area());
    canvas
}

pub(super) fn changed_pixels(left: &Canvas, right: &Canvas) -> usize {
    left.pixels()
        .iter()
        .zip(right.pixels())
        .filter(|(left, right)| left != right)
        .count()
}

pub(super) fn status_meter(shape: ProgressMeterShape, percent: u8) -> UiNode {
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
