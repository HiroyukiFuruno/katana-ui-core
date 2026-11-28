#[path = "dynamic_array_editor_story.rs"]
mod dynamic_array_editor_story;
use super::super::{StoryCatalog, StoryExample};
use super::molecule_virtualization;
use katana_ui_core::component::ComponentAction;
use katana_ui_core::interaction::UiAction;
use katana_ui_core::molecule::{
    CodeDiffLine, CodeDiffLineKind, DiagnosticAction, DiagnosticFixPreview, DiagnosticItem,
    DiagnosticKeyboardInput, DiagnosticLocation, DiagnosticSeverity, DiagnosticsGroupBy,
    DiagnosticsListAction, DiagnosticsListOptions, DiagnosticsSortBy, DisclosureTriggerArea,
    TreeLineStyle, TreeNode,
};
use katana_ui_core::{atom, molecule};

const DIAGNOSTIC_ERROR_LINE: u32 = 12;
const DIAGNOSTIC_ERROR_DIFF_LINE: usize = 12;
const DIAGNOSTIC_ERROR_COLUMN: u32 = 9;
const DIAGNOSTIC_WARNING_LINE: u32 = 24;
const DIAGNOSTIC_WARNING_COLUMN: u32 = 5;
const DIAGNOSTIC_TOOL_RESULT_LINE: u32 = 31;
const DIAGNOSTIC_TOOL_RESULT_COLUMN: u32 = 1;
const DIAGNOSTIC_FOCUSED_INDEX: usize = 8;
const TREE_FOCUSED_INDEX: usize = 18;
const TREE_LINE_WIDTH_PX: u8 = 1;
const TREE_ROOT_DEPTH: usize = 0;
const TREE_CHILD_DEPTH: usize = 1;
const TREE_ITEM_COUNT: usize = 2;

pub(super) fn examples() -> Vec<StoryExample> {
    vec![
        diagnostics_list_story(),
        dynamic_array_editor_story::story(),
        tree_view_story(),
    ]
}

fn diagnostics_list_story() -> StoryExample {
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

fn diagnostic_log(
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

fn diagnostic_error() -> DiagnosticItem {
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

fn diagnostic_warning() -> DiagnosticItem {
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

fn diagnostic_tool_result() -> DiagnosticItem {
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

fn tree_view_story() -> StoryExample {
    let virtualization = tree_view_virtualization();
    let mut tree = tree_view(&virtualization);
    let logs = tree_view_logs(&mut tree, &virtualization);
    StoryCatalog::interactive_story("tree-view", tree, logs)
}

fn tree_view_virtualization() -> katana_ui_core::interaction::VirtualizationConfig {
    molecule_virtualization::estimated_config(
        molecule_virtualization::TREE_TOTAL_COUNT,
        Some(TREE_FOCUSED_INDEX),
    )
}

fn tree_view(
    virtualization: &katana_ui_core::interaction::VirtualizationConfig,
) -> molecule::TreeView {
    molecule::TreeView::new("Tree view")
        .default_open(true)
        .line_display(true)
        .line_style(TreeLineStyle::Solid)
        .line_width(TREE_LINE_WIDTH_PX)
        .icons_visible(true)
        .directory_icon("<svg data-icon=\"branch\"/>")
        .file_icon("<svg data-icon=\"leaf\"/>")
        .tree_font_role("body")
        .tree_theme_id("dark")
        .empty_area_context_menu(true)
        .toggle_icon("<svg data-icon=\"chevron\"/>")
        .toggle_trigger_area(DisclosureTriggerArea::IconAndText)
        .item(
            TreeNode::new("atoms", "Atoms", TREE_ROOT_DEPTH)
                .directory()
                .expanded(true),
        )
        .item(
            TreeNode::new("controls", "Controls", TREE_CHILD_DEPTH)
                .directory()
                .expanded(true),
        )
        .item(
            TreeNode::new("button", "Button", TREE_CHILD_DEPTH + 1)
                .file()
                .selected(true),
        )
        .item_count(TREE_ITEM_COUNT)
        .child(molecule::VirtualizedTree::new(
            "Tree virtualization",
            virtualization.clone(),
        ))
        .child(atom::Badge::new(molecule_virtualization::compact_label(
            virtualization,
        )))
        .child(atom::Text::new("Parent"))
        .child(atom::Text::new("Child"))
}

fn tree_view_logs(
    tree: &mut molecule::TreeView,
    virtualization: &katana_ui_core::interaction::VirtualizationConfig,
) -> Vec<katana_ui_core::interaction::UiCallbackLog> {
    let result = tree.apply_action(&UiAction::click(tree.state_id().clone()));
    let mut logs = result.callback_log;
    logs.push(molecule_virtualization::log(
        tree.state_id().clone(),
        "tree_view_virtualization_range",
        virtualization,
    ));
    logs.push(katana_ui_core::interaction::UiCallbackLog::new(
        tree.state_id().clone(),
        "tree_icons_visible",
        "icons_visible=false markers=hidden",
        "icons_visible=true markers=branch+leaf",
    ));
    logs.push(katana_ui_core::interaction::UiCallbackLog::new(
        tree.state_id().clone(),
        "tree_marker_icons",
        "directory_icon=none file_icon=none",
        "directory_icon=branch file_icon=leaf",
    ));
    logs
}
