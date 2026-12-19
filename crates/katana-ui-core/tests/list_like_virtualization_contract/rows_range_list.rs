use super::*;

#[test]
fn shared_config_produces_same_range_without_shared_state() -> Result<(), String> {
    let config = virtual_config(false);
    let list = list_rows(TOTAL_ROWS).virtualization(config.clone());
    let selection = selection_rows(TOTAL_ROWS).virtualization(config.clone());
    let tree = tree_rows(TOTAL_ROWS).virtualization(config.clone());
    let command = command_rows(TOTAL_ROWS).virtualization(config.clone());
    let diagnostics = diagnostics_rows(TOTAL_ROWS).virtualization(config);

    let ranges = [
        list.virtual_range_model(),
        selection.virtual_range_model(),
        tree.virtual_range_model(),
        command.virtual_range_model(),
        diagnostics.virtual_range_model(),
    ];

    for range in ranges {
        let range = range
            .as_ref()
            .ok_or_else(|| "virtual range is missing".to_string())?;
        assert_range(range);
    }
    assert_ne!(
        UiTree::new(list).root().props().state_id,
        UiTree::new(selection).root().props().state_id
    );
    Ok(())
}

#[test]
fn disabled_virtualization_preserves_full_list_rendering() {
    let tree = UiTree::new(list_rows(12).virtualization(VirtualizationConfig {
        enabled: false,
        ..virtual_config(false)
    }));

    assert_eq!(12, tree.root().children().len());
    assert_eq!(12, tree.root().props().interaction.item_count);
}

#[test]
fn list_public_props_expose_selection_and_virtual_range_state() {
    let tree = UiTree::new(
        list_rows(TOTAL_ROWS)
            .selected_index(1)
            .row_theme_slot("accent-row")
            .virtualization(virtual_config(true)),
    );
    let interaction = &tree.root().props().interaction;

    assert_eq!("accent-row", tree.root().props().common.theme_slot);
    assert!(interaction.has_selection);
    assert_eq!(1, interaction.selected_index);
    assert_eq!("3..9/100", interaction.value);
    assert_eq!(3, interaction.selection_start);
    assert_eq!(9, interaction.selection_end);
    assert_eq!("aria-setsize=100", interaction.dismiss_reason);
}

#[test]
fn ten_thousand_item_molecules_keep_rendered_rows_bounded() -> Result<(), String> {
    let config = VirtualizationConfig {
        total_count: LARGE_TOTAL_ROWS,
        viewport_offset: 1_000,
        viewport_height: 200,
        overscan: 3,
        ..virtual_config(false)
    };
    let allowed_rows = (config.viewport_height / ROW_HEIGHT) as usize + config.overscan * 2;
    let ranges = [
        list_rows(LARGE_TOTAL_ROWS)
            .virtualization(config.clone())
            .virtual_range_model(),
        selection_rows(LARGE_TOTAL_ROWS)
            .virtualization(config.clone())
            .virtual_range_model(),
        tree_rows(LARGE_TOTAL_ROWS)
            .virtualization(config.clone())
            .virtual_range_model(),
        command_rows(LARGE_TOTAL_ROWS)
            .virtualization(config.clone())
            .virtual_range_model(),
        diagnostics_rows(LARGE_TOTAL_ROWS)
            .virtualization(config)
            .virtual_range_model(),
    ];

    for range in ranges {
        let range = range.ok_or_else(|| "virtual range is missing".to_string())?;
        assert_eq!(LARGE_TOTAL_ROWS, range.total_count);
        assert!(range.rows.len() <= allowed_rows);
    }
    Ok(())
}

pub(super) fn assert_range(range: &VirtualRange) {
    assert_eq!(3, range.start);
    assert_eq!(9, range.end);
    assert_eq!(TOTAL_ROWS, range.total_count);
    assert_eq!(TOTAL_ROWS, range.aria_set_size);
    assert_eq!(6, range.rows.len());
}

pub(super) fn virtual_config(focused: bool) -> VirtualizationConfig {
    VirtualizationConfig {
        enabled: true,
        total_count: TOTAL_ROWS,
        viewport_offset: VIEWPORT_OFFSET,
        viewport_height: VIEWPORT_HEIGHT,
        overscan: OVERSCAN,
        row_height_provider: RowHeightProvider::Fixed { height: ROW_HEIGHT },
        keep_focused_in_window: focused,
        focused_index: focused.then_some(FOCUSED_ROW),
    }
}

pub(super) fn list_rows(count: usize) -> List {
    (0..count).fold(List::new("Rows"), |list, index| {
        list.child(Text::new(format!("row-{index}")))
    })
}

pub(super) fn selection_rows(count: usize) -> SelectionList {
    (0..count).fold(SelectionList::new("Selection"), |list, index| {
        list.item(ChoiceItem::new(
            format!("choice-{index}"),
            format!("row-{index}"),
        ))
    })
}

pub(super) fn tree_rows(count: usize) -> TreeView {
    (0..count).fold(TreeView::new("Tree"), |tree, index| {
        tree.item(TreeNode::new(
            format!("node-{index}"),
            format!("row-{index}"),
            0,
        ))
    })
}

pub(super) fn command_rows(count: usize) -> CommandPalette {
    (0..count).fold(CommandPalette::new("Commands"), |palette, index| {
        palette.result_row(CommandResultRow::new(
            format!("command-{index}"),
            format!("row-{index}"),
        ))
    })
}
