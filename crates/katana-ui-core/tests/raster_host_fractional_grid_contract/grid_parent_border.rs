use super::*;

#[test]
fn aligned_bottom_border_stays_intact_at_the_grid_viewport_edge() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    assert_borders(&renderer, (60, 32), 2.0, 0.5, 0, 4, 16);
}

#[test]
fn parent_clip_keeps_plain_grid_lines_and_adjacent_fill_separate() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    for scale in [1.0, 2.0] {
        let pitch = scale as usize;
        for (offset, top) in [(0.0, 4), (0.5, 4), (0.75, 3), (1.0, 3)] {
            let tree = parent_clipped_grid_lines_tree(
                24,
                16,
                vec![
                    plain_grid_cell(4, 4, 12, 12, None),
                    plain_grid_cell(4, 16, 12, 8, Some("#1e1e1e")),
                ],
            );
            let source =
                render_source_with_canvas(&renderer, (24, 24), (24, 16), scale, offset, &tree);
            let shared_row = if scale == 2.0 && offset == 0.5 {
                top + 10
            } else {
                top + 11
            };
            let expected = [top, shared_row]
                .into_iter()
                .flat_map(|y| (y * pitch..(y + 1) * pitch).map(|row| (row, BORDER)))
                .collect::<Vec<_>>();
            assert_eq!(border_rows(&source, 8 * pitch), expected);
            let parent_bottom = 16 * pitch;
            assert!(
                source
                    .pixels()
                    .chunks(source.width())
                    .skip(parent_bottom)
                    .flatten()
                    .all(|pixel| *pixel == BACKGROUND),
                "grid lines escaped parent clip at pitch={pitch} offset={offset}"
            );
            assert_eq!(
                BORDER,
                source.pixels()[shared_row * pitch * source.width() + 8 * pitch]
            );
            assert_eq!(BACKGROUND, source.pixels()[8 * pitch * source.width()]);
        }
    }
}

#[test]
fn parent_clip_does_not_lose_grid_line_to_offscreen_next_row_owner() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    for scale in [1.0, 2.0] {
        let pitch = scale as usize;
        for (offset, top) in [(0.0, 4), (0.5, 4), (0.75, 3), (1.0, 3)] {
            let tree = parent_clipped_grid_lines_tree_with_grid_height(
                24,
                16,
                32,
                vec![
                    plain_grid_cell(4, 4, 12, 12, None),
                    plain_grid_cell(4, 16, 12, 8, Some("#1e1e1e")),
                ],
            );
            let source =
                render_source_with_canvas(&renderer, (24, 24), (24, 16), scale, offset, &tree);
            let expected_shared_row = if scale == 2.0 && offset == 0.5 {
                top + 10
            } else {
                top + 11
            };
            let expected_shared_rows = (expected_shared_row * pitch
                ..(expected_shared_row + 1) * pitch)
                .collect::<Vec<_>>();
            let actual_shared_rows = border_rows(&source, 8 * pitch)
                .into_iter()
                .map(|(row, _)| row)
                .filter(|row| *row >= expected_shared_row * pitch)
                .collect::<Vec<_>>();
            assert_eq!(
                expected_shared_rows, actual_shared_rows,
                "next-row owner escaped parent clip: scale={scale} offset={offset}"
            );
        }
    }
}

pub(super) fn parent_clipped_grid_lines_tree_with_grid_height(
    width: u32,
    height: u32,
    grid_height: u32,
    cells: Vec<UiGridCell>,
) -> UiNode {
    let grid = UiNode::new(UiNodeKind::Grid, "table").grid(UiGridProps {
        viewport: UiGridViewport {
            width,
            height: grid_height,
            ..UiGridViewport::default()
        },
        show_grid_lines: true,
        cells,
        ..UiGridProps::default()
    });
    let parent = UiNode::new(UiNodeKind::Column, "parent")
        .height(UiDimension::px(height as u16))
        .child(grid);
    UiNode::new(UiNodeKind::ScrollArea, "scroll")
        .scroll_area(UiScrollAreaProps {
            viewport_width: width,
            viewport_height: height,
            content_height: height + 16,
            ..UiScrollAreaProps::default()
        })
        .child(parent)
}

pub(super) fn border_cell(x: i32, y: i32, width: u32, height: u32) -> UiGridCell {
    UiGridCell {
        bounds: UiRect::new(x, y, width, height),
        clipped_bounds: UiRect::new(x, y, width, height),
        appearance: UiGridCellAppearance {
            borders: UiGridCellBorders {
                top: UiGridBorderSide::solid("#3c3c3c"),
                bottom: UiGridBorderSide::solid("#3c3c3c"),
                left: UiGridBorderSide::solid("#3c3c3c"),
                right: UiGridBorderSide::solid("#3c3c3c"),
            },
            ..UiGridCellAppearance::default()
        },
        ..UiGridCell::default()
    }
}

pub(super) fn plain_grid_cell(
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    fill_color: Option<&str>,
) -> UiGridCell {
    UiGridCell {
        bounds: UiRect::new(x, y, width, height),
        clipped_bounds: UiRect::new(x, y, width, height),
        appearance: UiGridCellAppearance {
            fill_color: fill_color.map(str::to_owned),
            ..Default::default()
        },
        ..Default::default()
    }
}
