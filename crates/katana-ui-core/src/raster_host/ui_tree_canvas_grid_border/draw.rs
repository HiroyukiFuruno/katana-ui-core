use super::{
    Canvas, DOUBLE_BORDER_INSET_PX, GridEdge, SignedRect, UiGridBorderLineStyle, UiGridBorderSide,
    UiGridCellBorders, UiRect, UiTreeGridBorderRenderer, adjust_bottom_y, line_pixel_visible,
    parse_color, positioned_signed_rect, set_signed,
};

impl UiTreeGridBorderRenderer {
    pub(in super::super) fn draw_cell_borders(
        canvas: &mut Canvas,
        borders: &UiGridCellBorders,
        rect: UiRect,
        origin_x: usize,
        origin_y: usize,
        fallback_color: u32,
    ) {
        let bounds = positioned_signed_rect(rect, origin_x, origin_y);
        Self::draw_border_side(
            canvas,
            &borders.left,
            GridEdge::Left,
            bounds,
            fallback_color,
        );
        Self::draw_border_side(
            canvas,
            &borders.right,
            GridEdge::Right,
            bounds,
            fallback_color,
        );
        Self::draw_border_side(canvas, &borders.top, GridEdge::Top, bounds, fallback_color);
        Self::draw_border_side(
            canvas,
            &borders.bottom,
            GridEdge::Bottom,
            bounds,
            fallback_color,
        );
    }

    pub(super) fn draw_border_side(
        canvas: &mut Canvas,
        side: &UiGridBorderSide,
        edge: GridEdge,
        bounds: SignedRect,
        fallback_color: u32,
    ) {
        if !side.is_visible() || bounds.width == 0 || bounds.height == 0 {
            return;
        }
        let color = parse_color(side.color.as_deref()).unwrap_or(fallback_color);
        if side.line_style == UiGridBorderLineStyle::Double {
            Self::draw_edge_line(canvas, edge, bounds, 0, side.line_style, color);
            Self::draw_edge_line(
                canvas,
                edge,
                bounds,
                DOUBLE_BORDER_INSET_PX,
                side.line_style,
                color,
            );
            return;
        }
        for inset in 0..side.line_style.stroke_width_px() {
            Self::draw_edge_line(canvas, edge, bounds, inset, side.line_style, color);
        }
    }

    pub(super) fn draw_edge_line(
        canvas: &mut Canvas,
        edge: GridEdge,
        bounds: SignedRect,
        inset: usize,
        style: UiGridBorderLineStyle,
        color: u32,
    ) {
        let inset = i64::try_from(inset).unwrap_or(i64::MAX);
        match edge {
            GridEdge::Top => draw_horizontal(
                canvas,
                bounds.x,
                bounds.y.saturating_add(inset),
                bounds.width,
                style,
                color,
            ),
            GridEdge::Bottom => draw_horizontal(
                canvas,
                bounds.x,
                adjust_bottom_y(
                    canvas,
                    bounds
                        .y
                        .saturating_add(i64::try_from(bounds.height).unwrap_or(i64::MAX))
                        .saturating_sub(1),
                )
                .saturating_sub(inset),
                bounds.width,
                style,
                color,
            ),
            GridEdge::Left => draw_vertical(
                canvas,
                bounds.x.saturating_add(inset),
                bounds.y,
                bounds.height,
                style,
                color,
            ),
            GridEdge::Right => draw_vertical(
                canvas,
                bounds
                    .x
                    .saturating_add(i64::try_from(bounds.width).unwrap_or(i64::MAX))
                    .saturating_sub(1)
                    .saturating_sub(inset),
                bounds.y,
                bounds.height,
                style,
                color,
            ),
        }
    }
}

pub(super) fn draw_horizontal(
    canvas: &mut Canvas,
    x: i64,
    y: i64,
    width: usize,
    style: UiGridBorderLineStyle,
    color: u32,
) {
    for offset in 0..width {
        if line_pixel_visible(style, offset) {
            set_signed(
                canvas,
                x.saturating_add(i64::try_from(offset).unwrap_or(i64::MAX)),
                y,
                color,
            );
        }
    }
}

pub(super) fn draw_vertical(
    canvas: &mut Canvas,
    x: i64,
    y: i64,
    height: usize,
    style: UiGridBorderLineStyle,
    color: u32,
) {
    for offset in 0..height {
        if line_pixel_visible(style, offset) {
            set_signed(
                canvas,
                x,
                y.saturating_add(i64::try_from(offset).unwrap_or(i64::MAX)),
                color,
            );
        }
    }
}
