use super::{
    ContextMenuAdapterError, ContextMenuPresentation, EguiContextMenuAdapter, EguiFileTreeAdapter,
    EguiFileTreeOptions, EguiFileTreeOutput, FileTree, FileTreeReadOnlyRow, FileTreeSnapshot,
    FileTreeState, OpenContextMenuTarget, PlatformTextRasterConfig, TextSurfaceContextTargetAnchor,
    keyboard_anchor, keyboard_context_requested, paint_row, paint_style, pointer_anchor,
    raster_style, row_projection_fingerprint, row_rect, secondary_pointer_press, selected_events,
};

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

    pub(super) fn drop_stale_menu(&mut self, snapshot: &FileTreeSnapshot) {
        if self
            .open_context_menu
            .as_ref()
            .is_some_and(|open| !snapshot.contains_projection(open))
        {
            /* WHY: A retained menu may never migrate from a deleted/replaced row. */
            self.open_context_menu = None;
        }
    }

    pub(super) fn allocate_surface(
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

    pub(super) fn show_rows(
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

    pub(super) fn show_row(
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

    pub(super) fn open_keyboard_menu(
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

    pub(super) fn show_menu(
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

    pub(super) fn open_menu_for(
        &mut self,
        row: &FileTreeReadOnlyRow,
        anchor: TextSurfaceContextTargetAnchor,
    ) {
        self.open_context_menu = Some(OpenContextMenuTarget {
            row_id: row.id.clone(),
            projection_fingerprint: row_projection_fingerprint(row),
        });
        self.menu.request_open(anchor);
    }
}
