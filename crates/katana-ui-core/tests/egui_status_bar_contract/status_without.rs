use super::*;

#[test]
fn accesskit_activation_maps_to_existing_generic_status_action() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiStatusBarAdapter::new("status-accesskit-contract")
        .map_err(|error| error.to_string())?;
    let mut status = status_bar();
    let (output, _) = frame(&context, &mut adapter, &mut status, Vec::new())?;
    let target = output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(node_id, node)| {
                (node.role() == egui::accesskit::Role::Button && node.label() == Some("進捗を開く"))
                    .then_some(*node_id)
            })
        })
        .ok_or_else(|| {
            "interactive KUC status segment must publish an AccessKit button".to_owned()
        })?;
    let (_, events) = frame(
        &context,
        &mut adapter,
        &mut status,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: target,
                data: None,
            },
        )],
    )?;

    assert_eq!(
        vec![StatusBarEvent::SegmentPressed {
            id: "progress".to_string(),
        }],
        events
    );
    Ok(())
}

#[test]
fn empty_status_segment_fails_closed_without_retaining_a_partial_plan() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-empty-segment-contract")
        .map_err(|error| error.to_string())?;
    let mut status = StatusBar::new("空の状態")
        .mode(StatusBarMode::MultiSegment)
        .segment(StatusBarSegment::new("empty", ""));

    let error = match frame(&context, &mut adapter, &mut status, Vec::new()) {
        Ok(_) => return Err("an empty segment must fail closed".to_owned()),
        Err(error) => error,
    };
    assert_eq!(
        error,
        "status-bar raster failed: platform text raster request must not be empty"
    );
    assert!(adapter.artifact_paint_plan().is_none());
    assert!(adapter.raster_evidence().is_empty());

    let mut empty_message = StatusBar::new("空のメッセージ")
        .mode(StatusBarMode::SingleMessage)
        .message("");
    let message_error = match frame(&context, &mut adapter, &mut empty_message, Vec::new()) {
        Ok(_) => return Err("an empty single message must fail closed".to_owned()),
        Err(error) => error,
    };
    assert_eq!(message_error, error);
    assert!(adapter.artifact_paint_plan().is_none());
    assert!(adapter.raster_evidence().is_empty());

    let oversized_context = egui::Context::default();
    oversized_context.set_pixels_per_point(2.0);
    let mut oversized = StatusBar::new("高DPIの長い状態")
        .mode(StatusBarMode::MultiSegment)
        .segment(StatusBarSegment::new("oversized", "W"));
    let mut oversized_style = StatusBarRenderStyle::standard();
    oversized_style.font.size = 2_900.0;
    let mut oversized_result = None;
    let mut oversized_output = oversized_context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(10_000.0, 80.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                oversized_result =
                    Some(adapter.show_with_style(ui, &mut oversized, &oversized_style));
            });
        },
    );
    oversized_output.textures_delta.clear();
    let oversized_error = match oversized_result
        .ok_or_else(|| "oversized status-bar receipt was not produced".to_owned())?
    {
        Ok(_) => return Err("a high-DPI oversized label must fail closed".to_owned()),
        Err(error) => error.to_string(),
    };
    assert!(oversized_error.contains("exceeds 16777216 pixel limit"));
    assert!(adapter.artifact_paint_plan().is_none());
    assert!(adapter.raster_evidence().is_empty());
    Ok(())
}

#[test]
fn fully_elided_status_label_is_omitted_without_a_raster_error() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-empty-elision-contract")
        .map_err(|error| error.to_string())?;
    let mut status = StatusBar::new("省略された状態")
        .mode(StatusBarMode::SingleMessage)
        .message("A label that cannot fit into a one-pixel status bar");
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1.0, 60.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                result = Some(adapter.show(ui, &mut status));
            });
        },
    );
    output.textures_delta.clear();
    result
        .ok_or_else(|| "fully-elided status-bar receipt was not produced".to_owned())?
        .map_err(|error| error.to_string())?;

    assert!(adapter.raster_evidence().is_empty());
    let plan = adapter
        .artifact_paint_plan()
        .ok_or_else(|| "fully-elided status-bar keeps its paint plan".to_owned())?;
    assert!(
        plan.operations
            .iter()
            .all(|operation| matches!(operation.kind, StatusBarPaintOperationKind::Fill { .. })),
        "a fully elided label must not create an empty texture"
    );
    Ok(())
}
