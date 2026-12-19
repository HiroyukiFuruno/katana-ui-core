use super::{UiAction, UiActionSource, UiRect, UiScrollbarVisibility, UiStateId};

impl UiAction {
    #[must_use]
    pub fn code_diff_direction(target: UiStateId, value: impl Into<String>) -> Self {
        Self::SetValue {
            target,
            value: value.into(),
            source: UiActionSource::CodeDiffDirection,
            progress: None,
            color_drag: None,
        }
    }

    #[must_use]
    pub fn code_diff_language(target: UiStateId, value: impl Into<String>) -> Self {
        Self::SetValue {
            target,
            value: value.into(),
            source: UiActionSource::CodeDiffLanguage,
            progress: None,
            color_drag: None,
        }
    }

    #[must_use]
    pub fn code_diff_scroll_sync(target: UiStateId) -> Self {
        Self::Press {
            target,
            source: UiActionSource::CodeDiffScrollSync,
        }
    }

    #[must_use]
    pub fn scroll_to(target: UiStateId, x: u32, y: u32) -> Self {
        Self::ScrollTo { target, x, y }
    }

    #[must_use]
    pub fn scroll_by(target: UiStateId, dx: i32, dy: i32) -> Self {
        Self::ScrollBy { target, dx, dy }
    }

    #[must_use]
    pub fn scroll_into_view(target: UiStateId, target_rect: UiRect) -> Self {
        Self::ScrollIntoView {
            target,
            target_rect,
        }
    }

    #[must_use]
    pub fn scrollbar_visibility(target: UiStateId, visibility: UiScrollbarVisibility) -> Self {
        Self::SetScrollbarVisibility { target, visibility }
    }
}
