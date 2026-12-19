use super::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiProgressMode {
    Determinate,
    Indeterminate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiAnimationState {
    Idle,
    Running,
    Paused,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiLoadingProps {
    pub mode: UiProgressMode,
    pub label: String,
    pub animation_state: UiAnimationState,
    pub speed_ms: u16,
    pub dot_count: u8,
    pub reduced_motion: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiSkeletonShape {
    #[default]
    Rect,
    Circle,
    Line,
    Text,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiSkeletonAnimation {
    #[default]
    None,
    Pulse,
    Shimmer,
    Wave,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiSkeletonProps {
    pub shape: UiSkeletonShape,
    pub animation: UiSkeletonAnimation,
    pub radius_px: u16,
    pub line_count: usize,
    pub last_line_percent: u8,
    pub line_thickness_px: u16,
    pub aspect_ratio_width: u16,
    pub aspect_ratio_height: u16,
}
