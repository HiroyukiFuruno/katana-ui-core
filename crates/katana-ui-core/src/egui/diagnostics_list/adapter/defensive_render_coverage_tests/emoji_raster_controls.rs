use super::*;

pub(super) fn render_frame(
    context: &egui::Context,
    adapter: &mut EguiDiagnosticsListAdapter,
    diagnostics: &mut DiagnosticsList,
) -> Result<EguiDiagnosticsListOutput, EguiDiagnosticsListError> {
    let mut result = None;
    crate::egui::run_ui_discard(
        context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN_SIZE)),
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                result = Some(adapter.show(ui, diagnostics));
            });
        },
    );
    result.expect("diagnostics frame must execute")
}

pub(super) fn render_controls_with_scale(
    context: &egui::Context,
    adapter: &mut EguiDiagnosticsListAdapter,
    diagnostics: &mut DiagnosticsList,
) -> Result<(), EguiDiagnosticsListError> {
    let mut result = None;
    crate::egui::run_ui_discard(
        context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN_SIZE)),
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                let snapshot = diagnostics.render_snapshot();
                let mut frame = DiagnosticsFrame::new(ui, &snapshot);
                let style = frame.style.clone();
                result = Some(adapter.render_controls(
                    ui,
                    &mut frame.plan,
                    &mut frame.output,
                    diagnostics,
                    &style,
                    frame.header,
                    f32::NAN,
                ));
            });
        },
    );
    result.expect("controls frame must execute")
}

pub(super) fn adapter_without_color_emoji(id: &str) -> EguiDiagnosticsListAdapter {
    let mut adapter = EguiDiagnosticsListAdapter::new(id).expect("adapter initializes");
    let mut config = PlatformTextRasterConfig::default();
    config.emoji_candidates.clear();
    config.emoji_candidate_sha256.clear();
    adapter.text_rasterizer = PlatformTextRasterizer::new(config);
    adapter
}

pub(super) fn diagnostic(id: &str, message: &str) -> DiagnosticItem {
    DiagnosticItem::new(
        id,
        DiagnosticSeverity::Error,
        message,
        DiagnosticLocation::new("src/lib.rs", 1, 1),
    )
}

pub(super) fn assert_color_emoji_unavailable(
    result: Result<EguiDiagnosticsListOutput, EguiDiagnosticsListError>,
) {
    assert!(matches!(
        result,
        Err(EguiDiagnosticsListError::Raster(
            PlatformTextRasterError::ColorEmojiUnavailable { .. }
        ))
    ));
}

pub(super) fn assert_nonfinite_layout(result: Result<(), EguiDiagnosticsListError>) {
    assert!(matches!(
        result,
        Err(EguiDiagnosticsListError::Raster(
            PlatformTextRasterError::NonFiniteLayoutExtent
        ))
    ));
}

#[test]
fn group_controls_propagate_invalid_raster_scale() {
    let context = egui::Context::default();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("invalid-group-controls").expect("adapter initializes");
    let mut diagnostics = DiagnosticsList::new("Diagnostics");
    let _ = diagnostics.apply_action(DiagnosticsListAction::SetGroupBy(
        DiagnosticsGroupBy::Source,
    ));

    assert_nonfinite_layout(render_controls_with_scale(
        &context,
        &mut adapter,
        &mut diagnostics,
    ));
}

#[test]
fn bulk_controls_propagate_invalid_raster_scale() {
    let context = egui::Context::default();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("invalid-bulk-controls").expect("adapter initializes");
    let mut diagnostics = DiagnosticsList::new("Diagnostics");

    assert_nonfinite_layout(render_controls_with_scale(
        &context,
        &mut adapter,
        &mut diagnostics,
    ));
}

#[test]
fn emoji_title_propagates_the_raster_error_from_header_rendering() {
    let context = egui::Context::default();
    let mut adapter = adapter_without_color_emoji("emoji-title");
    let mut diagnostics = DiagnosticsList::new("⭐️");

    assert_color_emoji_unavailable(render_frame(&context, &mut adapter, &mut diagnostics));
}

#[test]
fn emoji_scope_label_propagates_the_raster_error_from_header_rendering() {
    let context = egui::Context::default();
    let mut adapter = adapter_without_color_emoji("emoji-scope");
    let mut diagnostics = DiagnosticsList::new("Diagnostics").scope("emoji", "⭐️", "Emoji");

    assert_color_emoji_unavailable(render_frame(&context, &mut adapter, &mut diagnostics));
}

#[test]
fn emoji_source_group_label_propagates_the_raster_error() {
    let context = egui::Context::default();
    let mut adapter = adapter_without_color_emoji("emoji-source-group");
    let mut diagnostics =
        DiagnosticsList::new("Diagnostics").item(diagnostic("source", "plain").source("⭐️"));
    let _ = diagnostics.apply_action(DiagnosticsListAction::SetGroupBy(
        DiagnosticsGroupBy::Source,
    ));

    assert_color_emoji_unavailable(render_frame(&context, &mut adapter, &mut diagnostics));
}
