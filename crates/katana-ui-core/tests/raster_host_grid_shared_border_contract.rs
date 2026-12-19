#![cfg(feature = "raster-host")]

use katana_ui_core::raster_host::{
    Canvas, StorybookPresentation, UiTreeCanvasRenderer, UiTreeRenderArea,
};

use katana_ui_core::render_model::{
    UiGridBorderSide, UiGridCell, UiGridCellAppearance, UiGridCellBorders, UiGridProps,
    UiGridViewport, UiNode, UiNodeKind, UiRect, UiScrollAreaProps,
};

use katana_ui_core::theme::ThemeSnapshot;

const BACKGROUND: u32 = 0x1e1e1e;

const GRID_BORDER: u32 = 0x3c3c3c;

const MERGED_FILL: u32 = 0x2d4a68;

const PARTIAL_FILL: u32 = 0x4a2d68;

const EXPLICIT_BORDER: u32 = 0xaa5500;

#[test]
fn vertical_custom_borders_and_exposed_edges_survive_scale_and_fractional_scroll() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let mut left = grid_cell(2, 0, 10, 8, Some("#2d4a68"));
    left.appearance.borders.right = UiGridBorderSide::solid("#aa5500");
    let mut partial = grid_cell(12, 2, 10, 4, Some("#4a2d68"));
    partial.appearance.borders.left = UiGridBorderSide::solid("#0055aa");
    let tree = grid_tree(
        32,
        8,
        vec![
            left,
            partial,
            grid_cell(22, 0, 10, 8, None),
            grid_cell(32, 0, 10, 8, None),
        ],
    );

    for scale in [1.0, 2.0] {
        for offset in [0.0, 0.5, 8.0, 8.5] {
            let source = render_source(&renderer, (32, 8), scale, offset, &tree);
            let y = 4 * scale as usize;
            let partial_x = 12 * scale as usize;
            let exposed_x = 31 * scale as usize;
            assert_eq!(0x0055aa, source.pixels()[y * source.width() + partial_x]);
            assert_eq!(GRID_BORDER, source.pixels()[y * source.width() + exposed_x]);
        }
    }
}

fn expected_rows(offset: f32, height: usize) -> Vec<usize> {
    if height == 24 {
        if offset < 1.0 {
            vec![0, 8, 16, 23]
        } else {
            vec![0, 8, 15]
        }
    } else if offset < 1.0 {
        vec![0, 8, 15]
    } else {
        vec![0, 7]
    }
}

fn assert_presented_vertical(canvas: &Canvas, x: usize, height: usize) {
    let columns = (0..canvas.width())
        .filter(|column| canvas.pixels()[height / 2 * canvas.width() + column] == GRID_BORDER)
        .collect::<Vec<_>>();
    let runs = contiguous_runs(&columns);
    assert!(
        runs.iter()
            .any(|(start, end)| *start == x && end - start == 1),
        "shared vertical border is missing or misplaced: columns={columns:?}"
    );
    assert!(
        runs.iter().all(|(start, end)| end - start <= 1),
        "shared vertical border became wider: columns={columns:?}"
    );
}

#[path = "raster_host_grid_shared_border_contract/partial_neighbor_offscreen.rs"]
mod partial_neighbor_offscreen;
use partial_neighbor_offscreen::{grid_tree, render_source, scroll_tree};

#[path = "raster_host_grid_shared_border_contract/shared_at_borders.rs"]
mod shared_at_borders;
use shared_at_borders::{assert_presented_borders, contiguous_runs, grid_cell, pixel};
