use super::*;

#[test]
fn target_identities_are_opaque_stable_and_distinct_from_display_text() {
    let severity = DiagnosticsTargetIdentity::severity_filter(DiagnosticSeverity::Error);
    let item = DiagnosticsTargetIdentity::item("diagnostic-with-a-localized-label");
    let fix = DiagnosticsTargetIdentity::fix("diagnostic-with-a-localized-label");

    assert_eq!(
        severity,
        DiagnosticsTargetIdentity::severity_filter(DiagnosticSeverity::Error)
    );
    assert_eq!(
        item,
        DiagnosticsTargetIdentity::item("diagnostic-with-a-localized-label")
    );
    assert_ne!(item, fix);
    assert!(!item.contains("diagnostic-with-a-localized-label"));
    assert!(!item.contains("日本語"));
    assert!(
        format!(
            "{:?}",
            KucInteractionSelector::new(item, KucInteractionActionClass::DiagnosticsItem)
        )
        .contains("kuc.diagnostics.target.v1.item.")
    );
}

#[test]
fn diagnostics_list_error_display_and_conversion_coverage() {
    let raster: EguiDiagnosticsListError = PlatformTextRasterError::EmptyText.into();
    assert_eq!(
        raster.to_string(),
        "diagnostics raster failed: platform text raster request must not be empty"
    );

    let missing_plan = EguiDiagnosticsListError::PaintPlanNotProduced;
    assert_eq!(
        missing_plan.to_string(),
        "diagnostics did not produce a paint plan"
    );
    assert!(format!("{missing_plan:?}").contains("PaintPlanNotProduced"));
}

pub(super) fn diagnostics() -> DiagnosticsList {
    DiagnosticsList::new("診断 ⭐️")
        .item(
            katana_ui_core::molecule::DiagnosticItem::new(
                "error",
                DiagnosticSeverity::Error,
                "日本語の構文エラー ⭐️",
                DiagnosticLocation::new("src/lib.rs", 3, 12),
            )
            .quickfix(DiagnosticAction::new("fix", "修正を適用"))
            .fix_preview(DiagnosticFixPreview::new(
                CodeDiff::new("修正プレビュー")
                    .line(CodeDiffLine {
                        old_number: Some(3),
                        new_number: Some(3),
                        kind: CodeDiffLineKind::Removed,
                        text: "古い ⭐️".to_string(),
                    })
                    .line(CodeDiffLine {
                        old_number: None,
                        new_number: Some(3),
                        kind: CodeDiffLineKind::Added,
                        text: "新しい ⭐️".to_string(),
                    }),
            )),
        )
        .item(katana_ui_core::molecule::DiagnosticItem::new(
            "warning",
            DiagnosticSeverity::Warning,
            "未使用の値",
            DiagnosticLocation::new("src/main.rs", 7, 4),
        ))
}

pub(super) fn scoped_diagnostics(scope_count: usize) -> DiagnosticsList {
    let mut list = DiagnosticsList::new("診断 ⭐️");
    let scopes = [
        ("all", "すべて ⭐️", "すべての診断 ⭐️"),
        ("active", "現在", "現在の範囲"),
    ];
    for (key, label, accessible_label) in scopes.into_iter().take(scope_count) {
        list = list.scope(key, label, accessible_label);
    }
    list.item(
        katana_ui_core::molecule::DiagnosticItem::new(
            "all",
            DiagnosticSeverity::Error,
            "全体 ⭐️",
            DiagnosticLocation::new("a.rs", 1, 1),
        )
        .scope("all"),
    )
    .item(
        katana_ui_core::molecule::DiagnosticItem::new(
            "active",
            DiagnosticSeverity::Warning,
            "現在",
            DiagnosticLocation::new("b.rs", 2, 1),
        )
        .scope("active"),
    )
}

#[test]
fn diagnostics_list_fails_closed_when_a_scope_label_cannot_be_rasterized() {
    let context = egui::Context::default();
    let mut adapter = EguiDiagnosticsListAdapter::new("invalid-scope-label")
        .expect("diagnostics adapter should initialize");
    let mut diagnostics = DiagnosticsList::new("Diagnostics").item(DiagnosticItem::new(
        "error",
        DiagnosticSeverity::Error,
        "Error",
        DiagnosticLocation::new("src/lib.rs", 1, 1),
    ));

    frame(&context, &mut adapter, &mut diagnostics, Vec::new())
        .expect("valid diagnostics frame must produce a retained plan");
    assert!(adapter.artifact_paint_plan().is_some());
    diagnostics.set_scopes(vec![(
        "all".to_owned(),
        String::new(),
        "All diagnostics".to_owned(),
    )]);

    let error = match frame(&context, &mut adapter, &mut diagnostics, Vec::new()) {
        Ok(_) => panic!("an empty scope label must fail closed"),
        Err(error) => error,
    };
    assert!(error.contains("platform text raster request must not be empty"));
    assert!(
        adapter.artifact_paint_plan().is_none(),
        "a failed frame must not expose the prior successful paint plan"
    );
}

pub(super) fn many_diagnostics() -> DiagnosticsList {
    (0..12).fold(DiagnosticsList::new("診断 ⭐️"), |list, index| {
        list.item(katana_ui_core::molecule::DiagnosticItem::new(
            format!("item-{index}"),
            if index % 2 == 0 {
                DiagnosticSeverity::Error
            } else {
                DiagnosticSeverity::Warning
            },
            format!("項目 {index} ⭐️"),
            DiagnosticLocation::new(format!("src/{index}.rs"), index + 1, 2),
        ))
    })
}
