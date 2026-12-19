use super::{
    ContextMenuAdapterError, ContextMenuPresentation, EguiContextMenuAdapter,
    EguiFileTreeContextMenuSelection, EguiFileTreeEvent, EguiFileTreeOptions, EguiFileTreeOutput,
    FileTree, FileTreeReadOnlyRow, FileTreeSnapshot, FileTreeState, OpenContextMenuTarget,
    PlatformTextRasterConfig, ROW_BACKGROUND_RGBA, ROW_SELECTED_RGBA, ROW_TEXT_COLOR,
    TextSurfaceContextTargetAnchor, keyboard_anchor, keyboard_context_requested, paint_style,
    pointer_anchor, raster_style, row_projection_fingerprint, secondary_pointer_press,
};

#[cfg(test)]
#[path = "file_tree_adapter_tests.rs"]
mod file_tree_adapter_tests;

#[path = "file_tree_replay.rs"]
mod file_tree_replay;

const ROW_LABEL_INSET_PX: f32 = 8.0;

const ROW_DEPTH_INDENT_PX: f32 = 16.0;

const ROW_FONT_SIZE_PX: f32 = 13.0;

/// KUC-owned retained egui FileTree surface.
pub struct EguiFileTreeAdapter {
    id: egui::Id,
    tree_state: FileTreeState,
    open_context_menu: Option<OpenContextMenuTarget>,
    pub(super) menu: EguiContextMenuAdapter,
}

fn row_rect(surface_rect: egui::Rect, index: usize, row_height: f32) -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(
            surface_rect.left(),
            surface_rect.top() + index as f32 * row_height,
        ),
        egui::vec2(surface_rect.width(), row_height),
    )
    .intersect(surface_rect)
}

fn paint_row(ui: &egui::Ui, row: &FileTreeReadOnlyRow, rect: egui::Rect, selected: bool) {
    ui.painter().rect_filled(
        rect,
        0.0,
        if selected {
            ROW_SELECTED_RGBA
        } else {
            ROW_BACKGROUND_RGBA
        },
    );
    ui.painter().text(
        rect.left_center()
            + egui::vec2(
                ROW_LABEL_INSET_PX + row.depth as f32 * ROW_DEPTH_INDENT_PX,
                0.0,
            ),
        egui::Align2::LEFT_CENTER,
        row.label.rsplit('/').next().unwrap_or(row.label.as_str()),
        egui::FontId::proportional(ROW_FONT_SIZE_PX),
        ROW_TEXT_COLOR,
    );
}

fn selected_events(
    events: Vec<crate::molecule::selection::ContextMenuEvent>,
    open: &mut Option<OpenContextMenuTarget>,
    snapshot: &FileTreeSnapshot,
) -> Vec<EguiFileTreeEvent> {
    let mut selections = Vec::new();
    for event in events {
        let crate::molecule::selection::ContextMenuEvent::ItemSelected { command, .. } = event
        else {
            continue;
        };
        let Some(open_target) = open.take() else {
            continue;
        };
        if snapshot.contains_projection(&open_target) {
            selections.push(EguiFileTreeEvent::ContextMenuSelected(
                EguiFileTreeContextMenuSelection {
                    row_id: open_target.row_id,
                    item_id: command,
                },
            ));
        }
    }
    selections
}

#[path = "file_tree_adapter/show_menu_open.rs"]
mod show_menu_open;
