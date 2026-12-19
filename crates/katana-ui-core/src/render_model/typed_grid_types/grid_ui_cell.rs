use super::{
    UiGridCell, UiGridCellAppearance, UiGridCellSpan, UiGridCoordinate, UiGridProps,
    UiGridViewport, UiGridVisibleRange, UiRect,
};

impl Default for UiGridCellSpan {
    fn default() -> Self {
        Self {
            anchor: UiGridCoordinate::default(),
            row_span: 1,
            column_span: 1,
        }
    }
}

impl Default for UiGridCell {
    fn default() -> Self {
        Self {
            coordinate: UiGridCoordinate::default(),
            bounds: UiRect::default(),
            clipped_bounds: UiRect::default(),
            text: String::new(),
            appearance: UiGridCellAppearance::default(),
            row_span: 1,
            column_span: 1,
            selected: false,
            active: false,
            frozen_row: false,
            frozen_column: false,
            accessibility_row_index: 0,
            accessibility_column_index: 0,
        }
    }
}

impl Default for UiGridProps {
    fn default() -> Self {
        Self {
            row_count: 0,
            column_count: 0,
            total_width: 0,
            total_height: 0,
            viewport: UiGridViewport::default(),
            visible_range: UiGridVisibleRange::default(),
            selection: None,
            active_cell: None,
            show_grid_lines: true,
            cells: Vec::new(),
        }
    }
}

pub(super) const fn default_grid_span() -> usize {
    1
}

pub(super) const fn default_show_grid_lines() -> bool {
    true
}
