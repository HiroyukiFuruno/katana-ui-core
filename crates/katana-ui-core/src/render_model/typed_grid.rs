pub use super::typed_grid_border::{UiGridBorderLineStyle, UiGridBorderSide, UiGridCellBorders};

pub use super::typed_grid_types::{
    UiGridCell, UiGridCellAppearance, UiGridCellSpan, UiGridCoordinate, UiGridDataBar,
    UiGridHorizontalAlignment, UiGridIcon, UiGridIndexRange, UiGridProps, UiGridRating,
    UiGridSelection, UiGridValidationError, UiGridVerticalAlignment, UiGridViewport,
    UiGridVisibleRange, UiGridWrapMode,
};

use std::collections::HashSet;

use std::fmt;

#[path = "typed_grid/grid_ui.rs"]
mod grid_ui;
use grid_ui::cells_overlap;

#[path = "typed_grid/validate_grid_ui.rs"]
mod validate_grid_ui;
