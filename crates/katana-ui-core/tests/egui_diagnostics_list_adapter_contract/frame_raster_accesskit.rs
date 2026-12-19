use super::*;

#[test]
fn scope_locator_hashes_key_and_scope_labels_raster_with_japanese_emoji() -> Result<(), String> {
    let identity = DiagnosticsTargetIdentity::scope("opaque-scope-key");
    assert!(!identity.contains("opaque-scope-key"));
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("scope-raster").map_err(|error| error.to_string())?;
    let mut diagnostics = scoped_diagnostics(2);
    let (output, _) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|e| e.text == "すべて ⭐️")
    );
    assert!(
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| {
                update
                    .nodes
                    .iter()
                    .any(|(_, node)| node.label() == Some("すべての診断 ⭐️"))
            })
    );
    Ok(())
}

pub(super) fn frame(
    context: &egui::Context,
    adapter: &mut EguiDiagnosticsListAdapter,
    diagnostics: &mut DiagnosticsList,
    events: Vec<egui::Event>,
) -> Result<(egui::FullOutput, Vec<DiagnosticsListEvent>), String> {
    frame_with_enabled(context, adapter, diagnostics, events, true)
}

pub(super) fn frame_with_enabled(
    context: &egui::Context,
    adapter: &mut EguiDiagnosticsListAdapter,
    diagnostics: &mut DiagnosticsList,
    events: Vec<egui::Event>,
    enabled: bool,
) -> Result<(egui::FullOutput, Vec<DiagnosticsListEvent>), String> {
    let mut output_events = Vec::new();
    let mut show_error = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 240.0),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add_enabled_ui(enabled, |ui| match adapter.show(ui, diagnostics) {
                    Ok(output) => output_events.extend(output.events().iter().cloned()),
                    Err(error) => show_error = Some(error.to_string()),
                });
            });
        },
    );
    output.textures_delta.clear();
    show_error.map_or_else(|| Ok((output, output_events)), Err)
}

pub(super) fn assert_accesskit_disabled(
    output: &egui::FullOutput,
    target: egui::accesskit::NodeId,
) -> Result<(), String> {
    let node = output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (*id == target).then_some(node))
        })
        .ok_or_else(|| "disabled AccessKit node missing".to_string())?;
    assert!(node.is_disabled());
    Ok(())
}

pub(super) fn assert_disabled_accesskit_request(
    context: &egui::Context,
    adapter: &mut EguiDiagnosticsListAdapter,
    diagnostics: &mut DiagnosticsList,
    target: egui::accesskit::NodeId,
) -> Result<(), String> {
    let before = diagnostics.render_snapshot();
    let (disabled, events) = frame_with_enabled(
        context,
        adapter,
        diagnostics,
        accesskit_click(target),
        false,
    )?;
    assert!(events.is_empty());
    assert_eq!(before, diagnostics.render_snapshot());
    assert_accesskit_disabled(&disabled, target)
}

pub(super) fn frame_at_pointer(
    context: &egui::Context,
    adapter: &mut EguiDiagnosticsListAdapter,
    diagnostics: &mut DiagnosticsList,
    mut events: Vec<egui::Event>,
) -> Result<(egui::FullOutput, Vec<DiagnosticsListEvent>), String> {
    events.insert(0, egui::Event::PointerMoved(egui::pos2(400.0, 100.0)));
    frame(context, adapter, diagnostics, events)
}

pub(super) fn frame_with_raster_surface(
    context: &egui::Context,
    adapter: &mut EguiDiagnosticsListAdapter,
    diagnostics: &mut DiagnosticsList,
    width: f32,
    scale: f32,
) -> Result<bool, String> {
    let mut show_error = None;
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width, 240.0),
        )),
        ..egui::RawInput::default()
    };
    input.viewports.insert(
        egui::ViewportId::ROOT,
        egui::ViewportInfo {
            native_pixels_per_point: Some(scale),
            ..egui::ViewportInfo::default()
        },
    );
    let mut output = context.run_ui(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            if let Err(error) = adapter.show(ui, diagnostics) {
                show_error = Some(error.to_string());
            }
        });
    });
    let emitted_textures = !output.textures_delta.set.is_empty();
    output.textures_delta.clear();
    show_error.map_or_else(|| Ok(emitted_textures), Err)
}
