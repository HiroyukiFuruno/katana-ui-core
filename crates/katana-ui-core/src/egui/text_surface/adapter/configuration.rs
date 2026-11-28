use super::super::model::EguiTextSurfaceAdapter;
use crate::render_model::UiRect;

impl EguiTextSurfaceAdapter {
    pub(crate) fn request_focus_for_next_frame(&mut self, focused: bool) {
        self.pending_focus_request = Some(focused);
    }

    pub(crate) fn set_pointer_exclusion_bounds(&mut self, bounds: Vec<UiRect>) {
        self.pointer_exclusion_bounds = bounds;
    }
}
