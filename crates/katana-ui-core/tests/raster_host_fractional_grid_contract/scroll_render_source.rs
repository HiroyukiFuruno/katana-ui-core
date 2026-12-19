use super::*;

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

pub(super) fn render_source_with_canvas(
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

pub(super) fn grid_scroll_tree(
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

pub(super) fn parent_clipped_grid_tree(width: u32, height: u32, cells: Vec<UiGridCell>) -> UiNode {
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

pub(super) fn colored_rows(canvas: &Canvas, x: usize, color: u32) -> Vec<usize> {
    (0..canvas.height())
        .filter(|y| canvas.pixels()[y * canvas.width() + x] == color)
        .collect()
}
