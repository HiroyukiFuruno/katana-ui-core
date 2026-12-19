use super::{
    Alignment, Length, OverflowBehavior, SPLIT_PANE_HANDLE_MIN_HIT_TARGET_PX,
    SPLIT_PANE_VISIBLE_CHILD_COUNT, SplitPane, SplitPaneAxis, SplitPaneResizeMode, UiCommonProps,
    UiDisplay, UiLayoutAxis, UiNode, UiNodeKind, UiSplitPaneAxis, UiSplitPaneHandleProps,
    UiSplitPaneProps, UiSplitPaneResizeMode, UiStateId,
};

impl SplitPane {
    #[must_use]
    pub fn handle_width_px(mut self, value: u8) -> Self {
        self.handle_width_px = value;
        self
    }

    #[must_use]
    pub fn resize_mode(mut self, value: SplitPaneResizeMode) -> Self {
        self.resize_mode = value;
        self
    }

    #[must_use]
    pub fn state_id(&self) -> &UiStateId {
        &self.state_id
    }

    #[must_use]
    pub fn stable_state_id(mut self, value: impl Into<UiStateId>) -> Self {
        self.state_id = value.into();
        self
    }

    #[must_use]
    pub fn children(&self) -> &[UiNode] {
        &self.children
    }

    pub(in super::super) fn clamped(&self, percent: u8) -> u8 {
        percent.clamp(self.min_percent, self.max_percent)
    }
}

impl Default for SplitPane {
    fn default() -> Self {
        Self::new()
    }
}

impl From<SplitPane> for UiNode {
    fn from(value: SplitPane) -> Self {
        let child_count = value.children.len();
        let ignored_children = child_count.saturating_sub(SPLIT_PANE_VISIBLE_CHILD_COUNT);
        let mut interaction = value.interaction;
        if ignored_children > 0 {
            interaction.dismiss_reason = format!("ignored_extra_children={ignored_children}");
        }
        let split_pane = UiSplitPaneProps {
            axis: to_render_axis(value.axis),
            ratio_percent: value.ratio_percent,
            min_percent: value.min_percent,
            max_percent: value.max_percent,
            reset_percent: value.reset_percent,
            handle_width_px: value.handle_width_px,
            handle: UiSplitPaneHandleProps {
                width_px: value.handle_width_px,
                focusable: value.resize_mode != SplitPaneResizeMode::Disabled,
                hit_target_px: value
                    .handle_width_px
                    .max(SPLIT_PANE_HANDLE_MIN_HIT_TARGET_PX),
            },
            resize_mode: to_render_resize_mode(value.resize_mode),
        };
        let mut node = UiNode::from_state(UiNodeKind::SplitPane, "SplitPane", value.state_id)
            .common(split_pane_common(
                value.axis,
                value.gap,
                value.alignment,
                value.overflow,
            ))
            .interaction(interaction)
            .split_pane(split_pane);
        for child in value
            .children
            .into_iter()
            .take(SPLIT_PANE_VISIBLE_CHILD_COUNT)
        {
            node = node.child(child);
        }
        node
    }
}

pub(super) const fn to_render_axis(value: SplitPaneAxis) -> UiSplitPaneAxis {
    match value {
        SplitPaneAxis::Horizontal => UiSplitPaneAxis::Horizontal,
        SplitPaneAxis::Vertical => UiSplitPaneAxis::Vertical,
    }
}

pub(super) const fn to_render_resize_mode(value: SplitPaneResizeMode) -> UiSplitPaneResizeMode {
    match value {
        SplitPaneResizeMode::PointerOnly => UiSplitPaneResizeMode::PointerOnly,
        SplitPaneResizeMode::KeyboardOnly => UiSplitPaneResizeMode::KeyboardOnly,
        SplitPaneResizeMode::PointerAndKeyboard => UiSplitPaneResizeMode::PointerAndKeyboard,
        SplitPaneResizeMode::Disabled => UiSplitPaneResizeMode::Disabled,
    }
}

pub(super) fn split_pane_common(
    axis: SplitPaneAxis,
    gap: Length,
    alignment: Alignment,
    overflow: OverflowBehavior,
) -> UiCommonProps {
    UiCommonProps::default()
        .display(UiDisplay::Flex)
        .layout_axis(to_render_layout_axis(axis))
        .gap(gap.into())
        .overflow(overflow.into())
        .align_items(alignment.into())
        .justify_content(alignment.into())
}

pub(super) const fn to_render_layout_axis(value: SplitPaneAxis) -> UiLayoutAxis {
    match value {
        SplitPaneAxis::Horizontal => UiLayoutAxis::Horizontal,
        SplitPaneAxis::Vertical => UiLayoutAxis::Vertical,
    }
}
