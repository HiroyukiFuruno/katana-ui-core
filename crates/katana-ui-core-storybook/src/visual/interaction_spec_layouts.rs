use super::{StorybookInteractionSpec, spec};

const LAYOUT_SPECS: [(&str, &str, &str, &str, &str, &str); 8] = [
    (
        "panel",
        "panel_scroll_preview",
        "panel_scroll_changed",
        "panel.scrollbar_visibility",
        "hidden",
        "panel_scroll=advanced",
    ),
    (
        "row",
        "row_align",
        "layout_changed",
        "layout.align",
        "center",
        "alignment=center",
    ),
    (
        "column",
        "column_align",
        "layout_changed",
        "layout.align",
        "center",
        "alignment=center",
    ),
    (
        "stack",
        "stack_reorder",
        "z_order_changed",
        "interaction.selected_index",
        "2",
        "z_order=2",
    ),
    (
        "grid",
        "grid_select",
        "grid_cell_selected",
        "interaction.selected_index",
        "1",
        "selected=1",
    ),
    (
        "scroll-area",
        "scroll_to",
        "scroll_changed",
        "interaction.value",
        "80",
        "scroll=80",
    ),
    (
        "split-pane",
        "split_drag",
        "split_ratio_changed",
        "interaction.value",
        "0.64",
        "ratio=0.64",
    ),
    (
        "align-center",
        "align_measure",
        "alignment_changed",
        "layout.align",
        "center",
        "centered=true",
    ),
];

pub(super) fn for_page(page: &str) -> Option<StorybookInteractionSpec> {
    let (_, action, event, setting, value, state) = LAYOUT_SPECS
        .iter()
        .find(|(candidate, ..)| *candidate == page)?;
    Some(spec(action, event, setting, value, state))
}
