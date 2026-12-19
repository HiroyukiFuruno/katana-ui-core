use super::{
    TextArea, TextAreaNewlineKey, TextAreaSubmitKey, TextAreaTabBehavior,
    TextSurfaceAccessibilityLabels, TextSurfaceAnnotation, TextSurfaceGutter,
    TextSurfaceInputPolicyPresentation, TextSurfacePoint, TextSurfacePresentation,
    TextSurfaceProps, TextSurfaceViewport, TextSurfaceViewportSizing, UiTextSpan,
};

impl TextSurfacePoint {
    #[must_use]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

impl TextSurfaceViewport {
    #[must_use]
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            scroll_x: 0,
            scroll_y: 0,
        }
    }

    #[must_use]
    pub const fn scroll_offset(mut self, x: i32, y: i32) -> Self {
        self.scroll_x = x;
        self.scroll_y = y;
        self
    }
}

impl TextSurfacePresentation {
    #[must_use]
    pub fn from_props(props: &TextSurfaceProps) -> Self {
        let state = props.text_area.state();
        Self {
            value: state.value.clone(),
            selection_start: state.selection.start,
            selection_end: state.selection.end,
            spans: props.spans.clone(),
            annotations: props.annotations.clone(),
            automatic_gutter: None,
            accessibility_label: props.accessibility_label.clone(),
            accessibility_actions: props.accessibility_actions.clone(),
            context_target_label: props.context_target_label.clone(),
            disabled_reason: props.disabled_reason.clone(),
            readonly: state.readonly,
            disabled: state.disabled,
            ime_enabled: props.text_area.options().ime_enabled,
            input_policy: TextSurfaceInputPolicyPresentation {
                submit_key: props.text_area.options().submit_key,
                newline_key: props.text_area.options().newline_key,
                tab_behavior: props.text_area.options().tab_behavior,
            },
            scroll_request: None,
            focus_request: None,
        }
    }
}

impl Default for TextSurfaceInputPolicyPresentation {
    fn default() -> Self {
        Self {
            submit_key: TextAreaSubmitKey::Enter,
            newline_key: TextAreaNewlineKey::ShiftEnter,
            tab_behavior: TextAreaTabBehavior::MoveFocus,
        }
    }
}

impl TextSurfaceProps {
    #[must_use]
    pub fn new(text_area: TextArea, spans: Vec<UiTextSpan>, viewport: TextSurfaceViewport) -> Self {
        Self {
            text_area,
            spans,
            annotations: Vec::new(),
            gutter: None,
            viewport,
            viewport_sizing: TextSurfaceViewportSizing::default(),
            accessibility_label: String::new(),
            accessibility_actions: TextSurfaceAccessibilityLabels::new(),
            context_target_label: None,
            disabled_reason: None,
            scroll_request: None,
            focus_request: None,
        }
    }

    #[must_use]
    pub const fn adapter_measured_viewport(mut self) -> Self {
        self.viewport_sizing = TextSurfaceViewportSizing::AdapterMeasured;
        self
    }

    #[must_use]
    pub fn annotation(mut self, value: TextSurfaceAnnotation) -> Self {
        self.annotations.push(value);
        self
    }

    #[must_use]
    pub fn gutter(mut self, value: TextSurfaceGutter) -> Self {
        self.gutter = Some(value);
        self
    }

    #[must_use]
    pub fn accessibility_label(mut self, value: impl Into<String>) -> Self {
        self.accessibility_label = value.into();
        self
    }

    #[must_use]
    pub fn accessibility_actions(mut self, value: TextSurfaceAccessibilityLabels) -> Self {
        self.accessibility_actions = value;
        self
    }

    #[must_use]
    pub fn context_target_label(mut self, value: impl Into<String>) -> Self {
        self.context_target_label = Some(value.into());
        self
    }

    #[must_use]
    pub fn disabled_reason(mut self, value: impl Into<String>) -> Self {
        self.disabled_reason = Some(value.into());
        self
    }
}
