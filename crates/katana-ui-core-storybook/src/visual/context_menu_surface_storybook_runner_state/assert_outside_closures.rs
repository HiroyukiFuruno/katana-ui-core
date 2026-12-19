use super::*;

impl ContextMenuStorybookState {
    pub(in super::super) fn assert_keyboard_and_accesskit_closures(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let (keyboard_anchor, accesskit_anchor) = self.keyboard_and_accesskit_anchors()?;
        self.assert_escape_closes_and_returns_focus(keyboard_anchor)?;
        self.assert_outside_click_closes(accesskit_anchor)
    }

    pub(in super::super) fn assert_pointer_escape_and_outside_closures(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pointer_anchor = pointer_anchor(
            &self.context,
            &mut self.text_adapter,
            &mut self.text_surface,
        )?;
        self.assert_escape_closes_and_returns_focus(pointer_anchor.clone())?;
        self.assert_outside_click_closes(pointer_anchor)
    }

    pub(super) fn assert_escape_closes_and_returns_focus(
        &mut self,
        anchor: TextSurfaceContextTargetAnchor,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.menu_adapter.request_open(anchor);
        let _ = self.combined_frame(Vec::new())?;
        let escaped = self.combined_frame(vec![escape_event()])?;
        assert!(escaped.1.record.is_none());
        assert_closed(&escaped.1.events, ContextMenuCloseReason::Escape);
        let focus_returned = self.combined_frame(Vec::new())?;
        assert!(focus_returned.0.record.frame.accessibility.root.focused);
        Ok(())
    }

    pub(super) fn assert_outside_click_closes(
        &mut self,
        anchor: TextSurfaceContextTargetAnchor,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.menu_adapter.request_open(anchor);
        let _ = self.combined_frame(Vec::new())?;
        let pressed = self.combined_frame(vec![outside_event(true)])?;
        let released = self.combined_frame(vec![outside_event(false)])?;
        assert!(released.1.record.is_none());
        assert!(
            pressed
                .1
                .events
                .iter()
                .chain(&released.1.events)
                .any(|event| {
                    event
                        == &ContextMenuEvent::Closed {
                            reason: ContextMenuCloseReason::OutsideClick,
                        }
                })
        );
        Ok(())
    }

    pub(super) fn combined_frame(
        &mut self,
        events: Vec<egui::Event>,
    ) -> Result<
        (
            EguiTextSurfaceOutput,
            EguiContextMenuOutput,
            egui::FullOutput,
        ),
        Box<dyn std::error::Error>,
    > {
        run_combined_frame(
            &self.context,
            &mut self.text_adapter,
            &mut self.text_surface,
            &mut self.menu_adapter,
            events,
        )
    }
}

pub(super) fn assert_closed(events: &[ContextMenuEvent], reason: ContextMenuCloseReason) {
    assert!(
        events
            .iter()
            .any(|event| { event == &ContextMenuEvent::Closed { reason } })
    );
}

pub(super) fn outside_event(pressed: bool) -> egui::Event {
    pointer_event(OUTSIDE_X, OUTSIDE_Y, egui::PointerButton::Primary, pressed)
}
