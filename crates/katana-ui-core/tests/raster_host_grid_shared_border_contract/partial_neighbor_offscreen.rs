use super::*;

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

pub(super) fn render_source(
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

pub(super) fn scroll_tree(width: u32, height: u32, cells: Vec<UiGridCell>) -> UiNode {
    UiNode::new(UiNodeKind::ScrollArea, "scroll")
        .scroll_area(UiScrollAreaProps {
            viewport_width: width,
            viewport_height: height,
            content_height: height + 32,
            ..UiScrollAreaProps::default()
        })
        .child(grid_tree(width, height, cells))
}

pub(super) fn grid_tree(width: u32, height: u32, cells: Vec<UiGridCell>) -> UiNode {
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
