use super::{Canvas, UiTreeCanvasRenderer, UiTreeRenderArea};

use crate::render_model::{
    UiGridBorderLineStyle, UiGridBorderSide, UiGridCell, UiGridCellAppearance, UiGridCellBorders,
    UiGridProps, UiGridViewport, UiNode, UiNodeKind, UiRect,
};

use crate::theme::ThemeSnapshot;

const BACKGROUND: u32 = 0xFEFEFE;

const BORDER_COLOR: u32 = 0xAA3311;

const TEST_CELL_X: i32 = 1;

const BORDER_CELL_WIDTH: u32 = 20;

const STATE_CELL_WIDTH: u32 = 5;

const TEST_CELL_HEIGHT: u32 = 4;

const BORDER_ROW_SPACING: usize = 5;

const CLIPPED_CELL_WIDTH: u32 = 6;

const CLIPPED_CELL_HEIGHT: u32 = 4;

const CLIPPED_VIEWPORT_WIDTH: u32 = 10;

const CLIPPED_VIEWPORT_HEIGHT: u32 = 4;

const CLIPPED_AREA_WIDTH: usize = 4;

const CLIPPED_AREA_HEIGHT: usize = 4;

const NEGATIVE_CELL_WIDTH: u32 = 4;

const NEGATIVE_CELL_HEIGHT: u32 = 3;

const NEGATIVE_VIEWPORT_WIDTH: u32 = 8;

const NEGATIVE_VIEWPORT_HEIGHT: u32 = 6;

const CLIPPED_CANVAS_WIDTH: usize = 10;

const CLIPPED_CANVAS_HEIGHT: usize = 10;

#[test]
fn grid_renderer_uses_viewport_and_color_fallbacks_for_selected_and_active_cells() {
    let selected = state_cell(1, true, false);
    let active = state_cell(6, false, true);
    let canvas = render_grid(
        UiGridProps {
            total_width: 8,
            total_height: 12,
            show_grid_lines: true,
            cells: vec![selected, active],
            ..UiGridProps::default()
        },
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 12,
            height: 16,
            scroll_y: 0.0,
        },
        12,
        16,
    );

    assert_ne!(BACKGROUND, pixel_at(&canvas, 2, 2));
    assert_ne!(BACKGROUND, pixel_at(&canvas, 2, 7));
    assert_ne!(BACKGROUND, pixel_at(&canvas, 5, 2));
}

fn assert_negative_grid_cell_is_omitted() {
    let negative = UiGridCell {
        bounds: UiRect::new(-1, 0, NEGATIVE_CELL_WIDTH, NEGATIVE_CELL_HEIGHT),
        clipped_bounds: UiRect::new(-1, 0, NEGATIVE_CELL_WIDTH, NEGATIVE_CELL_HEIGHT),
        appearance: UiGridCellAppearance {
            borders: UiGridCellBorders {
                top: UiGridBorderSide::solid("#AA3311"),
                ..UiGridCellBorders::default()
            },
            ..UiGridCellAppearance::default()
        },
        ..UiGridCell::default()
    };
    let omitted = render_grid(
        UiGridProps {
            viewport: UiGridViewport {
                width: NEGATIVE_VIEWPORT_WIDTH,
                height: NEGATIVE_VIEWPORT_HEIGHT,
                ..UiGridViewport::default()
            },
            show_grid_lines: false,
            cells: vec![negative],
            ..UiGridProps::default()
        },
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: NEGATIVE_VIEWPORT_WIDTH as usize,
            height: NEGATIVE_VIEWPORT_HEIGHT as usize,
            scroll_y: 0.0,
        },
        NEGATIVE_VIEWPORT_WIDTH as usize,
        NEGATIVE_VIEWPORT_HEIGHT as usize,
    );
    assert_eq!(0, omitted.non_background_pixels(BACKGROUND));
}

fn state_cell(y: i32, selected: bool, active: bool) -> UiGridCell {
    UiGridCell {
        bounds: UiRect::new(TEST_CELL_X, y, STATE_CELL_WIDTH, TEST_CELL_HEIGHT),
        clipped_bounds: UiRect::new(TEST_CELL_X, y, STATE_CELL_WIDTH, TEST_CELL_HEIGHT),
        text: "A".to_owned(),
        selected,
        active,
        appearance: UiGridCellAppearance {
            fill_color: Some("invalid".to_owned()),
            text_color: Some("invalid".to_owned()),
            borders: UiGridCellBorders {
                right: UiGridBorderSide {
                    line_style: UiGridBorderLineStyle::Solid,
                    color: None,
                },
                ..UiGridCellBorders::default()
            },
            ..UiGridCellAppearance::default()
        },
        ..UiGridCell::default()
    }
}

fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> u32 {
    canvas.pixels()[y * canvas.width() + x]
}

#[path = "ui_tree_canvas_grid_regression_tests/grid_border_assert.rs"]
mod grid_border_assert;
use grid_border_assert::render_grid;
