use super::{
    CodeDiffLine, CodeDiffLineKind, DIAGNOSTIC_ERROR_COLUMN, DIAGNOSTIC_ERROR_DIFF_LINE,
    DIAGNOSTIC_ERROR_LINE, DIAGNOSTIC_FOCUSED_INDEX, DIAGNOSTIC_TOOL_RESULT_COLUMN,
    DIAGNOSTIC_TOOL_RESULT_LINE, DIAGNOSTIC_WARNING_COLUMN, DIAGNOSTIC_WARNING_LINE,
    DiagnosticAction, DiagnosticFixPreview, DiagnosticItem, DiagnosticKeyboardInput,
    DiagnosticLocation, DiagnosticSeverity, DiagnosticsGroupBy, DiagnosticsListAction,
    DiagnosticsListOptions, DiagnosticsSortBy, StoryCatalog, StoryExample, TREE_FOCUSED_INDEX,
    atom, dynamic_array_editor_story, molecule, molecule_virtualization, tree_view, tree_view_logs,
};

pub(in super::super) fn examples() -> Vec<StoryExample> {
    vec![
        diagnostics_list_story(),
        dynamic_array_editor_story::story(),
        tree_view_story(),
    ]
}

pub(super) fn diagnostics_list_story() -> StoryExample {
    let virtualization = molecule_virtualization::fixed_config(
        molecule_virtualization::DIAGNOSTIC_TOTAL_COUNT,
        Some(DIAGNOSTIC_FOCUSED_INDEX),
    );
    let mut diagnostics = molecule::DiagnosticsList::new("Diagnostics")
        .option(DiagnosticsListOptions {
            group_by: DiagnosticsGroupBy::Severity,
            sort_by: DiagnosticsSortBy::Severity,
            severity_filter: [DiagnosticSeverity::Error, DiagnosticSeverity::Warning]
                .into_iter()
                .collect(),
            ..DiagnosticsListOptions::default()
        })
        .item(diagnostic_error())
        .item(diagnostic_warning())
        .item(diagnostic_tool_result())
        .empty_slot(atom::Text::new("No diagnostics"))
        .loading_slot(atom::Text::new("Loading diagnostics"))
        .bulk_preview(
            molecule::ModalOverlay::new("Bulk fix preview")
                .child(atom::Text::new("Apply all safe quick fixes")),
        );
    let target = diagnostics.state_id().clone();
    let preview = diagnostics.apply_action(DiagnosticsListAction::ToggleFixPreview(
        molecule::DiagnosticId::new("syntax-error"),
    ));
    let bulk = diagnostics.apply_action(DiagnosticsListAction::OpenBulkPreview);
    let select =
        diagnostics.apply_action(DiagnosticsListAction::Keyboard(DiagnosticKeyboardInput::F8));
    let apply = diagnostics.apply_action(DiagnosticsListAction::Keyboard(
        DiagnosticKeyboardInput::Space,
    ));
    let logs = vec![
        diagnostic_log(&target, "diagnostic_fix_preview", "expanded=false", preview),
        diagnostic_log(&target, "diagnostic_bulk_preview", "open=false", bulk),
        diagnostic_log(&target, "diagnostic_select_error", "selected=none", select),
        diagnostic_log(&target, "diagnostic_apply_fix", "applied=false", apply),
        molecule_virtualization::log(
            target.clone(),
            "diagnostics_list_virtualization_range",
            &virtualization,
        ),
    ];
    StoryCatalog::interactive_story("diagnostics-list", diagnostics, logs)
}

pub(super) fn diagnostic_log(
    target: &katana_ui_core::render_model::UiStateId,
    action: &str,
    before: &str,
    events: Vec<katana_ui_core::molecule::DiagnosticsListEvent>,
) -> katana_ui_core::interaction::UiCallbackLog {
    katana_ui_core::interaction::UiCallbackLog::new(
        target.clone(),
        action,
        before,
        format!("events={events:?}"),
    )
}

pub(super) fn diagnostic_error() -> DiagnosticItem {
    DiagnosticItem::new(
        "syntax-error",
        DiagnosticSeverity::Error,
        "Missing semicolon",
        DiagnosticLocation::new(
            "crates/katana-ui-core/src/lib.rs",
            DIAGNOSTIC_ERROR_LINE,
            DIAGNOSTIC_ERROR_COLUMN,
        ),
    )
    .source("rustc")
    .quickfix(DiagnosticAction::new(
        "insert-semicolon",
        "Insert semicolon",
    ))
    .fix_preview(DiagnosticFixPreview::new(
        molecule::CodeDiff::new("Fix preview").line(CodeDiffLine {
            old_number: Some(DIAGNOSTIC_ERROR_DIFF_LINE),
            new_number: Some(DIAGNOSTIC_ERROR_DIFF_LINE),
            kind: CodeDiffLineKind::Added,
            text: "let value = compute();".to_string(),
        }),
    ))
}

pub(super) fn diagnostic_warning() -> DiagnosticItem {
    DiagnosticItem::new(
        "unused-import",
        DiagnosticSeverity::Warning,
        "Unused import",
        DiagnosticLocation::new(
            "crates/katana-ui-core/src/story.rs",
            DIAGNOSTIC_WARNING_LINE,
            DIAGNOSTIC_WARNING_COLUMN,
        ),
    )
    .source("clippy")
    .quickfix(DiagnosticAction::new("remove-import", "Remove import"))
}

pub(super) fn diagnostic_tool_result() -> DiagnosticItem {
    DiagnosticItem::new(
        "format-hint",
        DiagnosticSeverity::Warning,
        "Formatter tool result",
        DiagnosticLocation::new(
            "crates/katana-ui-core/src/story.rs",
            DIAGNOSTIC_TOOL_RESULT_LINE,
            DIAGNOSTIC_TOOL_RESULT_COLUMN,
        ),
    )
    .source("katana-format")
}

pub(super) fn tree_view_story() -> StoryExample {
    let virtualization = tree_view_virtualization();
    let mut tree = tree_view(&virtualization);
    let logs = tree_view_logs(&mut tree, &virtualization);
    StoryCatalog::interactive_story("tree-view", tree, logs)
}

pub(super) fn tree_view_virtualization() -> katana_ui_core::interaction::VirtualizationConfig {
    molecule_virtualization::estimated_config(
        molecule_virtualization::TREE_TOTAL_COUNT,
        Some(TREE_FOCUSED_INDEX),
    )
}
