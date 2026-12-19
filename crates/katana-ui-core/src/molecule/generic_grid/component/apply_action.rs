use super::{GenericGrid, GridAction, GridEvent, navigate_selection, select_coordinate};

impl GenericGrid {
    pub fn apply_action(&mut self, action: GridAction) -> GridEvent {
        let event = match action {
            GridAction::Select { coordinate, extend } => {
                let coordinate = self.span_anchor(coordinate);
                self.selection = select_coordinate(
                    self.selection,
                    coordinate,
                    extend,
                    self.row_count,
                    self.column_count,
                );
                self.selection_event()
            }
            GridAction::Navigate { intent, extend } => {
                let previous_active = self.active_coordinate();
                self.selection = navigate_selection(
                    self.selection,
                    intent,
                    extend,
                    self.row_count,
                    self.column_count,
                    self.viewport,
                    self.row_tracks.track_size(0),
                );
                self.normalize_navigation(previous_active, intent, extend);
                self.selection_event()
            }
            GridAction::ScrollTo { x, y } => {
                let before = self.viewport;
                self.viewport.scroll_x = x;
                self.viewport.scroll_y = y;
                let layout = self.layout();
                self.viewport.scroll_x = layout.columns.scroll_offset;
                self.viewport.scroll_y = layout.rows.scroll_offset;
                if self.viewport == before {
                    GridEvent::None
                } else {
                    GridEvent::Scrolled(self.viewport)
                }
            }
            GridAction::ClearSelection => {
                self.selection = None;
                GridEvent::SelectionChanged(None)
            }
        };
        self.last_event = event.clone();
        event
    }
}
