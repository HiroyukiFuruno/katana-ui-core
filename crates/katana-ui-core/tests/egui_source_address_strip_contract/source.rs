use super::*;

#[test]
fn mismatched_catalog_policy_is_returned_from_with_catalog_and_metrics() -> Result<(), String> {
    let config = katana_ui_core::text_raster::PlatformTextRasterConfig::default();
    let catalog = Arc::new(katana_ui_core::text_raster::PlatformFontCatalog::new(
        config.catalog_policy(),
    ));
    let mismatched_config = config.clone().with_emoji_candidate_sha256([
        katana_ui_core::text_raster::PlatformFontSha256::from_bytes([0; 32]),
    ]);
    if mismatched_config.catalog_policy() == *catalog.policy() {
        return Err("test setup did not create a mismatched catalog policy".to_owned());
    }
    let metrics = Rc::new(RefCell::new(
        katana_ui_core::text_raster::PlatformTextMetricsFrame::new(),
    ));
    let result = EguiSourceAddressStripAdapter::with_catalog_and_metrics(
        "source-address-mismatched-policy",
        catalog,
        mismatched_config,
        metrics,
    );
    assert!(matches!(
        result,
        Err(
            katana_ui_core::egui::source_address_strip::EguiSourceAddressStripError::Raster(
                katana_ui_core::text_raster::PlatformTextRasterError::CatalogConfigurationMismatch
            )
        )
    ));
    Ok(())
}

#[test]
fn root_source_address_artifact_contains_every_visible_control_and_changes_with_buttons()
-> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-artifact")
        .map_err(|error| error.to_string())?;
    let mut closed = strip();
    let (_, _) = frame(&context, &mut adapter, &mut closed)?;
    let closed_plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "closed root plan was not produced".to_owned())?;
    let closed_hash = ArtifactCompositor::compose(ArtifactCompositeRequest {
        canvas: ArtifactCanvasBounds::new(closed_plan.surface_bounds),
        plans: &[ArtifactPaintPlanRef::SourceAddress(closed_plan)],
    })
    .map_err(|error| error.to_string())?
    .pixel_hash;

    let mut opened = strip();
    opened
        .apply_action(SourceAddressAction::OpenHistory)
        .ok_or_else(|| "open history was rejected".to_owned())?;
    let (_, _) = frame(&context, &mut adapter, &mut opened)?;
    let opened_plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "open root plan was not produced".to_owned())?;
    let opened_hash = ArtifactCompositor::compose(ArtifactCompositeRequest {
        canvas: ArtifactCanvasBounds::new(opened_plan.surface_bounds),
        plans: &[ArtifactPaintPlanRef::SourceAddress(opened_plan)],
    })
    .map_err(|error| error.to_string())?
    .pixel_hash;

    assert_ne!(
        closed_hash, opened_hash,
        "visible history must affect the root artifact"
    );
    assert!(
        opened_plan.operations.len() >= 10,
        "input, three controls, and history item"
    );
    assert!(matches!(
        opened_plan
            .operations
            .first()
            .map(|operation| &operation.kind),
        Some(SourceAddressPaintOperationKind::Input(_))
    ));
    let button_fills: Vec<_> = opened_plan
        .operations
        .iter()
        .filter_map(|operation| match operation.kind {
            SourceAddressPaintOperationKind::Fill { bounds, .. } => Some(bounds),
            _ => None,
        })
        .collect();
    assert!(button_fills.len() >= 3);
    for (index, left) in button_fills.iter().enumerate() {
        for right in button_fills.iter().skip(index + 1) {
            assert!(!rectangles_overlap(*left, *right), "button bounds overlap");
        }
    }
    Ok(())
}

pub(super) fn rectangles_overlap(
    left: katana_ui_core::render_model::UiRect,
    right: katana_ui_core::render_model::UiRect,
) -> bool {
    let left_right = left.x + left.width as i32;
    let right_right = right.x + right.width as i32;
    let left_bottom = left.y + left.height as i32;
    let right_bottom = right.y + right.height as i32;
    left.x < right_right && right.x < left_right && left.y < right_bottom && right.y < left_bottom
}

pub(super) fn focus_source_field(
    context: &egui::Context,
    adapter: &mut EguiSourceAddressStripAdapter,
    source: &mut SourceAddressStrip,
) -> Result<egui::FullOutput, String> {
    let bounds = adapter
        .artifact_paint_plan()
        .and_then(|plan| {
            plan.operations.iter().find_map(|operation| {
                matches!(operation.kind, SourceAddressPaintOperationKind::Input(_))
                    .then_some(operation.clip_bounds)
            })
        })
        .ok_or("source input bounds missing")?;
    let point = egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    );
    frame_with_events(
        context,
        adapter,
        source,
        vec![egui::Event::PointerMoved(point)],
    )?;
    let events = [true, false]
        .map(|pressed| egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        })
        .to_vec();
    frame_with_events(context, adapter, source, events).map(|(full, _)| full)
}
