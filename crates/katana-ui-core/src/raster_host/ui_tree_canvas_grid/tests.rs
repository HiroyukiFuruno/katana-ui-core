use crate::raster_host::{Canvas, UiTreeCanvasRenderer, UiTreeRenderArea};

use crate::render_model::{
    UiGridBorderSide, UiGridCell, UiGridCellAppearance, UiGridCellBorders, UiGridProps,
    UiGridViewport, UiNode, UiNodeKind, UiRect,
};

use crate::theme::ThemeSnapshot;

const BACKGROUND: u32 = 0xFEFEFE;

#[test]
fn grid_renderer_clips_text_to_the_visible_cell_without_moving_its_anchor() {
    let cell = UiGridCell {
        bounds: UiRect::new(1, 1, 20, 12),
        clipped_bounds: UiRect::new(5, 1, 10, 12),
        text: "MMMM".to_owned(),
        appearance: UiGridCellAppearance {
            text_color: Some("#AA00CC".to_owned()),
            font_size_px: 12,
            ..UiGridCellAppearance::default()
        },
        ..UiGridCell::default()
    };
    let canvas = render_grid(cell, 16, 16, false);
    let text_columns: Vec<_> = (0..canvas.width())
        .filter(|&x| (0..canvas.height()).any(|y| pixel_at(&canvas, x, y) != BACKGROUND))
        .collect();

    assert!(
        text_columns.iter().all(|&x| (5..15).contains(&x)),
        "text must not escape clipped_bounds"
    );
    assert!(
        text_columns.iter().any(|&x| x < 8),
        "text must retain the full cell anchor instead of shifting to clipped_bounds"
    );
}

#[test]
fn grid_renderer_uses_merged_anchor_bounds_for_custom_border() {
    let cell = UiGridCell {
        bounds: UiRect::new(1, 1, 8, 4),
        clipped_bounds: UiRect::new(1, 1, 8, 4),
        row_span: 2,
        column_span: 2,
        appearance: UiGridCellAppearance {
            borders: UiGridCellBorders {
                bottom: UiGridBorderSide::solid("#884400"),
                ..UiGridCellBorders::default()
            },
            ..UiGridCellAppearance::default()
        },
        ..UiGridCell::default()
    };
    let canvas = render_grid(cell, 10, 8, false);

    assert_eq!(0x884400, pixel_at(&canvas, 4, 4));
    assert_eq!(BACKGROUND, pixel_at(&canvas, 4, 2));
}

#[path = "tests/grid_renderer_border.rs"]
mod grid_renderer_border;
use grid_renderer_border::{pixel_at, render_grid};
