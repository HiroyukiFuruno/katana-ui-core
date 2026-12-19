use super::*;

#[test]
fn actual_egui_floating_toolbar_uses_core_placement_rasters_tooltip_and_accesskit() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut floating = floating(false);
    let open = floating.apply_action(FloatingCommandToolbarAction::Open);
    assert!(matches!(
        open.as_slice(),
        [FloatingCommandToolbarEvent::Opened { placement }]
            if placement.clamped
    ));

    let mut output = None;
    let mut full_output = run_frame_preserving_textures(
        &context,
        &mut adapter,
        &mut floating,
        Vec::new(),
        &mut output,
    );
    let output = expect_output(output);
    let emitted_textures = !full_output.textures_delta.set.is_empty();
    full_output.textures_delta.clear();
    let Some(record) = output.record else {
        panic!("the opened floating toolbar did not produce a frame record");
    };
    assert_eq!(
        floating.bounds_model().map(|bounds| (bounds.x, bounds.y)),
        Some((record.panel_bounds.x, record.panel_bounds.y))
    );
    let artifact = output
        .artifact
        .as_ref()
        .expect("the open floating toolbar did not produce an artifact");
    assert_eq!(record, artifact.record);
    assert_eq!(output.events, artifact.events);
    assert_eq!(1, record.toolbar.actions.len());
    assert!(
        contains(record.panel_bounds, record.toolbar.actions[0].bounds),
        "floating action bounds {:?} were not contained by panel {:?}",
        record.toolbar.actions[0].bounds,
        record.panel_bounds,
    );
    assert!(record.toolbar.actions[0].icon_raster_identity.is_some());
    assert!(record.toolbar.actions[0].label_raster_identity.is_some());
    assert!(contains(
        artifact.paint_plan.surface_bounds,
        record.panel_bounds
    ));
    assert!(contains(
        artifact.paint_plan.surface_bounds,
        record.toolbar.bounds
    ));
    assert!(plan_has_fill(
        artifact,
        EguiCommandChromeDrawLayer::PanelBorder,
        record.panel_bounds,
    ));
    let panel_fill = plan_fill_bounds(artifact, EguiCommandChromeDrawLayer::PanelFill)
        .expect("floating panel fill was absent from the composed plan");
    assert!(contains(record.panel_bounds, panel_fill));
    assert!(panel_fill.x > record.panel_bounds.x && panel_fill.y > record.panel_bounds.y);
    assert!(plan_has_fill(
        artifact,
        EguiCommandChromeDrawLayer::ActionFill,
        record.toolbar.actions[0].bounds,
    ));
    assert!(emitted_textures);
    let Some(update) = full_output.platform_output.accesskit_update else {
        panic!("the enabled egui context did not emit an AccessKit tree update");
    };
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::Button && node.label() == Some("太字 ⭐️")
    }));

    let action_bounds = record.toolbar.actions[0].bounds;
    let action_point = center(action_bounds);
    let mut hovered = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        vec![egui::Event::PointerMoved(action_point)],
        &mut hovered,
    );
    let hovered = expect_output(hovered);
    let Some(hovered_record) = hovered.record else {
        panic!("the open floating toolbar disappeared while hovering");
    };
    let tooltip_bounds = hovered_record
        .tooltip_bounds
        .expect("hovering an action did not produce tooltip bounds");
    let hovered_artifact = hovered
        .artifact
        .as_ref()
        .expect("hovering an action did not produce an artifact");
    assert_eq!(hovered_record, hovered_artifact.record);
    assert_eq!(hovered.events, hovered_artifact.events);
    assert!(hovered_record.tooltip_raster_identity.is_some());
    assert!(contains(
        hovered_artifact.paint_plan.surface_bounds,
        hovered_record.panel_bounds,
    ));
    assert!(contains(
        hovered_artifact.paint_plan.surface_bounds,
        hovered_record.toolbar.bounds,
    ));
    assert!(contains(
        hovered_artifact.paint_plan.surface_bounds,
        tooltip_bounds,
    ));
    assert!(plan_has_fill(
        hovered_artifact,
        EguiCommandChromeDrawLayer::TooltipFill,
        tooltip_bounds,
    ));
    let (tooltip_texture_bounds, tooltip_texture) =
        plan_texture(hovered_artifact, EguiCommandChromeDrawLayer::TooltipTexture)
            .expect("tooltip platform text texture was absent from the composed plan");
    assert!(contains(tooltip_bounds, tooltip_texture_bounds));
    assert!(tooltip_texture.identity.contains("太字 ⭐️"));
    let (pixels, remainder) = tooltip_texture.rgba_pixels.as_chunks::<4>();
    assert!(remainder.is_empty());
    assert!(
        pixels
            .iter()
            .any(|rgba| rgba[3] > 0 && (rgba[0] != rgba[1] || rgba[1] != rgba[2]))
    );
}

pub(super) fn center(bounds: katana_ui_core::render_model::UiRect) -> egui::Pos2 {
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    )
}

pub(super) fn contains(
    outer: katana_ui_core::render_model::UiRect,
    inner: katana_ui_core::render_model::UiRect,
) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.x.saturating_add_unsigned(inner.width)
            <= outer.x.saturating_add_unsigned(outer.width)
        && inner.y.saturating_add_unsigned(inner.height)
            <= outer.y.saturating_add_unsigned(outer.height)
}
