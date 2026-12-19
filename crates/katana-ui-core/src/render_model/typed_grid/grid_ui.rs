use super::{
    UiGridCell, UiGridIndexRange, UiGridProps, UiGridValidationError, UiGridViewport, fmt,
};

impl UiGridIndexRange {
    #[must_use]
    pub const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    #[must_use]
    pub const fn contains(self, index: usize) -> bool {
        self.start <= index && index < self.end
    }

    #[must_use]
    pub const fn len(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.start >= self.end
    }
}

impl UiGridViewport {
    #[must_use]
    pub const fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            scroll_x: 0,
            scroll_y: 0,
        }
    }

    #[must_use]
    pub const fn scroll(mut self, scroll_x: u32, scroll_y: u32) -> Self {
        self.scroll_x = scroll_x;
        self.scroll_y = scroll_y;
        self
    }
}

impl UiGridProps {
    pub(super) fn validate_cell_span(
        &self,
        cell: &UiGridCell,
    ) -> Result<(), UiGridValidationError> {
        let row_end = cell.coordinate.row.saturating_add(cell.row_span);
        let column_end = cell.coordinate.column.saturating_add(cell.column_span);
        if cell.row_span == 0
            || cell.column_span == 0
            || row_end > self.row_count
            || column_end > self.column_count
        {
            return Err(UiGridValidationError::InvalidCellSpan {
                anchor: cell.coordinate,
            });
        }
        if crosses_boundary(cell.coordinate.row, row_end, self.visible_range.frozen_rows)
            || crosses_boundary(
                cell.coordinate.column,
                column_end,
                self.visible_range.frozen_columns,
            )
        {
            return Err(UiGridValidationError::CellSpanCrossesFrozenBoundary {
                anchor: cell.coordinate,
            });
        }
        Ok(())
    }
}

pub(super) fn cells_overlap(first: &UiGridCell, second: &UiGridCell) -> bool {
    let first_row_end = first.coordinate.row.saturating_add(first.row_span);
    let second_row_end = second.coordinate.row.saturating_add(second.row_span);
    let first_column_end = first.coordinate.column.saturating_add(first.column_span);
    let second_column_end = second.coordinate.column.saturating_add(second.column_span);
    first.coordinate.row < second_row_end
        && second.coordinate.row < first_row_end
        && first.coordinate.column < second_column_end
        && second.coordinate.column < first_column_end
}

pub(super) const fn crosses_boundary(start: usize, end: usize, boundary: usize) -> bool {
    start < boundary && boundary < end
}

impl fmt::Display for UiGridValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VisibleRangeOutsideGrid => write!(formatter, "grid visible range is invalid"),
            Self::ActiveCellOutsideGrid => {
                write!(formatter, "grid active cell is outside the grid")
            }
            Self::SelectionOutsideGrid => write!(formatter, "grid selection is outside the grid"),
            Self::CellOutsideGrid => write!(formatter, "grid cell is outside the grid"),
            Self::CellOutsideMaterializedRange { coordinate } => write!(
                formatter,
                "grid cell {},{} is outside the materialized range",
                coordinate.row, coordinate.column
            ),
            Self::DuplicateCell { coordinate } => write!(
                formatter,
                "grid cell {},{} is duplicated",
                coordinate.row, coordinate.column
            ),
            Self::AccessibilityIndexMismatch { coordinate } => write!(
                formatter,
                "grid cell {},{} has invalid accessibility indexes",
                coordinate.row, coordinate.column
            ),
            Self::InvalidCellSpan { anchor } => write!(
                formatter,
                "grid cell {},{} has an invalid span",
                anchor.row, anchor.column
            ),
            Self::OverlappingCellSpans { first, second } => write!(
                formatter,
                "grid spans {},{} and {},{} overlap",
                first.row, first.column, second.row, second.column
            ),
            Self::CellSpanCrossesFrozenBoundary { anchor } => write!(
                formatter,
                "grid span {},{} crosses a frozen boundary",
                anchor.row, anchor.column
            ),
        }
    }
}
