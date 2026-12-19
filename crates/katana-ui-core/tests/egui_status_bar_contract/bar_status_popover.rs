use super::*;

#[test]
fn compact_status_bar_uses_the_reduced_public_frame_height() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter =
        EguiStatusBarAdapter::new("status-compact-contract").map_err(|error| error.to_string())?;
    let mut status = StatusBar::new("compact")
        .mode(StatusBarMode::SingleMessage)
        .density(StatusBarDensity::Compact)
        .message("ready");

    let _ = frame(&context, &mut adapter, &mut status, Vec::new())?;
    let plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "compact status-bar keeps its paint plan".to_owned())?;
    assert_eq!(
        plan.surface_bounds.height,
        StatusBarRenderStyle::standard().height_px.saturating_sub(4)
    );
    Ok(())
}

#[test]
fn status_bar_open_popover_id_mismatch_does_not_render_overlay() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-popover-missing-contract")
        .map_err(|error| error.to_string())?;
    let status = StatusBar::new("状態")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("progress", "進捗").alignment(StatusBarSegmentAlignment::Leading),
        );
    let mut status = with_open_popover(status, "missing").map_err(|error| error.to_string())?;

    let (_, events) = frame(&context, &mut adapter, &mut status, Vec::new())?;
    assert!(events.is_empty());
    let plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "status-bar keeps paint plan on missing popover".to_owned())?;
    assert!(!plan
        .operations
        .iter()
        .any(|operation| matches!(&operation.kind, StatusBarPaintOperationKind::Texture { texture, .. } if texture.identity.starts_with("status-bar-overlay:"))));

    Ok(())
}

#[test]
fn fully_clipped_popover_segment_does_not_render_a_detached_overlay() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-popover-clipped-anchor-contract")
        .map_err(|error| error.to_string())?;
    let status = StatusBar::new("状態")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("blocking", "幅を占有するセグメント ".repeat(256))
                .alignment(StatusBarSegmentAlignment::Leading),
        )
        .segment(
            StatusBarSegment::new("clipped", "画面外の詳細")
                .alignment(StatusBarSegmentAlignment::Leading)
                .popover(StatusBarPopoverSpec::new("詳細", "アンカーのない内容")),
        );
    let mut status = with_open_popover(status, "clipped")?;

    let (_, events) = frame(&context, &mut adapter, &mut status, Vec::new())?;
    assert!(events.is_empty());
    let plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "clipped status-bar keeps its paint plan".to_owned())?;
    assert!(
        !plan.operations.iter().any(|operation| {
            matches!(
                &operation.kind,
                StatusBarPaintOperationKind::Texture { texture, .. }
                    if texture.identity.starts_with("status-bar-overlay:")
            )
        }),
        "a fully clipped segment must not render a detached popover"
    );
    Ok(())
}

#[test]
fn status_bar_popover_is_placed_from_its_trailing_segment_anchor() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-popover-anchor-contract")
        .map_err(|error| error.to_string())?;
    let status = StatusBar::new("状態")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("leading", "左端").alignment(StatusBarSegmentAlignment::Leading),
        )
        .segment(
            StatusBarSegment::new("target", "右端の詳細")
                .alignment(StatusBarSegmentAlignment::Trailing)
                .popover(StatusBarPopoverSpec::new("詳細", "対象セグメントの内容")),
        );
    let mut status = with_open_popover(status, "target")?;

    let (_, events) = frame(&context, &mut adapter, &mut status, Vec::new())?;

    assert!(events.is_empty());
    let plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "anchored popover keeps its paint plan".to_owned())?;
    let overlay_bounds = plan
        .operations
        .iter()
        .filter_map(|operation| match &operation.kind {
            StatusBarPaintOperationKind::Texture { bounds, texture }
                if texture.identity.starts_with("status-bar-overlay:") =>
            {
                Some(*bounds)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(overlay_bounds.len(), 2);
    let root_center_x = plan.surface_bounds.x + plan.surface_bounds.width as i32 / 2;
    assert!(
        overlay_bounds.iter().all(|bounds| bounds.x > root_center_x),
        "popover textures must follow the trailing target instead of a fixed viewport origin: root={:?}, overlays={overlay_bounds:?}",
        plan.surface_bounds,
    );
    Ok(())
}
