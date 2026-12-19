use super::*;

#[test]
fn grid_renderer_draws_independent_border_colors_on_corresponding_edges() {
    let cell = UiGridCell {
        bounds: UiRect::new(1, 1, 6, 4),
        clipped_bounds: UiRect::new(1, 1, 6, 4),
        appearance: UiGridCellAppearance {
            borders: UiGridCellBorders {
                left: UiGridBorderSide::solid("#AA0000"),
                right: UiGridBorderSide::solid("#0000CC"),
                top: UiGridBorderSide::solid("#00BB00"),
                bottom: UiGridBorderSide::solid("#884400"),
            },
            ..UiGridCellAppearance::default()
        },
        ..UiGridCell::default()
    };
    let canvas = render_grid(cell, 10, 8, true);

    assert_eq!(0x00BB00, pixel_at(&canvas, 3, 1));
    assert_eq!(0xAA0000, pixel_at(&canvas, 1, 2));
    assert_eq!(0x0000CC, pixel_at(&canvas, 6, 2));
    assert_eq!(0x884400, pixel_at(&canvas, 3, 4));
}

#[test]
fn grid_renderer_clips_offscreen_border_without_moving_its_edge_to_viewport() {
    let cell = UiGridCell {
        bounds: UiRect::new(-2, 1, 6, 2),
        clipped_bounds: UiRect::new(0, 1, 4, 2),
        appearance: UiGridCellAppearance {
            borders: UiGridCellBorders {
                left: UiGridBorderSide::solid("#AA0000"),
                top: UiGridBorderSide::solid("#00BB00"),
                ..UiGridCellBorders::default()
            },
            ..UiGridCellAppearance::default()
        },
        ..UiGridCell::default()
    };
    let canvas = render_grid(cell, 4, 4, false);

    assert_eq!(0x00BB00, pixel_at(&canvas, 0, 1));
    assert_ne!(0xAA0000, pixel_at(&canvas, 0, 2));
    assert_eq!(BACKGROUND, pixel_at(&canvas, 4, 1));
}

#[test]
fn grid_renderer_clips_custom_borders_to_positioned_cell_bounds() {
    let cell = UiGridCell {
        bounds: UiRect::new(1, 1, 6, 6),
        clipped_bounds: UiRect::new(1, 3, 6, 2),
        appearance: UiGridCellAppearance {
            borders: UiGridCellBorders {
                left: UiGridBorderSide::solid("#AA0000"),
                top: UiGridBorderSide::solid("#00BB00"),
                bottom: UiGridBorderSide::solid("#0000CC"),
                ..UiGridCellBorders::default()
            },
            ..UiGridCellAppearance::default()
        },
        ..UiGridCell::default()
    };
    let canvas = render_grid(cell, 10, 10, false);

    assert_eq!(BACKGROUND, pixel_at(&canvas, 1, 1));
    assert_eq!(0xAA0000, pixel_at(&canvas, 1, 3));
    assert_eq!(BACKGROUND, pixel_at(&canvas, 1, 5));
}

#[test]
fn grid_renderer_keeps_default_cell_free_of_custom_border_pixels() {
    let cell = UiGridCell {
        bounds: UiRect::new(1, 1, 4, 3),
        clipped_bounds: UiRect::new(1, 1, 4, 3),
        ..UiGridCell::default()
    };
    let canvas = render_grid(cell, 6, 5, false);

    assert_eq!(0, canvas.non_background_pixels(BACKGROUND));
}

#[test]
fn grid_renderer_draws_cell_fill_and_text() {
    let cell = UiGridCell {
        bounds: UiRect::new(1, 1, 20, 12),
        clipped_bounds: UiRect::new(1, 1, 20, 12),
        text: "A".to_owned(),
        appearance: UiGridCellAppearance {
            fill_color: Some("#112233".to_owned()),
            text_color: Some("#FFFFFF".to_owned()),
            font_size_px: 8,
            ..UiGridCellAppearance::default()
        },
        ..UiGridCell::default()
    };
    let canvas = render_grid(cell, 24, 16, false);

    assert_eq!(0x112233, pixel_at(&canvas, 2, 2));
    assert!(canvas.non_background_pixels(BACKGROUND) > 20);
}

#[test]
fn grid_renderer_skips_zero_area_clipped_cells() {
    let cell = UiGridCell {
        bounds: UiRect::new(1, 1, 8, 4),
        clipped_bounds: UiRect::new(1, 1, 0, 4),
        appearance: UiGridCellAppearance {
            fill_color: Some("#112233".to_owned()),
            ..UiGridCellAppearance::default()
        },
        ..UiGridCell::default()
    };

    let canvas = render_grid(cell, 10, 8, true);

    assert_eq!(0, canvas.non_background_pixels(BACKGROUND));
}

pub(super) fn render_grid(
    cell: UiGridCell,
    width: u32,
    height: u32,
    show_grid_lines: bool,
) -> Canvas {
    let root = UiNode::new(UiNodeKind::Grid, "grid").grid(UiGridProps {
        viewport: UiGridViewport {
            width,
            height,
            ..UiGridViewport::default()
        },
        show_grid_lines,
        cells: vec![cell],
        ..UiGridProps::default()
    });
    let mut canvas = Canvas::new(32, 24, BACKGROUND);
    UiTreeCanvasRenderer::new(ThemeSnapshot::light()).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 32,
            height: 24,
            scroll_y: 0.0,
        },
    );
    canvas
}

pub(super) fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> u32 {
    canvas.pixels()[y * canvas.width() + x]
}
