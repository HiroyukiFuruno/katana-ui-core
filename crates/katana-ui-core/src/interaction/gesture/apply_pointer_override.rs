use super::{
    ActivePointer, UiGestureSurface, UiSurfaceGestureCommand, UiSurfaceGestureController,
    UiSurfaceGestureEvent, UiSurfaceGestureInput, UiSurfaceGestureOutcome,
    UiSurfaceGestureOverride, UiSurfacePoint, handled,
};

impl UiSurfaceGestureController {
    #[must_use]
    pub fn new(surfaces: impl IntoIterator<Item = UiGestureSurface>) -> Self {
        Self {
            surfaces: surfaces.into_iter().collect(),
            active_pointer: None,
        }
    }

    #[must_use]
    pub fn hit_target(&self, point: UiSurfacePoint) -> Option<&UiGestureSurface> {
        self.surfaces
            .iter()
            .rev()
            .find(|surface| surface.hit(point))
    }

    pub fn apply(&mut self, input: UiSurfaceGestureInput) -> UiSurfaceGestureOutcome {
        match input {
            UiSurfaceGestureInput::PointerDown {
                pointer_id,
                position,
            } => self.pointer_down(pointer_id, position),
            UiSurfaceGestureInput::PointerMove {
                pointer_id,
                position,
            } => self.pointer_move(pointer_id, position),
            UiSurfaceGestureInput::PointerUp {
                pointer_id,
                position,
            } => self.pointer_up(pointer_id, position),
            UiSurfaceGestureInput::SmoothScroll {
                position,
                delta_x,
                delta_y,
            } => self.smooth_scroll(position, delta_x, delta_y),
            UiSurfaceGestureInput::Zoom { multiplier, center } => self.zoom(multiplier, center),
        }
    }

    pub(super) fn pointer_down(
        &mut self,
        pointer_id: u64,
        position: UiSurfacePoint,
    ) -> UiSurfaceGestureOutcome {
        let Some(surface) = self.hit_target(position) else {
            return UiSurfaceGestureOutcome::unhandled(None);
        };
        let target = surface.target.clone();
        if self.active_pointer.is_some() || !surface.capabilities.pointer_pan {
            return UiSurfaceGestureOutcome::unhandled(Some(target));
        }
        self.active_pointer = Some(ActivePointer {
            pointer_id,
            target: target.clone(),
            last: position,
        });
        handled(
            target,
            UiSurfaceGestureInput::PointerDown {
                pointer_id,
                position,
            },
            None,
        )
    }

    pub(super) fn pointer_move(
        &mut self,
        pointer_id: u64,
        position: UiSurfacePoint,
    ) -> UiSurfaceGestureOutcome {
        let Some(active) = self
            .active_pointer
            .as_mut()
            .filter(|value| value.pointer_id == pointer_id)
        else {
            return self.unhandled_at(position);
        };
        let delta_x = (position.x - active.last.x) as f32;
        let delta_y = (position.y - active.last.y) as f32;
        active.last = position;
        handled(
            active.target.clone(),
            UiSurfaceGestureInput::PointerMove {
                pointer_id,
                position,
            },
            Some(UiSurfaceGestureCommand::PanBy { delta_x, delta_y }),
        )
    }

    pub(super) fn pointer_up(
        &mut self,
        pointer_id: u64,
        position: UiSurfacePoint,
    ) -> UiSurfaceGestureOutcome {
        self.active_pointer
            .take_if(|value| value.pointer_id == pointer_id)
            .map_or_else(
                || self.unhandled_at(position),
                |active| {
                    handled(
                        active.target,
                        UiSurfaceGestureInput::PointerUp {
                            pointer_id,
                            position,
                        },
                        None,
                    )
                },
            )
    }

    pub(super) fn unhandled_at(&self, position: UiSurfacePoint) -> UiSurfaceGestureOutcome {
        UiSurfaceGestureOutcome::unhandled(
            self.hit_target(position)
                .map(|surface| surface.target.clone()),
        )
    }

    pub fn apply_with_override(
        &mut self,
        input: UiSurfaceGestureInput,
        mut callback: impl FnMut(&UiSurfaceGestureEvent) -> UiSurfaceGestureOverride,
    ) -> UiSurfaceGestureOutcome {
        self.apply_with_override_dyn(input, &mut callback)
    }

    pub(super) fn apply_with_override_dyn(
        &mut self,
        input: UiSurfaceGestureInput,
        callback: &mut dyn FnMut(&UiSurfaceGestureEvent) -> UiSurfaceGestureOverride,
    ) -> UiSurfaceGestureOutcome {
        let active_pointer = self.active_pointer.clone();
        let mut outcome = self.apply(input);
        let Some(event) = outcome.event.as_ref() else {
            return outcome;
        };
        match callback(event) {
            UiSurfaceGestureOverride::UseDefault => {}
            UiSurfaceGestureOverride::Command(command) => outcome.command = Some(command),
            UiSurfaceGestureOverride::Ignore => {
                match event.input {
                    UiSurfaceGestureInput::PointerDown { .. }
                    | UiSurfaceGestureInput::PointerMove { .. }
                    | UiSurfaceGestureInput::PointerUp { .. } => {
                        self.active_pointer = active_pointer;
                    }
                    _ => {}
                }
                outcome.command = None;
                outcome.captured = false;
            }
        }
        outcome
    }
}
