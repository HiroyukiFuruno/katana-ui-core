use super::{
    CELL_TEXT_INSET_PX, Canvas, GRID_LINE_HEIGHT_RATIO, GridLines, PositionedRect, TextRenderer,
    UiGridCell, UiNode, UiTreeCanvasPalette, UiTreeCanvasRenderer, UiTreeGridBorderRenderer,
    UiTreeGridRenderer, UiTreeRenderArea, grid_text, parse_color, positioned_rect,
};

impl UiTreeGridRenderer {
    pub(in super::super) fn draw(
        canvas: &mut Canvas,
        renderer: &UiTreeCanvasRenderer,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let (width, height) = grid_viewport_extent(node, area, x, *y);
        if width == 0 || height == 0 {
            return;
        }
        let viewport = PositionedRect {
            x,
            y: *y,
            width,
            height,
        };
        let grid = &node.props().grid;
        let cells = grid.cells.iter().filter_map(|cell| {
            let clipped = positioned_rect(cell.clipped_bounds, viewport.x, viewport.y)?;
            (clipped.width != 0 && clipped.height != 0).then_some((cell, clipped))
        });
        viewport.clip(canvas, |canvas| {
            for (cell, clipped) in cells.clone() {
                Self::fill_cell(canvas, cell, clipped, palette);
                let text = renderer.grid_text_renderer(&cell.appearance.font_role);
                Self::draw_cell_text(canvas, text, cell, clipped, viewport.x, viewport.y, palette);
            }
        });
        canvas.with_aligned_grid_border_y(|canvas| {
            viewport.clip(canvas, |canvas| {
                if grid.show_grid_lines {
                    let bounds = cells.clone().map(|(_, clipped)| clipped);
                    let lines = GridLines::new(canvas, bounds.clone());
                    for clipped in bounds {
                        lines.draw_cell(canvas, clipped, palette.muted_border);
                    }
                }
                for (cell, clipped) in cells.clone() {
                    Self::draw_cell_borders(canvas, cell, clipped, viewport, palette);
                }
            });
        });
        *y = y.saturating_add(height);
    }

    pub(super) fn fill_cell(
        canvas: &mut Canvas,
        cell: &UiGridCell,
        clipped: PositionedRect,
        palette: UiTreeCanvasPalette,
    ) {
        if let Some(fill) = parse_color(cell.appearance.fill_color.as_deref()) {
            canvas.fill_rect(clipped.x, clipped.y, clipped.width, clipped.height, fill);
        } else if cell.selected || cell.active {
            canvas.fill_rect(
                clipped.x,
                clipped.y,
                clipped.width,
                clipped.height,
                palette.selection,
            );
        }
    }

    pub(super) fn draw_cell_text(
        canvas: &mut Canvas,
        text: &TextRenderer,
        cell: &UiGridCell,
        clipped: PositionedRect,
        origin_x: usize,
        origin_y: usize,
        palette: UiTreeCanvasPalette,
    ) {
        if !cell.text.trim().is_empty()
            && let Some(bounds) = positioned_rect(cell.bounds, origin_x, origin_y)
        {
            canvas.with_clip(
                clipped.x,
                clipped.y,
                clipped.width,
                clipped.height,
                &mut |canvas| {
                    let text_size = grid_text::font_size(&cell.appearance);
                    let text_color =
                        parse_color(cell.appearance.text_color.as_deref()).unwrap_or(palette.text);
                    for (index, line) in
                        grid_text::lines(text, &cell.text, &cell.appearance, bounds.width)
                            .iter()
                            .enumerate()
                    {
                        text.draw(
                            canvas,
                            line,
                            bounds.x.saturating_add(CELL_TEXT_INSET_PX),
                            bounds.y.saturating_add(CELL_TEXT_INSET_PX).saturating_add(
                                index.saturating_mul(
                                    (text_size * GRID_LINE_HEIGHT_RATIO).ceil() as usize
                                ),
                            ),
                            text_size,
                            text_color,
                        );
                    }
                },
            );
        }
    }

    pub(super) fn draw_cell_borders(
        canvas: &mut Canvas,
        cell: &UiGridCell,
        clipped: PositionedRect,
        viewport: PositionedRect,
        palette: UiTreeCanvasPalette,
    ) {
        clipped.clip(canvas, |canvas| {
            UiTreeGridBorderRenderer::draw_cell_borders(
                canvas,
                &cell.appearance.borders,
                cell.bounds,
                viewport.x,
                viewport.y,
                palette.muted_border,
            );
        });
    }
}

pub(super) fn grid_viewport_extent(
    node: &UiNode,
    area: UiTreeRenderArea,
    x: usize,
    y: usize,
) -> (usize, usize) {
    let grid = &node.props().grid;
    let available_width = area.x.saturating_add(area.width).saturating_sub(x);
    let available_height = area.y.saturating_add(area.height).saturating_sub(y);
    let requested_width = usize::try_from(grid.viewport.width).unwrap_or(available_width);
    let requested_height = usize::try_from(grid.viewport.height).unwrap_or(available_height);
    let width = if requested_width == 0 {
        usize::try_from(grid.total_width).unwrap_or(available_width)
    } else {
        requested_width
    };
    let height = if requested_height == 0 {
        usize::try_from(grid.total_height).unwrap_or(available_height)
    } else {
        requested_height
    };
    (width.min(available_width), height.min(available_height))
}
