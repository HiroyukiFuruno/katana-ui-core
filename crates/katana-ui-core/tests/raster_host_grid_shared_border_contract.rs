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
fn shared_horizontal_grid_borders_are_one_logical_pixel_at_both_scales() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    for scale in [1.0, 2.0] {
        for offset in [0.0, 0.5, 8.0, 8.5] {
            let tree = scroll_tree(
                36,
                24,
                vec![
                    grid_cell(2, 0, 28, 8, None),
                    grid_cell(2, 8, 28, 8, None),
                    grid_cell(2, 16, 28, 8, None),
                ],
            );
            let source = render_source(&renderer, (36, 24), scale, offset, &tree);
            let presented =
                StorybookPresentation::present_frame_for_window(&source, 36, 24, BACKGROUND);
            assert_shared_border_runs(&source, 16, scale as usize, offset);
            assert_presented_borders(&presented, 8, &expected_rows(offset, 24));
        }
    }
}

#[test]
fn shared_vertical_grid_borders_are_one_logical_pixel_at_both_scales() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    for scale in [1.0, 2.0] {
        for offset in [0.0, 0.5, 8.0, 8.5] {
            let tree = scroll_tree(
                36,
                24,
                vec![
                    grid_cell(2, 0, 14, 24, None),
                    grid_cell(16, 0, 14, 24, None),
                ],
            );
            let source = render_source(&renderer, (36, 24), scale, offset, &tree);
            let presented =
                StorybookPresentation::present_frame_for_window(&source, 36, 24, BACKGROUND);
            assert_shared_vertical_runs(&source, 4, scale as usize, offset);
            assert_presented_vertical(&presented, 16, 24);
        }
    }
}

#[test]
fn merged_vertical_edges_keep_one_shared_border_at_both_scales() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let mut merged = grid_cell(2, 0, 20, 8, Some("#2d4a68"));
    merged.column_span = 2;
    let tree = grid_tree(
        32,
        8,
        vec![merged, grid_cell(22, 0, 10, 8, Some("#4a2d68"))],
    );

    for scale in [1.0, 2.0] {
        for offset in [0.0, 0.5] {
            let source = render_source(&renderer, (32, 8), scale, offset, &tree);
            let y = 4 * scale as usize;
            let shared_x = 22 * scale as usize;
            let interior_x = 12 * scale as usize;
            assert_eq!(GRID_BORDER, source.pixels()[y * source.width() + shared_x]);
            assert_ne!(
                GRID_BORDER,
                source.pixels()[y * source.width() + interior_x]
            );
        }
    }
}

#[test]
fn final_row_and_viewport_edge_keep_the_shared_border_continuous() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let tree = scroll_tree(
        36,
        16,
        vec![grid_cell(2, 0, 28, 8, None), grid_cell(2, 8, 28, 8, None)],
    );
    for (scale, offset) in [(1.0, 0.0), (2.0, 0.5), (2.0, 8.0)] {
        let source = render_source(&renderer, (36, 16), scale, offset, &tree);
        let presented =
            StorybookPresentation::present_frame_for_window(&source, 36, 16, BACKGROUND);
        assert_shared_border_runs(&source, 16, scale as usize, offset);
        assert_presented_borders(&presented, 8, &expected_rows(offset, 16));
    }
}

#[test]
fn merged_and_partial_cells_keep_background_and_explicit_borders_in_front() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let merged = UiGridCell {
        row_span: 2,
        column_span: 2,
        ..grid_cell(2, 0, 20, 16, Some("#2d4a68"))
    };
    let mut styled = grid_cell(22, 0, 8, 16, Some("#4a2d68"));
    styled.appearance.borders = UiGridCellBorders {
        bottom: UiGridBorderSide::solid("#aa5500"),
        ..UiGridCellBorders::default()
    };
    let cells = vec![
        merged,
        styled,
        grid_cell(4, 16, 6, 8, None),
        grid_cell(10, 16, 6, 8, None),
        grid_cell(18, 16, 3, 8, None),
        grid_cell(24, 16, 4, 8, Some("#2d4a68")),
    ];
    let tree = grid_tree(32, 24, cells);
    let source = render_source(&renderer, (32, 24), 2.0, 0.5, &tree);
    let presented = StorybookPresentation::present_frame_for_window(&source, 32, 24, BACKGROUND);

    for x in [5, 8, 11, 14, 19] {
        assert_eq!(MERGED_FILL, pixel(&presented, x, 15));
        assert_eq!(GRID_BORDER, pixel(&presented, x, 16));
    }
    for x in [3, 16, 17] {
        assert_eq!(GRID_BORDER, pixel(&presented, x, 15));
        assert_eq!(BACKGROUND, pixel(&presented, x, 16));
    }
    assert_eq!(MERGED_FILL, pixel(&presented, 8, 8));
    assert_eq!(PARTIAL_FILL, pixel(&presented, 25, 14));
    assert_eq!(EXPLICIT_BORDER, pixel(&presented, 25, 15));
    assert_eq!(GRID_BORDER, pixel(&presented, 25, 16));
    assert_eq!(MERGED_FILL, pixel(&presented, 25, 17));
}

#[test]
fn offscreen_neighbor_cannot_erase_the_viewport_bottom_border() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let tree = grid_tree(
        36,
        16,
        vec![grid_cell(2, 0, 28, 16, None), grid_cell(2, 16, 28, 8, None)],
    );

    for scale in [1.0, 2.0] {
        let source = render_source(&renderer, (36, 24), scale, 0.0, &tree);
        let presented =
            StorybookPresentation::present_frame_for_window(&source, 36, 24, BACKGROUND);
        assert_presented_borders(&presented, 8, &[0, 15]);
        assert_eq!(BACKGROUND, pixel(&presented, 8, 16));
    }
}

#[test]
fn vertical_shared_edges_cover_partial_final_and_offscreen_neighbors() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let mut partial = grid_cell(12, 2, 10, 4, Some("#4a2d68"));
    partial.appearance.borders.bottom = UiGridBorderSide::solid("#aa5500");
    let tree = grid_tree(
        32,
        8,
        vec![
            grid_cell(2, 0, 10, 8, Some("#2d4a68")),
            partial,
            grid_cell(22, 0, 10, 8, None),
            grid_cell(32, 0, 10, 8, None),
        ],
    );
    let source = render_source(&renderer, (32, 8), 1.0, 0.0, &tree);

    assert_eq!(GRID_BORDER, pixel(&source, 12, 3));
    assert_eq!(MERGED_FILL, pixel(&source, 11, 3));
    assert_eq!(GRID_BORDER, pixel(&source, 11, 1));
    assert_eq!(GRID_BORDER, pixel(&source, 11, 6));
    assert_eq!(PARTIAL_FILL, pixel(&source, 15, 3));
    assert_eq!(EXPLICIT_BORDER, pixel(&source, 15, 5));
    assert_eq!(GRID_BORDER, pixel(&source, 31, 3));
    assert_eq!(BACKGROUND, pixel(&source, 0, 3));
}

#[test]
fn non_overlapping_vertical_neighbor_keeps_exposed_right_edge() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let tree = grid_tree(
        24,
        12,
        vec![grid_cell(2, 0, 10, 4, None), grid_cell(12, 6, 10, 4, None)],
    );

    for scale in [1.0, 2.0] {
        let source = render_source(&renderer, (24, 12), scale, 0.0, &tree);
        let pitch = scale as usize;
        for y in pitch..3 * pitch {
            assert_eq!(GRID_BORDER, pixel(&source, 11 * pitch, y));
        }
        assert_eq!(BACKGROUND, pixel(&source, 11 * pitch, 7 * pitch));
        assert_eq!(GRID_BORDER, pixel(&source, 12 * pitch, 7 * pitch));
    }
}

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

fn pixel(canvas: &Canvas, x: usize, y: usize) -> u32 {
    canvas.pixels()[y * canvas.width() + x]
}

fn assert_shared_border_runs(canvas: &Canvas, x: usize, pitch: usize, offset: f32) {
    let rows = (0..canvas.height())
        .filter(|y| canvas.pixels()[y * canvas.width() + x] == GRID_BORDER)
        .collect::<Vec<_>>();
    let runs = contiguous_runs(&rows);
    assert!(
        runs.iter().all(|(start, end)| end - start == pitch),
        "pitch={pitch} offset={offset} rows={rows:?}"
    );
    assert!(
        runs.len() >= 2,
        "pitch={pitch} offset={offset} rows={rows:?}"
    );
}

fn assert_presented_borders(canvas: &Canvas, x: usize, expected: &[usize]) {
    let rows = (0..canvas.height())
        .filter(|y| canvas.pixels()[y * canvas.width() + x] == GRID_BORDER)
        .collect::<Vec<_>>();
    assert_eq!(expected, rows.as_slice());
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

fn contiguous_runs(rows: &[usize]) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    for &row in rows {
        if let Some((_, end)) = runs.last_mut()
            && row == *end
        {
            *end += 1;
            continue;
        }
        runs.push((row, row + 1));
    }
    runs
}

fn assert_shared_vertical_runs(canvas: &Canvas, y: usize, pitch: usize, offset: f32) {
    let columns = (0..canvas.width())
        .filter(|x| canvas.pixels()[y * canvas.width() + x] == GRID_BORDER)
        .collect::<Vec<_>>();
    let runs = contiguous_runs(&columns);
    assert!(
        runs.iter().any(|(start, end)| end - start == pitch),
        "pitch={pitch} offset={offset} columns={columns:?}"
    );
    assert!(
        !runs
            .iter()
            .any(|(start, end)| *start == 15 * pitch && end - start > pitch),
        "shared vertical border became wider: pitch={pitch} offset={offset} columns={columns:?}"
    );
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

fn render_source(
    renderer: &UiTreeCanvasRenderer,
    dimensions: (usize, usize),
    scale: f32,
    offset: f32,
    tree: &UiNode,
) -> Canvas {
    let (width, height) = dimensions;
    let mut source = Canvas::new_scaled(width, height, scale, BACKGROUND);
    renderer.render(
        &mut source,
        tree,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width,
            height,
            scroll_y: offset,
        },
    );
    source
}

fn scroll_tree(width: u32, height: u32, cells: Vec<UiGridCell>) -> UiNode {
    UiNode::new(UiNodeKind::ScrollArea, "scroll")
        .scroll_area(UiScrollAreaProps {
            viewport_width: width,
            viewport_height: height,
            content_height: height + 32,
            ..UiScrollAreaProps::default()
        })
        .child(grid_tree(width, height, cells))
}

fn grid_tree(width: u32, height: u32, cells: Vec<UiGridCell>) -> UiNode {
    UiNode::new(UiNodeKind::Grid, "grid").grid(UiGridProps {
        viewport: UiGridViewport {
            width,
            height,
            ..UiGridViewport::default()
        },
        show_grid_lines: true,
        cells,
        ..UiGridProps::default()
    })
}

fn grid_cell(x: i32, y: i32, width: u32, height: u32, fill: Option<&str>) -> UiGridCell {
    UiGridCell {
        bounds: UiRect::new(x, y, width, height),
        clipped_bounds: UiRect::new(x, y, width, height),
        appearance: UiGridCellAppearance {
            fill_color: fill.map(str::to_owned),
            ..UiGridCellAppearance::default()
        },
        ..UiGridCell::default()
    }
}
