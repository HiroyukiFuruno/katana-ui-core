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

#[path = "molecule_heavy/diagnostic_story_tree.rs"]
mod diagnostic_story_tree;
pub(super) use diagnostic_story_tree::examples;
