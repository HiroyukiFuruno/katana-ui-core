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
fn grid_border_line_styles_keep_visual_weight_and_pattern_contracts() {
    let styles = [
        UiGridBorderLineStyle::Dotted,
        UiGridBorderLineStyle::Dashed,
        UiGridBorderLineStyle::DashDot,
        UiGridBorderLineStyle::DashDotDot,
        UiGridBorderLineStyle::MediumDashed,
        UiGridBorderLineStyle::MediumDashDot,
        UiGridBorderLineStyle::MediumDashDotDot,
        UiGridBorderLineStyle::SlantDashDot,
        UiGridBorderLineStyle::Hair,
        UiGridBorderLineStyle::Thin,
        UiGridBorderLineStyle::Medium,
        UiGridBorderLineStyle::Thick,
        UiGridBorderLineStyle::Double,
        UiGridBorderLineStyle::Solid,
    ];
    let cells = styles
        .iter()
        .enumerate()
        .map(|(index, style)| border_cell(index, *style))
        .collect();
    let canvas = render_grid(
        UiGridProps {
            viewport: UiGridViewport {
                width: 24,
                height: 72,
                ..UiGridViewport::default()
            },
            show_grid_lines: false,
            cells,
            ..UiGridProps::default()
        },
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 32,
            height: 80,
            scroll_y: 0.0,
        },
        32,
        80,
    );

    assert_border_style_rows(&canvas, styles.len());
}

fn assert_border_style_rows(canvas: &Canvas, style_count: usize) {
    for index in 0..style_count {
        assert_eq!(BORDER_COLOR, pixel_at(canvas, 1, border_row(index)));
    }
    assert_eq!(BACKGROUND, pixel_at(canvas, 2, border_row(0)));
    assert_eq!(BACKGROUND, pixel_at(canvas, 8, border_row(1)));
    assert_eq!(BACKGROUND, pixel_at(canvas, 7, border_row(2)));
    assert_eq!(BACKGROUND, pixel_at(canvas, 7, border_row(3)));
    assert_eq!(BORDER_COLOR, pixel_at(canvas, 1, border_row(10) + 1));
    assert_eq!(BORDER_COLOR, pixel_at(canvas, 1, border_row(11) + 2));
    assert_eq!(BORDER_COLOR, pixel_at(canvas, 1, border_row(12) + 2));
    assert_eq!(BACKGROUND, pixel_at(canvas, 1, border_row(12) + 1));
}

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

#[test]
fn grid_renderer_clips_the_render_area_and_rejects_negative_clipped_coordinates() {
    assert_clipped_grid_cell();
    assert_negative_grid_cell_is_omitted();
    assert_empty_grid_cell_is_omitted();
}

fn assert_clipped_grid_cell() {
    let visible = UiGridCell {
        bounds: UiRect::new(0, 0, CLIPPED_CELL_WIDTH, CLIPPED_CELL_HEIGHT),
        clipped_bounds: UiRect::new(0, 0, CLIPPED_CELL_WIDTH, CLIPPED_CELL_HEIGHT),
        appearance: UiGridCellAppearance {
            borders: UiGridCellBorders {
                top: UiGridBorderSide::solid("#AA3311"),
                ..UiGridCellBorders::default()
            },
            ..UiGridCellAppearance::default()
        },
        ..UiGridCell::default()
    };
    let clipped = render_grid(
        UiGridProps {
            viewport: UiGridViewport {
                width: CLIPPED_VIEWPORT_WIDTH,
                height: CLIPPED_VIEWPORT_HEIGHT,
                ..UiGridViewport::default()
            },
            show_grid_lines: false,
            cells: vec![visible],
            ..UiGridProps::default()
        },
        UiTreeRenderArea {
            x: 2,
            y: 2,
            width: CLIPPED_AREA_WIDTH,
            height: CLIPPED_AREA_HEIGHT,
            scroll_y: 0.0,
        },
        CLIPPED_CANVAS_WIDTH,
        CLIPPED_CANVAS_HEIGHT,
    );
    assert_eq!(BORDER_COLOR, pixel_at(&clipped, 5, 2));
    assert_eq!(BACKGROUND, pixel_at(&clipped, 6, 2));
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

fn assert_empty_grid_cell_is_omitted() {
    let empty = render_grid(
        UiGridProps {
            show_grid_lines: false,
            cells: vec![UiGridCell::default()],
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
    assert_eq!(0, empty.non_background_pixels(BACKGROUND));
}

fn border_cell(index: usize, line_style: UiGridBorderLineStyle) -> UiGridCell {
    let y = i32::try_from(border_row(index)).expect("test row must fit i32");
    UiGridCell {
        bounds: UiRect::new(TEST_CELL_X, y, BORDER_CELL_WIDTH, TEST_CELL_HEIGHT),
        clipped_bounds: UiRect::new(TEST_CELL_X, y, BORDER_CELL_WIDTH, TEST_CELL_HEIGHT),
        appearance: UiGridCellAppearance {
            borders: UiGridCellBorders {
                top: UiGridBorderSide {
                    line_style,
                    color: Some("#AA3311".to_owned()),
                },
                ..UiGridCellBorders::default()
            },
            ..UiGridCellAppearance::default()
        },
        ..UiGridCell::default()
    }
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

fn border_row(index: usize) -> usize {
    1 + index * BORDER_ROW_SPACING
}

fn render_grid(props: UiGridProps, area: UiTreeRenderArea, width: usize, height: usize) -> Canvas {
    let root = UiNode::new(UiNodeKind::Grid, "grid").grid(props);
    let mut canvas = Canvas::new(width, height, BACKGROUND);
    UiTreeCanvasRenderer::new(ThemeSnapshot::light()).render(&mut canvas, &root, area);
    canvas
}

fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> u32 {
    canvas.pixels()[y * canvas.width() + x]
}
