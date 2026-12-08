#![cfg(feature = "raster-host")]

use katana_ui_core::raster_host::{
    Canvas, StorybookPresentation, UiTreeCanvasRenderer, UiTreeRenderArea,
};
use katana_ui_core::render_model::{
    UiDimension, UiGridBorderSide, UiGridCell, UiGridCellAppearance, UiGridCellBorders,
    UiGridProps, UiGridViewport, UiNode, UiNodeKind, UiRect, UiScrollAreaProps,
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
