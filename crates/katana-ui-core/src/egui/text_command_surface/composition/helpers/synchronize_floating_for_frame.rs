use super::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextSurfaceOutput,
    FloatingCommandToolbarPresentation, FloatingCommandToolbarVisibility, caret_toolbar_visible,
    rect,
};

impl EguiTextCommandSurfaceAdapter {
    pub(in super::super) fn synchronize_floating_for_frame(
        &mut self,
        surface: &mut EguiTextCommandSurface,
        text: &EguiTextSurfaceOutput,
        selection: (usize, usize),
    ) {
        let caret_toolbar_visible = caret_toolbar_visible(surface, selection);
        if selection.0 == selection.1 && !caret_toolbar_visible {
            self.floating_selection = None;
            self.closed_selection = None;
            if let Some(floating) = surface.floating.as_mut() {
                let _ = floating.synchronize_presentation(FloatingCommandToolbarPresentation::new(
                    rect(text.record.frame.selection.caret),
                    rect(text.record.frame.viewport_bounds),
                    FloatingCommandToolbarVisibility::Closed,
                ));
            }
            return;
        }
        if surface.floating.is_none() {
            let Some(toolbar) = surface.deferred_floating_toolbar.take() else {
                return;
            };
            surface.floating = Some(
                crate::molecule::command_chrome::FloatingCommandToolbar::new_adapter_measured(
                    toolbar,
                    rect(text.record.frame.selection.caret),
                    rect(text.record.frame.viewport_bounds),
                ),
            );
        }
        let visibility = if self.closed_selection == Some(selection) {
            FloatingCommandToolbarVisibility::Closed
        } else if surface.floating_visibility_controlled {
            surface.floating_visibility
        } else {
            FloatingCommandToolbarVisibility::Visible
        };
        let frame = &text.record.frame;
        let anchor = frame
            .selection
            .rects
            .last()
            .copied()
            .unwrap_or(frame.selection.caret);
        if let Some(floating) = surface.floating.as_mut() {
            let _ = floating.synchronize_presentation(FloatingCommandToolbarPresentation::new(
                rect(anchor),
                rect(frame.viewport_bounds),
                visibility,
            ));
        }
        self.floating_selection = Some(selection);
    }
}
