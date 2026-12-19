use super::{
    TextAreaAction, TextAreaActionOutcome, TextAreaKeyChord, TextSurface, TextSurfaceActionOutcome,
    TextSurfaceEvent, TextSurfaceFrameInput, TextSurfaceFrameRecord, TextSurfaceLayout,
    TextSurfaceProps, TextSurfaceState,
};

impl TextSurface {
    #[must_use]
    pub fn new(props: TextSurfaceProps) -> Self {
        let state = TextSurfaceState::new(
            props.text_area.state().clone(),
            props.viewport.scroll_x,
            props.viewport.scroll_y,
        );
        Self {
            props,
            state,
            caret_affinity: None,
            preferred_column: None,
        }
    }

    #[must_use]
    pub fn props(&self) -> &TextSurfaceProps {
        &self.props
    }

    #[must_use]
    pub fn state(&self) -> &TextSurfaceState {
        &self.state
    }

    /// Makes the adapter-owned layout the source of the viewport dimensions.
    pub fn use_adapter_measured_viewport(&mut self) {
        self.props.viewport_sizing =
            super::super::props::TextSurfaceViewportSizing::AdapterMeasured;
    }

    /// Synchronizes host-controlled text without emitting a user-input event.
    pub fn synchronize_value(&mut self, value: impl Into<String>) -> bool {
        if !self.props.text_area.synchronize_value(value) {
            return false;
        }
        self.state.text_area = self.props.text_area.state().clone();
        self.caret_affinity = None;
        self.preferred_column = None;
        true
    }

    /// Synchronizes adapter-measured viewport size without changing interaction-owned state.
    #[must_use]
    pub fn synchronize_measured_viewport_size(&mut self, width: u32, height: u32) -> bool {
        let width = width.max(1);
        let height = height.max(1);
        if self.props.viewport.width == width && self.props.viewport.height == height {
            return false;
        }
        self.props.viewport.width = width;
        self.props.viewport.height = height;
        true
    }

    #[must_use]
    pub fn frame(&self, layout: &TextSurfaceLayout) -> TextSurfaceFrameRecord {
        let gutter_width = self
            .props
            .gutter
            .as_ref()
            .map_or(0, |gutter| gutter.layout_derived_width(layout));
        let surface_bounds = crate::render_model::UiRect::new(
            layout.content_bounds.x.saturating_sub(gutter_width as i32),
            layout.content_bounds.y,
            layout.content_bounds.width.saturating_add(gutter_width),
            layout.content_bounds.height,
        );
        self.frame_with_bounds(layout, surface_bounds, layout.content_bounds)
    }

    #[must_use]
    pub fn frame_with_bounds(
        &self,
        layout: &TextSurfaceLayout,
        surface_bounds: crate::render_model::UiRect,
        viewport_bounds: crate::render_model::UiRect,
    ) -> TextSurfaceFrameRecord {
        let viewport = self
            .props
            .viewport
            .scroll_offset(self.state.scroll_x, self.state.scroll_y);
        let gutter_width =
            u32::try_from(viewport_bounds.x.saturating_sub(surface_bounds.x)).unwrap_or_default();
        TextSurfaceFrameRecord::new(TextSurfaceFrameInput {
            layout,
            viewport,
            state: &self.state,
            caret_affinity: self.caret_affinity,
            label: self.props.accessibility_label.clone(),
            accessibility_actions: &self.props.accessibility_actions,
            context_target_label: self.props.context_target_label.as_deref(),
            disabled_reason: self.props.disabled_reason.clone(),
            annotations: &self.props.annotations,
            gutter: self.props.gutter.as_ref(),
            gutter_width,
            surface_bounds,
            viewport_bounds,
        })
    }

    #[cfg(feature = "egui")]
    pub(crate) fn consume_stale_ime_terminal(&mut self) -> bool {
        self.props.text_area.consume_stale_ime_commit()
    }

    pub(in super::super) fn apply_text_area_action(
        &mut self,
        action: TextAreaAction,
    ) -> TextSurfaceActionOutcome {
        let selection_requested = matches!(&action, TextAreaAction::Select(_));
        let previous_selection = self.state.text_area.selection;
        let outcome = self.props.text_area.apply_text_area_action(action);
        self.apply_text_area_outcome(outcome, selection_requested, previous_selection)
    }

    pub(super) fn apply_text_area_key(
        &mut self,
        key: TextAreaKeyChord,
    ) -> TextSurfaceActionOutcome {
        let previous_selection = self.state.text_area.selection;
        match self.props.text_area.handle_key(key) {
            Ok(outcome) => self.apply_text_area_outcome(outcome, false, previous_selection),
            Err(error) => TextSurfaceActionOutcome {
                handled: false,
                events: vec![TextSurfaceEvent::KeyValidationFailed { key, error }],
                state: self.state.clone(),
            },
        }
    }

    pub(super) fn apply_text_area_outcome(
        &mut self,
        outcome: TextAreaActionOutcome,
        selection_requested: bool,
        previous_selection: crate::atom::TextAreaSelection,
    ) -> TextSurfaceActionOutcome {
        self.state.text_area = outcome.state.clone();
        self.caret_affinity = None;
        self.preferred_column = None;
        let mut events = outcome
            .events
            .into_iter()
            .map(TextSurfaceEvent::TextArea)
            .collect::<Vec<_>>();
        if outcome.handled && (selection_requested || previous_selection != outcome.state.selection)
        {
            events.push(TextSurfaceEvent::SelectionChanged {
                selection_start: outcome.state.selection.start,
                selection_end: outcome.state.selection.end,
            });
        }
        TextSurfaceActionOutcome {
            handled: outcome.handled,
            events,
            state: self.state.clone(),
        }
    }
}
