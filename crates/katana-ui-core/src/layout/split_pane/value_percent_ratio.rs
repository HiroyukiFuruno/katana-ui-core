use super::{
    Alignment, DEFAULT_HANDLE_WIDTH_PX, DEFAULT_MAX_PERCENT, DEFAULT_MIN_PERCENT,
    DEFAULT_RATIO_PERCENT, Length, OverflowBehavior, SplitPane, SplitPaneAxis, SplitPaneOptions,
    SplitPaneResizeMode, UiNode, UiNodeKind, UiStateId, interaction_with_ratio,
    parse_ratio_percent,
};

impl SplitPane {
    #[must_use]
    pub fn new() -> Self {
        Self {
            state_id: UiStateId::next_for(UiNodeKind::SplitPane),
            children: Vec::new(),
            gap: Length::Px(0.0),
            alignment: Alignment::Start,
            overflow: OverflowBehavior::Fit,
            interaction: interaction_with_ratio(DEFAULT_RATIO_PERCENT),
            axis: SplitPaneAxis::Horizontal,
            ratio_percent: DEFAULT_RATIO_PERCENT,
            min_percent: DEFAULT_MIN_PERCENT,
            max_percent: DEFAULT_MAX_PERCENT,
            handle_width_px: DEFAULT_HANDLE_WIDTH_PX,
            reset_percent: DEFAULT_RATIO_PERCENT,
            resize_mode: SplitPaneResizeMode::PointerAndKeyboard,
        }
    }

    #[must_use]
    pub fn child(mut self, child: impl Into<UiNode>) -> Self {
        self.children.push(child.into());
        self
    }

    #[must_use]
    pub fn gap(mut self, gap: Length) -> Self {
        self.gap = gap;
        self
    }

    #[must_use]
    pub fn align(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }

    #[must_use]
    pub fn overflow(mut self, overflow: OverflowBehavior) -> Self {
        self.overflow = overflow;
        self
    }

    #[must_use]
    pub fn axis(mut self, axis: SplitPaneAxis) -> Self {
        self.axis = axis;
        self
    }

    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        if let Some(percent) = parse_ratio_percent(value.as_str()) {
            self.ratio_percent = self.clamped(percent);
        }
        self.interaction.value = value;
        self
    }

    #[must_use]
    pub fn ratio_percent(mut self, percent: u8) -> Self {
        self.set_ratio_percent(percent);
        self
    }

    #[must_use]
    pub fn min_percent(mut self, percent: u8) -> Self {
        self.min_percent = percent.min(self.max_percent);
        self.set_ratio_percent(self.ratio_percent);
        self
    }

    #[must_use]
    pub fn max_percent(mut self, percent: u8) -> Self {
        self.max_percent = percent.max(self.min_percent);
        self.set_ratio_percent(self.ratio_percent);
        self
    }

    #[must_use]
    pub fn reset_percent(mut self, percent: u8) -> Self {
        self.reset_percent = self.clamped(percent);
        self
    }

    #[must_use]
    pub fn options(mut self, options: SplitPaneOptions) -> Self {
        self.axis = options.axis;
        self.min_percent = options.min_percent.min(options.max_percent);
        self.max_percent = options.max_percent.max(self.min_percent);
        self.reset_percent = self.clamped(options.reset_percent);
        self.handle_width_px = options.handle_width_px;
        self.resize_mode = options.resize_mode;
        self.overflow = options.overflow;
        self.set_ratio_percent(options.ratio_percent);
        self
    }

    #[must_use]
    pub const fn options_value(&self) -> SplitPaneOptions {
        SplitPaneOptions {
            axis: self.axis,
            ratio_percent: self.ratio_percent,
            min_percent: self.min_percent,
            max_percent: self.max_percent,
            reset_percent: self.reset_percent,
            handle_width_px: self.handle_width_px,
            resize_mode: self.resize_mode,
            overflow: self.overflow,
        }
    }

    #[must_use]
    pub const fn axis_value(&self) -> SplitPaneAxis {
        self.axis
    }

    #[must_use]
    pub const fn ratio_percent_value(&self) -> u8 {
        self.ratio_percent
    }

    #[must_use]
    pub const fn min_percent_value(&self) -> u8 {
        self.min_percent
    }

    #[must_use]
    pub const fn max_percent_value(&self) -> u8 {
        self.max_percent
    }

    #[must_use]
    pub const fn handle_width_px_value(&self) -> u8 {
        self.handle_width_px
    }

    #[must_use]
    pub const fn reset_percent_value(&self) -> u8 {
        self.reset_percent
    }

    #[must_use]
    pub const fn resize_mode_value(&self) -> SplitPaneResizeMode {
        self.resize_mode
    }

    #[must_use]
    pub const fn overflow_value(&self) -> OverflowBehavior {
        self.overflow
    }

    pub(in super::super) fn set_ratio_percent(&mut self, percent: u8) {
        self.ratio_percent = self.clamped(percent);
        self.interaction.value = self.ratio_percent.to_string();
    }
}
