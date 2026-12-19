use katana_ui_core::atom::Text;

use katana_ui_core::interaction::{RowHeightProvider, VirtualRange, VirtualizationConfig};

use katana_ui_core::molecule::{
    ChoiceItem, CommandPalette, CommandResultRow, DiagnosticId, DiagnosticItem, DiagnosticLocation,
    DiagnosticSeverity, DiagnosticsList, DiagnosticsListAction, List, SelectionList, TreeNode,
    TreeView,
};

use katana_ui_core::render_model::{UiCommonProps, UiTree};

const TOTAL_ROWS: usize = 100;

const ROW_HEIGHT: u32 = 10;

const VIEWPORT_OFFSET: u32 = 40;

const VIEWPORT_HEIGHT: u32 = 40;

const OVERSCAN: usize = 1;

const FOCUSED_ROW: usize = 80;

const LARGE_TOTAL_ROWS: usize = 10_000;

#[test]
fn keep_focused_row_announces_global_position() -> Result<(), String> {
    let range = tree_rows(TOTAL_ROWS)
        .virtualization(virtual_config(true))
        .virtual_range_model()
        .ok_or_else(|| "virtual range is missing".to_string())?;

    assert_eq!(Some(FOCUSED_ROW), range.focused_row.map(|it| it.index));
    assert_eq!(
        "row-80, 81 of 100",
        range.announce_row("row-80", FOCUSED_ROW)
    );
    Ok(())
}

#[test]
fn list_common_and_children_accessors_preserve_consumer_rows() {
    let list = List::new("Rows")
        .common(UiCommonProps::default().accessibility_label("Result rows"))
        .child(Text::new("first"))
        .child(Text::new("second"));

    assert_eq!(2, list.children().len());
    let tree = UiTree::new(list);
    assert_eq!("Result rows", tree.root().props().accessibility_label);
}

#[test]
fn diagnostics_virtualized_selection_stays_item_id_based() {
    let target = DiagnosticId::new("diagnostic-80");
    let mut diagnostics = diagnostics_rows(TOTAL_ROWS).virtualization(virtual_config(true));
    let events = diagnostics.apply_action(DiagnosticsListAction::Select(target.clone()));

    assert_eq!(
        [katana_ui_core::molecule::DiagnosticsListEvent::DiagnosticSelected { id: target }],
        events.as_slice()
    );
}

fn diagnostics_rows(count: usize) -> DiagnosticsList {
    (0..count).fold(DiagnosticsList::new("Diagnostics"), |list, index| {
        list.item(DiagnosticItem::new(
            format!("diagnostic-{index}"),
            DiagnosticSeverity::Warning,
            format!("row-{index}"),
            DiagnosticLocation::new("src/lib.rs", index as u32 + 1, 1),
        ))
    })
}

#[path = "list_like_virtualization_contract/rows_range_list.rs"]
mod rows_range_list;
use rows_range_list::{tree_rows, virtual_config};
