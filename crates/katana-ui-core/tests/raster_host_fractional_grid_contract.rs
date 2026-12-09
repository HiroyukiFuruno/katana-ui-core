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

#[test]
fn fractional_scroll_preserves_grid_border_color_at_both_scales() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    for scale in [1.0, 2.0] {
        for (offset, top) in [(0.0, 4), (0.25, 4), (0.5, 4), (0.75, 3), (1.0, 3)] {
            assert_borders(&renderer, (60, 32), scale, offset, 0, top, 32);
        }
    }
}

#[test]
fn grid_borders_keep_full_color_in_a_scrolled_window() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    for offset in [4651.0, 4651.5] {
        assert_borders(&renderer, (1280, 900), 2.0, offset, 4827, 180, 32);
    }
}

#[test]
fn aligned_bottom_border_stays_intact_at_the_grid_viewport_edge() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    assert_borders(&renderer, (60, 32), 2.0, 0.5, 0, 4, 16);
}

#[test]
fn adjacent_cell_fill_does_not_erase_an_aligned_border() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let upper = border_cell(4, 4, 24, 12);
    let lower = UiGridCell {
        bounds: UiRect::new(4, 16, 24, 12),
        clipped_bounds: UiRect::new(4, 16, 24, 12),
        appearance: UiGridCellAppearance {
            fill_color: Some("#1e1e1e".into()),
            ..Default::default()
        },
        ..Default::default()
    };
    let tree = grid_scroll_tree(60, 32, 0, 32, vec![upper, lower]);
    let source = render_source(&renderer, (60, 32), 2.0, 0.5, &tree);
    let presented = StorybookPresentation::present_frame_for_window(&source, 60, 32, BACKGROUND);
    assert_eq!(
        border_rows(&source, 32),
        [(8, BORDER), (9, BORDER), (30, BORDER), (31, BORDER)]
    );
    assert_eq!(border_rows(&presented, 16), [(4, BORDER), (15, BORDER)]);
}

#[test]
fn grid_bottom_border_keeps_physical_rows_inside_parent_clip() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    for scale in [1.0, 2.0] {
        let pitch = scale as usize;
        for (offset, top) in [(0.0, 4), (0.5, 4), (0.75, 3), (1.0, 3)] {
            let cells = vec![
                border_cell(4, 4, 12, 12),
                UiGridCell {
                    bounds: UiRect::new(4, 16, 12, 8),
                    clipped_bounds: UiRect::new(4, 16, 12, 8),
                    appearance: UiGridCellAppearance {
                        fill_color: Some("#3c3c3c".into()),
                        ..Default::default()
                    },
                    ..Default::default()
                },
            ];
            let tree = parent_clipped_grid_tree(24, 16, cells);
            let source =
                render_source_with_canvas(&renderer, (24, 24), (24, 16), scale, offset, &tree);
            let bottom_top = if scale == 2.0 && offset == 0.5 {
                top + 10
            } else {
                top + 11
            };
            let expected = [top, bottom_top]
                .into_iter()
                .flat_map(|y| (y * pitch..(y + 1) * pitch).map(|row| (row, BORDER)))
                .collect::<Vec<_>>();
            assert_eq!(
                border_rows(&source, 8 * pitch),
                expected,
                "source pitch={pitch} offset={offset}"
            );
            let parent_bottom = 16 * pitch;
            assert!(
                source
                    .pixels()
                    .chunks(source.width())
                    .skip(parent_bottom)
                    .flatten()
                    .all(|pixel| *pixel == BACKGROUND),
                "grid drawing escaped its parent clip at pitch={pitch} offset={offset}"
            );

            let presented =
                StorybookPresentation::present_frame_for_window(&source, 24, 24, BACKGROUND);
            assert_eq!(
                border_rows(&presented, 8),
                [(top, BORDER), (bottom_top, BORDER)],
                "presented offset={offset}"
            );
        }
    }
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
fn custom_bottom_width_and_double_gap_survive_fractional_scroll() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    for style in [UiGridBorderLineStyle::Thick, UiGridBorderLineStyle::Double] {
        for scale in [1.0, 2.0] {
            let pitch = scale as usize;
            for offset in [0.0, 0.5, 0.75, 1.0] {
                let mut cell = plain_grid_cell(4, 4, 12, 12, None);
                cell.appearance.borders.bottom = UiGridBorderSide {
                    line_style: style,
                    color: Some("#aa5500".into()),
                };
                let tree = parent_clipped_grid_tree(24, 16, vec![cell]);
                let source =
                    render_source_with_canvas(&renderer, (24, 24), (24, 16), scale, offset, &tree);
                let rows = colored_rows(&source, 8 * pitch, 0xaa5500);
                if style == UiGridBorderLineStyle::Thick {
                    assert_eq!(rows.len(), 3 * pitch, "scale={scale} offset={offset}");
                    assert!(rows.windows(2).all(|pair| pair[1] == pair[0] + 1));
                } else {
                    assert_eq!(rows.len(), 2 * pitch, "scale={scale} offset={offset}");
                    assert_eq!(
                        rows[pitch - 1] + pitch + 1,
                        rows[pitch],
                        "rows={rows:?} scale={scale} offset={offset}"
                    );
                }
            }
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

fn assert_borders(
    renderer: &UiTreeCanvasRenderer,
    dimensions: (usize, usize),
    scale: f32,
    offset: f32,
    spacer: u16,
    top: usize,
    grid_height: u32,
) {
    let (width, height) = dimensions;
    let cells = vec![border_cell(4, 4, 24, 12), border_cell(28, 4, 24, 12)];
    let tree = grid_scroll_tree(width as u32, height as u32, spacer, grid_height, cells);
    let source = render_source(renderer, dimensions, scale, offset, &tree);
    assert_border_pixels(&source, top, scale as usize, offset);
    let presented =
        StorybookPresentation::present_frame_for_window(&source, width, height, BACKGROUND);
    assert_border_pixels(&presented, top, 1, offset);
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

fn render_source_with_canvas(
    renderer: &UiTreeCanvasRenderer,
    canvas_dimensions: (usize, usize),
    area_dimensions: (usize, usize),
    scale: f32,
    offset: f32,
    tree: &UiNode,
) -> Canvas {
    let (canvas_width, canvas_height) = canvas_dimensions;
    let (area_width, area_height) = area_dimensions;
    let mut source = Canvas::new_scaled(canvas_width, canvas_height, scale, BACKGROUND);
    renderer.render(
        &mut source,
        tree,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: area_width,
            height: area_height,
            scroll_y: offset,
        },
    );
    source
}

fn grid_scroll_tree(
    width: u32,
    height: u32,
    spacer: u16,
    grid_height: u32,
    cells: Vec<UiGridCell>,
) -> UiNode {
    let grid = UiNode::new(UiNodeKind::Grid, "table").grid(UiGridProps {
        viewport: UiGridViewport {
            width,
            height: grid_height,
            ..UiGridViewport::default()
        },
        show_grid_lines: false,
        cells,
        ..UiGridProps::default()
    });
    let mut scroll = UiNode::new(UiNodeKind::ScrollArea, "scroll").scroll_area(UiScrollAreaProps {
        viewport_width: width,
        viewport_height: height,
        content_height: u32::from(spacer) + height + 32,
        ..UiScrollAreaProps::default()
    });
    if spacer != 0 {
        scroll =
            scroll.child(UiNode::new(UiNodeKind::Spacer, "spacer").height(UiDimension::px(spacer)));
    }
    scroll.child(grid)
}

fn parent_clipped_grid_tree(width: u32, height: u32, cells: Vec<UiGridCell>) -> UiNode {
    let grid = UiNode::new(UiNodeKind::Grid, "table").grid(UiGridProps {
        viewport: UiGridViewport {
            width,
            height,
            ..UiGridViewport::default()
        },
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

fn parent_clipped_grid_lines_tree(width: u32, height: u32, cells: Vec<UiGridCell>) -> UiNode {
    parent_clipped_grid_lines_tree_with_grid_height(width, height, height, cells)
}

fn parent_clipped_grid_lines_tree_with_grid_height(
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

fn border_cell(x: i32, y: i32, width: u32, height: u32) -> UiGridCell {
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

fn plain_grid_cell(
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

fn assert_border_pixels(canvas: &Canvas, top: usize, pitch: usize, offset: f32) {
    let expected = [top, top + 11]
        .into_iter()
        .flat_map(|y| (y * pitch..(y + 1) * pitch).map(|row| (row, BORDER)))
        .collect::<Vec<_>>();
    for x in [16, 40] {
        assert_eq!(
            border_rows(canvas, x * pitch),
            expected,
            "pitch={pitch} offset={offset} column={x}"
        );
    }
    let expected = (top * pitch..(top + 12) * pitch)
        .map(|row| (row, BORDER))
        .collect::<Vec<_>>();
    for x in [4, 27, 28, 51] {
        assert_eq!(
            border_rows(canvas, x * pitch),
            expected,
            "pitch={pitch} offset={offset} column={x}"
        );
    }
    assert!(border_rows(canvas, 3 * pitch).is_empty());
    assert!(border_rows(canvas, 52 * pitch).is_empty());
}

fn border_rows(canvas: &Canvas, x: usize) -> Vec<(usize, u32)> {
    (0..canvas.height())
        .filter_map(|y| {
            let pixel = canvas.pixels()[y * canvas.width() + x];
            (pixel != BACKGROUND).then_some((y, pixel))
        })
        .collect()
}

fn colored_rows(canvas: &Canvas, x: usize, color: u32) -> Vec<usize> {
    (0..canvas.height())
        .filter(|y| canvas.pixels()[y * canvas.width() + x] == color)
        .collect()
}
