use super::*;

#[test]
fn long_diagnostic_label_uploads_only_backend_sized_tiles() {
    let context = egui::Context::default();
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-texture-limit").unwrap();
    let mut diagnostics = DiagnosticsList::new("長い診断").item(DiagnosticItem::new(
        "long-item",
        DiagnosticSeverity::Error,
        "長い診断内容 ".repeat(40),
        DiagnosticLocation::new("src/long.rs", 1, 1),
    ));
    let mut output_error = None;
    let mut output = context.run_ui(
        egui::RawInput {
            max_texture_side: Some(1024),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(2200.0, 240.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            if let Err(error) = adapter.show(ui, &mut diagnostics) {
                output_error = Some(error.to_string());
            }
        },
    );
    let uploaded = output
        .textures_delta
        .set
        .values()
        .flat_map(|deltas| deltas.iter().map(|delta| delta.image.resolution()))
        .collect::<Vec<_>>();
    output.textures_delta.clear();
    assert!(
        output_error.is_none(),
        "diagnostics failed: {output_error:?}"
    );
    assert!(!uploaded.is_empty(), "diagnostics emitted no textures");
    assert!(
        uploaded
            .iter()
            .all(|size| size.iter().all(|side| *side <= 1024)),
        "diagnostics texture upload exceeded backend limit"
    );
}

#[test]
fn disabled_parent_rejects_accesskit_row_activation_then_reenables_once() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("disabled-row").map_err(|error| error.to_string())?;
    let mut diagnostics = diagnostics();
    let (initial, _) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    let target = accesskit_node(&initial, "Error: 日本語の構文エラー ⭐️")?;
    assert_disabled_accesskit_request(&context, &mut adapter, &mut diagnostics, target)?;
    let (_, events) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        accesskit_click(target),
    )?;
    assert!(
        matches!(events.as_slice(), [DiagnosticsListEvent::DiagnosticSelected { id }] if id.as_str() == "error")
    );
    Ok(())
}

#[test]
fn disabled_parent_rejects_accesskit_quickfix_then_reenables_once() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("disabled-quickfix").map_err(|error| error.to_string())?;
    let mut diagnostics = diagnostics();
    let (initial, _) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    let target = accesskit_node(&initial, "修正を適用")?;
    assert_disabled_accesskit_request(&context, &mut adapter, &mut diagnostics, target)?;
    let (_, events) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        accesskit_click(target),
    )?;
    assert!(
        matches!(events.as_slice(), [DiagnosticsListEvent::DiagnosticFixApplied { id }] if id.as_str() == "error")
    );
    Ok(())
}

#[test]
fn disabled_parent_rejects_accesskit_filter_then_reenables_once() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("disabled-filter").map_err(|error| error.to_string())?;
    let mut diagnostics = diagnostics();
    let (initial, _) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    let target = accesskit_node(&initial, "Error")?;
    assert_disabled_accesskit_request(&context, &mut adapter, &mut diagnostics, target)?;
    let (_, events) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        accesskit_click(target),
    )?;
    assert!(matches!(
        events.as_slice(),
        [DiagnosticsListEvent::FilterChanged]
    ));
    Ok(())
}

#[test]
fn accesskit_click_quickfix_runs_apply_fix_event() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-quickfix")
        .map_err(|error| error.to_string())?;
    let mut diagnostics = diagnostics();
    let initial = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?.0;
    let quickfix_target = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some("修正を適用")).then_some(*id))
        })
        .ok_or_else(|| "missing quickfix accesskit node".to_string())?;

    let (_, events) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: quickfix_target,
                data: None,
            },
        )],
    )?;

    assert!(events.iter().any(|event| {
        matches!(
            event,
            DiagnosticsListEvent::DiagnosticFixApplied { id } if id.as_str() == "error"
        )
    }));
    Ok(())
}
