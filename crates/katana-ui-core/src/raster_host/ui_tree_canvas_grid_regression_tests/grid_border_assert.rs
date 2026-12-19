use super::*;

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

pub(super) fn assert_border_style_rows(canvas: &Canvas, style_count: usize) {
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
fn grid_renderer_clips_the_render_area_and_rejects_negative_clipped_coordinates() {
    assert_clipped_grid_cell();
    assert_negative_grid_cell_is_omitted();
    assert_empty_grid_cell_is_omitted();
}

pub(super) fn assert_clipped_grid_cell() {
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

pub(super) fn assert_empty_grid_cell_is_omitted() {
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

pub(super) fn border_cell(index: usize, line_style: UiGridBorderLineStyle) -> UiGridCell {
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

pub(super) fn border_row(index: usize) -> usize {
    1 + index * BORDER_ROW_SPACING
}

pub(super) fn render_grid(
    props: UiGridProps,
    area: UiTreeRenderArea,
    width: usize,
    height: usize,
) -> Canvas {
    let root = UiNode::new(UiNodeKind::Grid, "grid").grid(props);
    let mut canvas = Canvas::new(width, height, BACKGROUND);
    UiTreeCanvasRenderer::new(ThemeSnapshot::light()).render(&mut canvas, &root, area);
    canvas
}
