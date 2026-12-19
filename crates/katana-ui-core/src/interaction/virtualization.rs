mod height;

use height::{cumulative_height, normalized_height, row_height, upsert_override};

use serde::{Deserialize, Serialize};

const MIN_ROW_HEIGHT: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VirtualizationConfig {
    pub enabled: bool,
    pub total_count: usize,
    pub viewport_offset: u32,
    pub viewport_height: u32,
    pub overscan: usize,
    pub row_height_provider: RowHeightProvider,
    pub keep_focused_in_window: bool,
    pub focused_index: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RowHeightProvider {
    Fixed {
        height: u32,
    },
    Variable {
        row_heights: Vec<u32>,
        fallback_height: u32,
    },
    Estimated {
        estimated_height: u32,
        measured_overrides: Vec<RowHeightOverride>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowHeightOverride {
    pub index: usize,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VirtualRange {
    pub start: usize,
    pub end: usize,
    pub total_count: usize,
    pub aria_set_size: usize,
    pub rows: Vec<VirtualRow>,
    pub focused_row: Option<VirtualRow>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VirtualRow {
    pub index: usize,
    pub aria_pos_in_set: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScrollOffsetCorrection {
    pub before_offset: u32,
    pub after_offset: u32,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct VirtualizationPlanner;

#[path = "virtualization/virtualization_range_row.rs"]
mod virtualization_range_row;
