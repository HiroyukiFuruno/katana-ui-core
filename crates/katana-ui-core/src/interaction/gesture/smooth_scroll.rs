use super::{
    UiRect, UiStateId, UiSurfaceGestureCapabilities, UiSurfaceGestureCommand,
    UiSurfaceGestureController, UiSurfaceGestureEvent, UiSurfaceGestureInput,
    UiSurfaceGestureOutcome, UiSurfaceHostEvent, UiSurfacePoint,
};

impl UiSurfaceGestureController {
    pub(super) fn smooth_scroll(
        &self,
        position: UiSurfacePoint,
        delta_x: f32,
        delta_y: f32,
    ) -> UiSurfaceGestureOutcome {
        self.resolve_capability(position, |capabilities| capabilities.smooth_scroll_pan)
            .map_or_else(
                || self.unhandled_at(position),
                |target| {
                    handled(
                        target,
                        UiSurfaceGestureInput::SmoothScroll {
                            position,
                            delta_x,
                            delta_y,
                        },
                        Some(UiSurfaceGestureCommand::PanBy { delta_x, delta_y }),
                    )
                },
            )
    }

    pub(super) fn zoom(&self, multiplier: f32, center: UiSurfacePoint) -> UiSurfaceGestureOutcome {
        self.resolve_capability(center, |capabilities| capabilities.zoom)
            .filter(|_| multiplier.is_finite() && multiplier > 0.0)
            .map_or_else(
                || self.unhandled_at(center),
                |target| {
                    handled(
                        target,
                        UiSurfaceGestureInput::Zoom { multiplier, center },
                        Some(UiSurfaceGestureCommand::ZoomBy { multiplier, center }),
                    )
                },
            )
    }

    pub fn set_fullscreen(
        &mut self,
        target: &UiStateId,
        fullscreen: bool,
    ) -> Option<UiSurfaceHostEvent> {
        let surface = self
            .surfaces
            .iter_mut()
            .find(|surface| &surface.target == target && surface.capabilities.fullscreen)?;
        surface.fullscreen = fullscreen;
        Some(UiSurfaceHostEvent::FullscreenChanged {
            target: target.clone(),
            fullscreen,
        })
    }

    pub(super) fn resolve_capability(
        &self,
        point: UiSurfacePoint,
        accepts: impl FnOnce(UiSurfaceGestureCapabilities) -> bool,
    ) -> Option<UiStateId> {
        self.hit_target(point)
            .filter(|surface| accepts(surface.capabilities))
            .map(|surface| surface.target.clone())
    }
}

pub(super) fn handled(
    target: UiStateId,
    input: UiSurfaceGestureInput,
    command: Option<UiSurfaceGestureCommand>,
) -> UiSurfaceGestureOutcome {
    UiSurfaceGestureOutcome {
        target: Some(target.clone()),
        event: Some(UiSurfaceGestureEvent { target, input }),
        command,
        captured: true,
    }
}

pub(super) fn contains(bounds: UiRect, point: UiSurfacePoint) -> bool {
    let max_x = bounds.x.saturating_add_unsigned(bounds.width);
    let max_y = bounds.y.saturating_add_unsigned(bounds.height);
    point.x >= bounds.x && point.x < max_x && point.y >= bounds.y && point.y < max_y
}
