use super::{
    ProgressMeterShape, ProgressMeterSpec, StatusBarPopoverSpec, StatusBarSegment,
    StatusBarSegmentAlignment, UiTone,
};

impl ProgressMeterSpec {
    #[must_use]
    pub fn new(shape: ProgressMeterShape, percent: u8) -> Self {
        Self {
            shape,
            percent: percent.min(100),
            label: String::new(),
            tone: UiTone::Neutral,
            tooltip: String::new(),
        }
    }

    #[must_use]
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = value.into();
        self
    }

    #[must_use]
    pub fn tone(mut self, value: UiTone) -> Self {
        self.tone = value;
        self
    }

    #[must_use]
    pub fn tooltip(mut self, value: impl Into<String>) -> Self {
        self.tooltip = value.into();
        self
    }

    #[must_use]
    pub const fn percent(&self) -> u8 {
        self.percent
    }

    #[must_use]
    pub const fn shape(&self) -> ProgressMeterShape {
        self.shape
    }

    #[must_use]
    pub fn label_text(&self) -> &str {
        &self.label
    }

    #[must_use]
    pub const fn tone_value(&self) -> UiTone {
        self.tone
    }

    #[must_use]
    pub fn tooltip_text(&self) -> &str {
        &self.tooltip
    }
}

impl StatusBarSegment {
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            id: id.into(),
            accessibility_label: label.clone(),
            label,
            icon: None,
            tone: UiTone::Neutral,
            alignment: StatusBarSegmentAlignment::Leading,
            tooltip: None,
            interactive: false,
            popover: None,
            progress: None,
        }
    }

    #[must_use]
    pub fn alignment(mut self, value: StatusBarSegmentAlignment) -> Self {
        self.alignment = value;
        self
    }

    #[must_use]
    pub fn icon(mut self, value: impl Into<String>) -> Self {
        self.icon = Some(value.into());
        self
    }

    #[must_use]
    pub fn tone(mut self, value: UiTone) -> Self {
        self.tone = value;
        self
    }

    #[must_use]
    pub fn tooltip(mut self, value: impl Into<String>) -> Self {
        self.tooltip = Some(value.into());
        self
    }

    #[must_use]
    pub fn interactive(mut self, value: bool) -> Self {
        self.interactive = value;
        self
    }

    #[must_use]
    pub fn popover(mut self, value: StatusBarPopoverSpec) -> Self {
        self.popover = Some(value);
        self.interactive = true;
        self
    }

    #[must_use]
    pub fn progress(mut self, value: ProgressMeterSpec) -> Self {
        self.progress = Some(value);
        self
    }

    #[must_use]
    pub fn accessibility_label(mut self, value: impl Into<String>) -> Self {
        self.accessibility_label = value.into();
        self
    }

    #[must_use]
    pub fn icon_name(&self) -> Option<&str> {
        self.icon.as_deref()
    }

    #[must_use]
    pub const fn tone_value(&self) -> UiTone {
        self.tone
    }

    #[must_use]
    pub const fn alignment_value(&self) -> StatusBarSegmentAlignment {
        self.alignment
    }

    #[must_use]
    pub fn tooltip_text(&self) -> Option<&str> {
        self.tooltip.as_deref()
    }

    #[must_use]
    pub const fn is_interactive(&self) -> bool {
        self.interactive
    }

    #[must_use]
    pub const fn popover_spec(&self) -> Option<&StatusBarPopoverSpec> {
        self.popover.as_ref()
    }

    #[must_use]
    pub const fn progress_spec(&self) -> Option<&ProgressMeterSpec> {
        self.progress.as_ref()
    }
}
