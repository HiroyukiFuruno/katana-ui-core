use super::*;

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

pub(super) fn pixel(canvas: &Canvas, x: usize, y: usize) -> u32 {
    canvas.pixels()[y * canvas.width() + x]
}

pub(super) fn assert_shared_border_runs(canvas: &Canvas, x: usize, pitch: usize, offset: f32) {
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

pub(super) fn assert_presented_borders(canvas: &Canvas, x: usize, expected: &[usize]) {
    let rows = (0..canvas.height())
        .filter(|y| canvas.pixels()[y * canvas.width() + x] == GRID_BORDER)
        .collect::<Vec<_>>();
    assert_eq!(expected, rows.as_slice());
}

pub(super) fn contiguous_runs(rows: &[usize]) -> Vec<(usize, usize)> {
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

pub(super) fn assert_shared_vertical_runs(canvas: &Canvas, y: usize, pitch: usize, offset: f32) {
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

pub(super) fn grid_cell(x: i32, y: i32, width: u32, height: u32, fill: Option<&str>) -> UiGridCell {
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
