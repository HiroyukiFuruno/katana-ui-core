use super::{GenericGrid, GridCoordinate, GridNavigationIntent, visible_backward, visible_forward};

impl GenericGrid {
    pub(super) fn skip_hidden_tracks(
        &self,
        previous: GridCoordinate,
        candidate: GridCoordinate,
        intent: GridNavigationIntent,
    ) -> GridCoordinate {
        match intent {
            GridNavigationIntent::Left => GridCoordinate::new(
                candidate.row,
                visible_backward(&self.column_tracks, candidate.column).unwrap_or(previous.column),
            ),
            GridNavigationIntent::Right => GridCoordinate::new(
                candidate.row,
                visible_forward(&self.column_tracks, candidate.column, self.column_count)
                    .unwrap_or(previous.column),
            ),
            GridNavigationIntent::Home => GridCoordinate::new(
                candidate.row,
                visible_forward(&self.column_tracks, 0, self.column_count)
                    .unwrap_or(previous.column),
            ),
            GridNavigationIntent::End => GridCoordinate::new(
                candidate.row,
                visible_backward(&self.column_tracks, self.column_count.saturating_sub(1))
                    .unwrap_or(previous.column),
            ),
            GridNavigationIntent::Up | GridNavigationIntent::PageUp => GridCoordinate::new(
                visible_backward(&self.row_tracks, candidate.row).unwrap_or(previous.row),
                candidate.column,
            ),
            GridNavigationIntent::Down | GridNavigationIntent::PageDown => GridCoordinate::new(
                visible_forward(&self.row_tracks, candidate.row, self.row_count)
                    .unwrap_or(previous.row),
                candidate.column,
            ),
        }
    }
}
