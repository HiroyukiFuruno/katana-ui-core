use super::{
    StatusBar, StatusBarAction, StatusBarContractViolation, StatusBarDensity, StatusBarEvent,
    StatusBarMode, StatusBarSegment, StatusBarSegmentAlignment, StatusBarState, UiCommonProps,
    UiDismissAction, UiNode, UiNodeKind, UiStateId, UiStatusProps,
};

impl StatusBar {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            state_id: UiStateId::next_for(UiNodeKind::StatusBar),
            common: UiCommonProps::default(),
            status: UiStatusProps::default(),
            children: Vec::new(),
            mode: StatusBarMode::SingleMessage,
            density: StatusBarDensity::Default,
            segments: Vec::new(),
            single_message: None,
            state: StatusBarState::default(),
        }
    }

    #[must_use]
    pub fn mode(mut self, value: StatusBarMode) -> Self {
        self.mode = value;
        self
    }

    #[must_use]
    pub fn density(mut self, value: StatusBarDensity) -> Self {
        self.density = value;
        self
    }

    #[must_use]
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.single_message = Some(value.into());
        self
    }

    #[must_use]
    pub fn segment(mut self, value: StatusBarSegment) -> Self {
        self.segments.push(value);
        self
    }

    #[must_use]
    pub fn dismiss_action(mut self, value: UiDismissAction) -> Self {
        self.status.dismiss_action = value;
        self
    }

    #[must_use]
    pub fn common(mut self, value: UiCommonProps) -> Self {
        self.common = value;
        self
    }

    #[must_use]
    pub fn child(mut self, child: impl Into<UiNode>) -> Self {
        self.children.push(child.into());
        self
    }

    #[must_use]
    pub fn validate(&self) -> Vec<StatusBarContractViolation> {
        match self.mode {
            StatusBarMode::MultiSegment if self.single_message.is_some() => {
                vec![StatusBarContractViolation::MultiSegmentHasSingleMessage]
            }
            StatusBarMode::SingleMessage if !self.segments.is_empty() => {
                vec![StatusBarContractViolation::SingleMessageHasSegments]
            }
            StatusBarMode::SingleMessage | StatusBarMode::MultiSegment => Vec::new(),
        }
    }

    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    #[must_use]
    pub const fn mode_value(&self) -> StatusBarMode {
        self.mode
    }

    #[must_use]
    pub const fn density_value(&self) -> StatusBarDensity {
        self.density
    }

    #[must_use]
    pub fn single_message(&self) -> Option<&str> {
        self.single_message.as_deref()
    }

    #[must_use]
    pub fn segments(&self) -> &[StatusBarSegment] {
        &self.segments
    }

    #[must_use]
    pub fn segments_for(&self, alignment: StatusBarSegmentAlignment) -> Vec<&StatusBarSegment> {
        self.segments
            .iter()
            .filter(|segment| segment.alignment == alignment)
            .collect()
    }

    #[must_use]
    pub fn live_region_labels(&self) -> Vec<&str> {
        [
            StatusBarSegmentAlignment::Leading,
            StatusBarSegmentAlignment::Center,
            StatusBarSegmentAlignment::Trailing,
        ]
        .into_iter()
        .flat_map(|alignment| self.segments_for(alignment))
        .map(|segment| segment.accessibility_label.as_str())
        .collect()
    }

    #[must_use]
    pub fn apply_action(&mut self, action: &StatusBarAction) -> Vec<StatusBarEvent> {
        match action {
            StatusBarAction::PressSegment { id } | StatusBarAction::ActivateSegment { id } => {
                self.press_segment(id)
            }
            StatusBarAction::ShowTooltip { id } => {
                vec![StatusBarEvent::SegmentTooltipShown { id: id.clone() }]
            }
            StatusBarAction::ClosePopover { id } => {
                self.state.open_popover = None;
                vec![StatusBarEvent::SegmentPopoverClosed { id: id.clone() }]
            }
            StatusBarAction::Dismiss => vec![StatusBarEvent::Dismissed],
        }
    }

    #[must_use]
    pub const fn state(&self) -> &StatusBarState {
        &self.state
    }

    pub(super) fn press_segment(&mut self, id: &str) -> Vec<StatusBarEvent> {
        let Some(segment) = self.segments.iter().find(|segment| segment.id == id) else {
            return Vec::new();
        };
        if !segment.interactive {
            return Vec::new();
        }
        if segment.popover.is_some() {
            self.state.open_popover = Some(id.to_string());
            return vec![
                StatusBarEvent::SegmentPressed { id: id.to_string() },
                StatusBarEvent::SegmentPopoverOpened { id: id.to_string() },
            ];
        }
        vec![StatusBarEvent::SegmentPressed { id: id.to_string() }]
    }
}
