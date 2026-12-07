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

impl EguiFileTreeAdapter {
    pub fn new(
        id_source: impl std::hash::Hash + std::fmt::Debug,
    ) -> Result<Self, ContextMenuAdapterError> {
        let id = egui::Id::unique(id_source);
        Ok(Self {
            id,
            tree_state: FileTreeState::default(),
            open_context_menu: None,
            menu: EguiContextMenuAdapter::new(PlatformTextRasterConfig::default())?,
        })
    }

    /// Renders the projection and returns only generic opaque menu selections.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        options: &EguiFileTreeOptions,
    ) -> Result<EguiFileTreeOutput, ContextMenuAdapterError> {
        let state = self.tree_state.clone();
        let snapshot = FileTreeSnapshot::from_options(options, &state);
        self.drop_stale_menu(&snapshot);
        let (surface_rect, row_height) = self.allocate_surface(ui, options, &state);
        let focused_row_id = self.show_rows(ui, options, &snapshot, surface_rect, row_height);
        self.open_keyboard_menu(
            ui,
            &snapshot,
            surface_rect,
            row_height,
            focused_row_id.as_deref(),
        );
        let replayed = self.take_valid_replay_events(ui, &snapshot, options);
        let mut output = self.show_menu(ui, options, &snapshot)?;
        let mut events = replayed;
        events.append(&mut output.events);
        self.record_current_pass_events(ui.ctx(), &events, &snapshot);
        output.events = events;
        Ok(output)
    }

    fn drop_stale_menu(&mut self, snapshot: &FileTreeSnapshot) {
        if self
            .open_context_menu
            .as_ref()
            .is_some_and(|open| !snapshot.contains_projection(open))
        {
            /* WHY: A retained menu may never migrate from a deleted/replaced row. */
            self.open_context_menu = None;
        }
    }

    fn allocate_surface(
        &self,
        ui: &mut egui::Ui,
        options: &EguiFileTreeOptions,
        state: &FileTreeState,
    ) -> (egui::Rect, f32) {
        let width = ui.available_width().max(1.0);
        let row_height = crate::molecule::structured::TreeView::row_height() as f32;
        let content_height = FileTree::content_height_with_state(&options.items, 1, state) as f32;
        let (surface_rect, _) = ui.allocate_exact_size(
            egui::vec2(width, content_height.max(row_height)),
            egui::Sense::hover(),
        );
        (surface_rect, row_height)
    }

    fn show_rows(
        &mut self,
        ui: &mut egui::Ui,
        options: &EguiFileTreeOptions,
        snapshot: &FileTreeSnapshot,
        surface_rect: egui::Rect,
        row_height: f32,
    ) -> Option<String> {
        let mut focused_row_id = None;
        for (row_index, row) in snapshot.rows.iter().enumerate() {
            if self.show_row(
                ui,
                options,
                row,
                row_rect(surface_rect, row_index, row_height),
            ) {
                focused_row_id = Some(row.id.clone());
            }
        }
        focused_row_id
    }

    fn show_row(
        &mut self,
        ui: &mut egui::Ui,
        options: &EguiFileTreeOptions,
        row: &FileTreeReadOnlyRow,
        rect: egui::Rect,
    ) -> bool {
        let response = ui.interact(rect, self.id.with(("row", &row.id)), egui::Sense::click());
        let secondary_open = response.enabled()
            && ui.rect_contains_pointer(rect)
            && (response.secondary_clicked() || secondary_pointer_press(ui, rect));
        paint_row(ui, row, rect, options.selected_id == row.id);
        if response.clicked() || secondary_open {
            response.request_focus();
        }
        if secondary_open {
            self.open_menu_for(row, pointer_anchor(response.rect, ui));
        }
        response.enabled() && response.has_focus()
    }

    fn open_keyboard_menu(
        &mut self,
        ui: &egui::Ui,
        snapshot: &FileTreeSnapshot,
        surface_rect: egui::Rect,
        row_height: f32,
        focused_row_id: Option<&str>,
    ) {
        let Some((index, row)) = keyboard_context_requested(ui)
            .then_some(focused_row_id)
            .flatten()
            .and_then(|row_id| snapshot.indexed_row(row_id))
        else {
            return;
        };
        self.open_menu_for(
            row,
            keyboard_anchor(row_rect(surface_rect, index, row_height), ui),
        );
    }

    fn show_menu(
        &mut self,
        ui: &mut egui::Ui,
        options: &EguiFileTreeOptions,
        snapshot: &FileTreeSnapshot,
    ) -> Result<EguiFileTreeOutput, ContextMenuAdapterError> {
        self.menu.synchronize_presentation(ContextMenuPresentation {
            visible: self.open_context_menu.is_some(),
            items: options.context_menu_items.clone(),
        });
        if !ui.is_enabled() {
            return Ok(EguiFileTreeOutput { events: Vec::new() });
        }
        let menu_output = self.menu.show(ui, &raster_style(), &paint_style())?;
        Ok(EguiFileTreeOutput {
            events: selected_events(menu_output.events, &mut self.open_context_menu, snapshot),
        })
    }

    fn open_menu_for(&mut self, row: &FileTreeReadOnlyRow, anchor: TextSurfaceContextTargetAnchor) {
        self.open_context_menu = Some(OpenContextMenuTarget {
            row_id: row.id.clone(),
            projection_fingerprint: row_projection_fingerprint(row),
        });
        self.menu.request_open(anchor);
    }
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
