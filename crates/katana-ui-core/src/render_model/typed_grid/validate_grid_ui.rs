use super::{
    HashSet, UiGridCellSpan, UiGridCoordinate, UiGridProps, UiGridSelection, UiGridValidationError,
    cells_overlap,
};

impl UiGridCoordinate {
    #[must_use]
    pub const fn new(row: usize, column: usize) -> Self {
        Self { row, column }
    }
}

impl UiGridCellSpan {
    #[must_use]
    pub const fn new(anchor: UiGridCoordinate, row_span: usize, column_span: usize) -> Self {
        Self {
            anchor,
            row_span,
            column_span,
        }
    }
}

impl UiGridSelection {
    #[must_use]
    pub const fn new(anchor: UiGridCoordinate, active: UiGridCoordinate) -> Self {
        Self {
            anchor,
            active,
            start: UiGridCoordinate::new(
                if anchor.row < active.row {
                    anchor.row
                } else {
                    active.row
                },
                if anchor.column < active.column {
                    anchor.column
                } else {
                    active.column
                },
            ),
            end: UiGridCoordinate::new(
                if anchor.row > active.row {
                    anchor.row
                } else {
                    active.row
                },
                if anchor.column > active.column {
                    anchor.column
                } else {
                    active.column
                },
            ),
        }
    }

    #[must_use]
    pub const fn contains(self, coordinate: UiGridCoordinate) -> bool {
        self.start.row <= coordinate.row
            && coordinate.row <= self.end.row
            && self.start.column <= coordinate.column
            && coordinate.column <= self.end.column
    }
}

impl UiGridProps {
    pub fn validate(&self) -> Result<(), UiGridValidationError> {
        self.validate_ranges()?;
        if let Some(active) = self.active_cell {
            self.validate_coordinate(active, UiGridValidationError::ActiveCellOutsideGrid)?;
        }
        if let Some(selection) = self.selection {
            for coordinate in [
                selection.anchor,
                selection.active,
                selection.start,
                selection.end,
            ] {
                self.validate_coordinate(coordinate, UiGridValidationError::SelectionOutsideGrid)?;
            }
        }
        self.validate_cells()
    }

    pub(super) fn validate_ranges(&self) -> Result<(), UiGridValidationError> {
        let range = self.visible_range;
        if range.rows.start > range.rows.end
            || range.rows.end > self.row_count
            || range.columns.start > range.columns.end
            || range.columns.end > self.column_count
            || range.frozen_rows > self.row_count
            || range.frozen_columns > self.column_count
        {
            return Err(UiGridValidationError::VisibleRangeOutsideGrid);
        }
        Ok(())
    }

    pub(super) fn validate_cells(&self) -> Result<(), UiGridValidationError> {
        self.validate_cell_spans()?;
        let mut seen = HashSet::with_capacity(self.cells.len());
        for cell in &self.cells {
            if !self.coordinate_is_materialized(cell.coordinate) {
                return Err(UiGridValidationError::CellOutsideMaterializedRange {
                    coordinate: cell.coordinate,
                });
            }
            if !seen.insert(cell.coordinate) {
                return Err(UiGridValidationError::DuplicateCell {
                    coordinate: cell.coordinate,
                });
            }
            let expected_row = cell.coordinate.row.saturating_add(1);
            let expected_column = cell.coordinate.column.saturating_add(1);
            if cell.accessibility_row_index != expected_row
                || cell.accessibility_column_index != expected_column
            {
                return Err(UiGridValidationError::AccessibilityIndexMismatch {
                    coordinate: cell.coordinate,
                });
            }
        }
        Ok(())
    }

    pub(super) fn validate_cell_spans(&self) -> Result<(), UiGridValidationError> {
        for (index, cell) in self.cells.iter().enumerate() {
            self.validate_coordinate(cell.coordinate, UiGridValidationError::CellOutsideGrid)?;
            self.validate_cell_span(cell)?;
            if let Some(overlapping) = self.cells[..index]
                .iter()
                .find(|other| other.coordinate != cell.coordinate && cells_overlap(cell, other))
            {
                return Err(UiGridValidationError::OverlappingCellSpans {
                    first: overlapping.coordinate,
                    second: cell.coordinate,
                });
            }
        }
        Ok(())
    }

    pub(super) fn validate_coordinate(
        &self,
        coordinate: UiGridCoordinate,
        error: UiGridValidationError,
    ) -> Result<(), UiGridValidationError> {
        if coordinate.row >= self.row_count || coordinate.column >= self.column_count {
            return Err(error);
        }
        Ok(())
    }

    pub(super) fn coordinate_is_materialized(&self, coordinate: UiGridCoordinate) -> bool {
        let range = self.visible_range;
        let row_allowed = coordinate.row < range.frozen_rows || range.rows.contains(coordinate.row);
        let column_allowed =
            coordinate.column < range.frozen_columns || range.columns.contains(coordinate.column);
        row_allowed && column_allowed
    }
}

impl std::error::Error for UiGridValidationError {}
