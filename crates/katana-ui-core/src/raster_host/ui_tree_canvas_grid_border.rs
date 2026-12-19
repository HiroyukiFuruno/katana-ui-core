use super::canvas::Canvas;

use katana_ui_core::render_model::{
    UiGridBorderLineStyle, UiGridBorderSide, UiGridCellBorders, UiRect,
};

const DOUBLE_BORDER_INSET_PX: usize = 2;

const DOTTED_PERIOD_PX: usize = 2;

const DASH_PERIOD_PX: usize = 8;

const DASH_VISIBLE_LENGTH_PX: usize = 5;

const DASH_DOT_PERIOD_PX: usize = 12;

const DASH_DOT_POINT_OFFSET_PX: usize = 7;

const DASH_DOT_DOT_PERIOD_PX: usize = 16;

const DASH_DOT_DOT_FIRST_POINT_OFFSET_PX: usize = 7;

const DASH_DOT_DOT_SECOND_POINT_OFFSET_PX: usize = 10;

const SHORT_HEX_COLOR_LENGTH: usize = 3;

const FULL_HEX_COLOR_LENGTH: usize = 6;

const HEXADECIMAL_RADIX: u32 = 16;

pub(super) struct UiTreeGridBorderRenderer;

fn adjust_bottom_y(canvas: &Canvas, y: i64) -> i64 {
    usize::try_from(y)
        .ok()
        .and_then(|value| i64::try_from(canvas.grid_bottom_border_y(value)).ok())
        .unwrap_or(y)
}

#[derive(Clone, Copy)]
enum GridEdge {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Clone, Copy)]
struct SignedRect {
    x: i64,
    y: i64,
    width: usize,
    height: usize,
}

fn positioned_signed_rect(rect: UiRect, origin_x: usize, origin_y: usize) -> SignedRect {
    SignedRect {
        x: i64::try_from(origin_x)
            .unwrap_or(i64::MAX)
            .saturating_add(i64::from(rect.x)),
        y: i64::try_from(origin_y)
            .unwrap_or(i64::MAX)
            .saturating_add(i64::from(rect.y)),
        width: usize::try_from(rect.width).unwrap_or(usize::MAX),
        height: usize::try_from(rect.height).unwrap_or(usize::MAX),
    }
}

fn set_signed(canvas: &mut Canvas, x: i64, y: i64, color: u32) {
    let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
        return;
    };
    canvas.set(x, y, color);
}

fn line_pixel_visible(style: UiGridBorderLineStyle, offset: usize) -> bool {
    match style {
        UiGridBorderLineStyle::None => false,
        UiGridBorderLineStyle::Dotted => offset.is_multiple_of(DOTTED_PERIOD_PX),
        UiGridBorderLineStyle::Dashed | UiGridBorderLineStyle::MediumDashed => {
            offset % DASH_PERIOD_PX < DASH_VISIBLE_LENGTH_PX
        }
        UiGridBorderLineStyle::DashDot
        | UiGridBorderLineStyle::MediumDashDot
        | UiGridBorderLineStyle::SlantDashDot => {
            offset % DASH_DOT_PERIOD_PX < DASH_VISIBLE_LENGTH_PX
                || offset % DASH_DOT_PERIOD_PX == DASH_DOT_POINT_OFFSET_PX
        }
        UiGridBorderLineStyle::DashDotDot | UiGridBorderLineStyle::MediumDashDotDot => {
            offset % DASH_DOT_DOT_PERIOD_PX < DASH_VISIBLE_LENGTH_PX
                || offset % DASH_DOT_DOT_PERIOD_PX == DASH_DOT_DOT_FIRST_POINT_OFFSET_PX
                || offset % DASH_DOT_DOT_PERIOD_PX == DASH_DOT_DOT_SECOND_POINT_OFFSET_PX
        }
        UiGridBorderLineStyle::Hair
        | UiGridBorderLineStyle::Thin
        | UiGridBorderLineStyle::Medium
        | UiGridBorderLineStyle::Thick
        | UiGridBorderLineStyle::Double
        | UiGridBorderLineStyle::Solid => true,
    }
}

pub(super) fn parse_color(value: Option<&str>) -> Option<u32> {
    let value = value?.trim().trim_start_matches('#');
    match value.len() {
        SHORT_HEX_COLOR_LENGTH => {
            let mut hex = String::with_capacity(FULL_HEX_COLOR_LENGTH);
            for channel in value.chars() {
                hex.push(channel);
                hex.push(channel);
            }
            u32::from_str_radix(&hex, HEXADECIMAL_RADIX).ok()
        }
        FULL_HEX_COLOR_LENGTH => u32::from_str_radix(value, HEXADECIMAL_RADIX).ok(),
        _ => None,
    }
}

#[cfg(test)]
#[path = "ui_tree_canvas_grid_border/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_grid_border/draw.rs"]
mod draw;
