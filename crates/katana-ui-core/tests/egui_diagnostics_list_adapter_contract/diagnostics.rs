use super::*;

pub(super) fn texture_identity_for_raster(
    adapter: &EguiDiagnosticsListAdapter,
    text: &str,
) -> Result<String, String> {
    let pixel_hash = adapter
        .raster_evidence()
        .iter()
        .find(|evidence| evidence.text == text)
        .map(|evidence| evidence.sha256.as_str())
        .ok_or_else(|| format!("missing raster evidence for `{text}`"))?;
    let identity = format!("diagnostics-text:{pixel_hash}");
    adapter
        .artifact_paint_plan()
        .into_iter()
        .flat_map(|plan| plan.operations.iter())
        .find_map(|operation| match &operation.kind {
            DiagnosticsListPaintOperationKind::Texture { texture, .. }
                if texture.identity == identity =>
            {
                Some(texture.identity.clone())
            }
            DiagnosticsListPaintOperationKind::Fill { .. }
            | DiagnosticsListPaintOperationKind::Texture { .. } => None,
        })
        .ok_or_else(|| format!("missing texture for raster identity `{identity}`"))
}

#[test]
fn retained_diagnostics_textures_reuse_equal_pixels_and_refresh_for_scale_and_width()
-> Result<(), String> {
    let text = "同じ診断テキストを長い幅制約で rasterize し、保持 texture の更新を検証します ⭐️";
    let context = egui::Context::default();
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-retained-raster")
        .map_err(|error| error.to_string())?;
    let mut diagnostics = DiagnosticsList::new(text);

    let initial = frame_with_raster_surface(&context, &mut adapter, &mut diagnostics, 420.0, 1.0)?;
    let initial_identity = texture_identity_for_raster(&adapter, text)?;
    assert!(initial);

    let reused = frame_with_raster_surface(&context, &mut adapter, &mut diagnostics, 420.0, 1.0)?;
    assert_eq!(
        initial_identity,
        texture_identity_for_raster(&adapter, text)?
    );
    assert!(!reused);

    let scaled = frame_with_raster_surface(&context, &mut adapter, &mut diagnostics, 420.0, 2.0)?;
    let scaled_identity = texture_identity_for_raster(&adapter, text)?;
    assert_ne!(initial_identity, scaled_identity);
    assert!(scaled);

    let narrowed = frame_with_raster_surface(&context, &mut adapter, &mut diagnostics, 96.0, 1.0)?;
    let narrowed_identity = texture_identity_for_raster(&adapter, text)?;
    assert_ne!(initial_identity, narrowed_identity);
    assert!(narrowed);
    Ok(())
}

#[test]
fn diagnostics_list_preview_renders_no_lines_and_special_diff_kinds() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-preview-special")
        .map_err(|error| error.to_string())?;
    let mut diagnostics = DiagnosticsList::new("診断 ⭐️")
        .item(
            DiagnosticItem::new(
                "empty",
                DiagnosticSeverity::Error,
                "空の差分",
                DiagnosticLocation::new("src/empty.rs", 1, 1),
            )
            .fix_preview(DiagnosticFixPreview::new(CodeDiff::new("empty diff"))),
        )
        .item(
            DiagnosticItem::new(
                "multi",
                DiagnosticSeverity::Warning,
                "差分の種類",
                DiagnosticLocation::new("src/special.rs", 2, 1),
            )
            .fix_preview(DiagnosticFixPreview::new(
                CodeDiff::new("special")
                    .line(CodeDiffLine {
                        old_number: Some(1),
                        new_number: Some(1),
                        kind: CodeDiffLineKind::Context,
                        text: "context".to_string(),
                    })
                    .line(CodeDiffLine {
                        old_number: Some(2),
                        new_number: None,
                        kind: CodeDiffLineKind::Placeholder,
                        text: "placeholder".to_string(),
                    })
                    .line(CodeDiffLine {
                        old_number: Some(3),
                        new_number: Some(4),
                        kind: CodeDiffLineKind::Removed,
                        text: "removed".to_string(),
                    })
                    .line(CodeDiffLine {
                        old_number: Some(4),
                        new_number: Some(5),
                        kind: CodeDiffLineKind::Added,
                        text: "added".to_string(),
                    }),
            )),
        );
    diagnostics.apply_action(DiagnosticsListAction::ToggleFixPreview(DiagnosticId::new(
        "empty",
    )));
    diagnostics.apply_action(DiagnosticsListAction::ToggleFixPreview(DiagnosticId::new(
        "multi",
    )));

    let _ = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;

    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.text == "差分なし")
    );
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.text.contains(" context"))
    );
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.text.contains("… placeholder"))
    );
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.text.contains(" removed")),
        "{:?}",
        adapter
            .raster_evidence()
            .iter()
            .map(|evidence| evidence.text.as_str())
            .collect::<Vec<_>>()
    );
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.text.contains(" added"))
    );
    Ok(())
}
