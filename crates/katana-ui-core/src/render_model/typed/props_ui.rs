use super::{
    DEFAULT_DOT_COUNT, DEFAULT_LOADING_SPEED_MS, DEFAULT_SKELETON_ASPECT_RATIO_HEIGHT,
    DEFAULT_SKELETON_ASPECT_RATIO_WIDTH, DEFAULT_SKELETON_LAST_LINE_PERCENT,
    DEFAULT_SKELETON_LINE_COUNT, DEFAULT_SKELETON_LINE_THICKNESS_PX, DEFAULT_SKELETON_RADIUS_PX,
    UiAnimationState, UiDismissAction, UiLoadingProps, UiProgressMode, UiSkeletonAnimation,
    UiSkeletonProps, UiSkeletonShape, UiStatusProps, UiTone, UiVariant,
};

impl Default for UiStatusProps {
    fn default() -> Self {
        Self {
            severity: UiTone::Neutral,
            variant: UiVariant::Plain,
            dismiss_action: UiDismissAction::None,
            leading_icon: String::new(),
        }
    }
}

impl Default for UiLoadingProps {
    fn default() -> Self {
        Self {
            mode: UiProgressMode::Indeterminate,
            label: String::new(),
            animation_state: UiAnimationState::Idle,
            speed_ms: DEFAULT_LOADING_SPEED_MS,
            dot_count: DEFAULT_DOT_COUNT,
            reduced_motion: false,
        }
    }
}

impl Default for UiSkeletonProps {
    fn default() -> Self {
        Self {
            shape: UiSkeletonShape::Rect,
            animation: UiSkeletonAnimation::None,
            radius_px: DEFAULT_SKELETON_RADIUS_PX,
            line_count: DEFAULT_SKELETON_LINE_COUNT,
            last_line_percent: DEFAULT_SKELETON_LAST_LINE_PERCENT,
            line_thickness_px: DEFAULT_SKELETON_LINE_THICKNESS_PX,
            aspect_ratio_width: DEFAULT_SKELETON_ASPECT_RATIO_WIDTH,
            aspect_ratio_height: DEFAULT_SKELETON_ASPECT_RATIO_HEIGHT,
        }
    }
}
