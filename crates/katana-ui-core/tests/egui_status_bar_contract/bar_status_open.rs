use super::*;

pub(super) fn status_bar() -> StatusBar {
    StatusBar::new("文書状態")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("progress", "⭐️ 進捗")
                .alignment(StatusBarSegmentAlignment::Leading)
                .interactive(true)
                .accessibility_label("進捗を開く"),
        )
        .segment(
            StatusBarSegment::new("position", "行 12:4")
                .alignment(StatusBarSegmentAlignment::Trailing),
        )
        .segment(
            StatusBarSegment::new("outline", "☆").alignment(StatusBarSegmentAlignment::Trailing),
        )
}

pub(super) fn with_open_popover(mut status: StatusBar, id: &str) -> Result<StatusBar, String> {
    let mut serialized: Value = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    let state = serialized
        .get_mut("state")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| "status-bar state is missing".to_owned())?;
    state.insert("open_popover".to_owned(), json!(id));
    status = serde_json::from_value(serialized).map_err(|error| error.to_string())?;
    Ok(status)
}

#[test]
fn generic_status_bar_uses_platform_raster_for_japanese_and_emoji() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter =
        EguiStatusBarAdapter::new("status-raster-contract").map_err(|error| error.to_string())?;
    let mut status = status_bar();

    let (output, events) = frame(&context, &mut adapter, &mut status, Vec::new())?;

    assert!(events.is_empty());
    assert!(output.platform_output.accesskit_update.is_some());
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.chromatic_pixel_count > 0)
    );
    let plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "status-bar keeps its closed paint plan".to_owned())?;
    assert!(plan.operations.iter().any(|operation| {
        matches!(operation.kind, StatusBarPaintOperationKind::Texture { .. })
    }));
    let texture_hashes = plan
        .operations
        .iter()
        .filter_map(|operation| match &operation.kind {
            StatusBarPaintOperationKind::Texture { texture, .. } => Some(&texture.identity),
            StatusBarPaintOperationKind::Fill { .. } => None,
        })
        .collect::<std::collections::BTreeSet<_>>();
    assert!(
        texture_hashes.len() >= 3,
        "exact U+2B50 U+FE0F and U+2606 must remain separate platform-raster textures"
    );
    let composed = ArtifactCompositor::compose(ArtifactCompositeRequest {
        canvas: ArtifactCanvasBounds::new(plan.surface_bounds),
        plans: &[ArtifactPaintPlanRef::StatusBar(plan)],
    })
    .map_err(|error| error.to_string())?;
    assert!(composed.non_transparent_pixel_count > 0);
    Ok(())
}

#[test]
fn status_bar_single_message_uses_single_message_path_and_rasterizes() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-single-message-contract")
        .map_err(|error| error.to_string())?;
    let mut status = StatusBar::new("単一メッセージ")
        .mode(StatusBarMode::SingleMessage)
        .message("保存が完了しました");

    let (_output, events) = frame(&context, &mut adapter, &mut status, Vec::new())?;

    assert!(events.is_empty());
    let plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "status-bar keeps its closed paint plan".to_owned())?;
    assert!(
        plan.operations
            .iter()
            .any(|operation| matches!(operation.kind, StatusBarPaintOperationKind::Texture { .. }))
    );

    Ok(())
}

#[test]
fn status_bar_center_alignment_path_is_rendered() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter =
        EguiStatusBarAdapter::new("status-center-contract").map_err(|error| error.to_string())?;
    let mut status = StatusBar::new("センター")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("center", "中央セグメント")
                .alignment(StatusBarSegmentAlignment::Center),
        );

    let (_, events) = frame(&context, &mut adapter, &mut status, Vec::new())?;
    assert!(events.is_empty());
    let plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "center status-bar keeps its paint plan".to_owned())?;
    assert!(
        plan.operations
            .iter()
            .any(|operation| matches!(operation.kind, StatusBarPaintOperationKind::Texture { .. })),
        "center-aligned rendering must produce a textured segment"
    );

    Ok(())
}

#[test]
fn status_bar_open_popover_without_spec_is_noop() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-popover-no-spec-contract")
        .map_err(|error| error.to_string())?;
    let status = StatusBar::new("状態")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("plain", "説明").alignment(StatusBarSegmentAlignment::Center),
        );
    let mut status = with_open_popover(status, "plain").map_err(|error| error.to_string())?;

    let (_, events) = frame(&context, &mut adapter, &mut status, Vec::new())?;
    assert!(events.is_empty());
    let plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "status-bar keeps paint plan on spec-less popover".to_owned())?;
    assert!(!plan
        .operations
        .iter()
        .any(|operation| matches!(&operation.kind, StatusBarPaintOperationKind::Texture { texture, .. } if texture.identity.starts_with("status-bar-overlay:"))));

    Ok(())
}
