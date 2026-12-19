#![cfg(feature = "raster-host")]

use katana_ui_core::raster_host::{
    Canvas, StorybookPresentation, UiTreeCanvasRenderer, UiTreeRenderArea,
};

use katana_ui_core::render_model::{
    UiDimension, UiGridBorderLineStyle, UiGridBorderSide, UiGridCell, UiGridCellAppearance,
    UiGridCellBorders, UiGridProps, UiGridViewport, UiNode, UiNodeKind, UiRect, UiScrollAreaProps,
};

use katana_ui_core::theme::ThemeSnapshot;

const BACKGROUND: u32 = 0x1e1e1e;

const BORDER: u32 = 0x3c3c3c;

#[path = "raster_host_fractional_grid_contract/scroll_render_source.rs"]
mod scroll_render_source;
use scroll_render_source::{
    grid_scroll_tree, parent_clipped_grid_tree, render_source, render_source_with_canvas,
};

#[path = "raster_host_fractional_grid_contract/grid_parent_border.rs"]
mod grid_parent_border;
use grid_parent_border::{
    border_cell, parent_clipped_grid_lines_tree_with_grid_height, plain_grid_cell,
};

#[path = "raster_host_fractional_grid_contract/border_grid_color.rs"]
mod border_grid_color;
use border_grid_color::{assert_borders, border_rows, parent_clipped_grid_lines_tree};
