use super::{
    GridAxisConfig, GridAxisPlan, GridAxisPlanner, GridCellSpan, GridCoordinate,
    GridTrackSizeProvider, GridViewport,
};

use crate::render_model::UiRect;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridCellLayout {
    pub coordinate: GridCoordinate,
    pub bounds: UiRect,
    pub clipped_bounds: UiRect,
    pub frozen_row: bool,
    pub frozen_column: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridLayout {
    pub rows: GridAxisPlan,
    pub columns: GridAxisPlan,
    pub cells: Vec<GridCellLayout>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TrackGeometry {
    position: i64,
    size: u32,
    clip_start: u32,
    clip_end: u32,
}

fn clip_rect(
    bounds: UiRect,
    clip_left: u32,
    clip_right: u32,
    clip_top: u32,
    clip_bottom: u32,
) -> UiRect {
    let left = i64::from(bounds.x).max(i64::from(clip_left));
    let top = i64::from(bounds.y).max(i64::from(clip_top));
    let right = i64::from(bounds.x)
        .saturating_add(i64::from(bounds.width))
        .min(i64::from(clip_right));
    let bottom = i64::from(bounds.y)
        .saturating_add(i64::from(bounds.height))
        .min(i64::from(clip_bottom));
    if right <= left || bottom <= top {
        return UiRect::new(i64_to_i32(left), i64_to_i32(top), 0, 0);
    }
    UiRect::new(
        i64_to_i32(left),
        i64_to_i32(top),
        i64_to_u32(right.saturating_sub(left)),
        i64_to_u32(bottom.saturating_sub(top)),
    )
}

#[path = "geometry/layout_span_i64.rs"]
mod layout_span_i64;
use layout_span_i64::{i64_to_i32, i64_to_u32};
pub(super) use layout_span_i64::{plan_grid_layout, point_in_rect};
