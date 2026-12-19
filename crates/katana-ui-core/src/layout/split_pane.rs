mod types;

use super::{Alignment, Length, OverflowBehavior, SplitPaneOptions};

use crate::layout::split_pane_ratio::{
    DEFAULT_HANDLE_WIDTH_PX, DEFAULT_MAX_PERCENT, DEFAULT_MIN_PERCENT, DEFAULT_RATIO_PERCENT,
    interaction_with_ratio, parse_ratio_percent,
};

use crate::render_model::{
    UiCommonProps, UiDisplay, UiLayoutAxis, UiNode, UiNodeKind, UiSplitPaneAxis,
    UiSplitPaneHandleProps, UiSplitPaneProps, UiSplitPaneResizeMode, UiStateId,
};

pub use types::{SplitPane, SplitPaneAxis, SplitPaneResizeMode};

const SPLIT_PANE_VISIBLE_CHILD_COUNT: usize = 2;

const SPLIT_PANE_HANDLE_MIN_HIT_TARGET_PX: u8 = 24;

#[path = "split_pane/render_mode_resize.rs"]
mod render_mode_resize;

#[path = "split_pane/value_percent_ratio.rs"]
mod value_percent_ratio;
