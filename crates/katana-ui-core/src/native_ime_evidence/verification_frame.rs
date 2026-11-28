use super::NativeImeEvidenceArtifact;

impl NativeImeEvidenceArtifact {
    pub(super) fn has_invalid_frame_observations(&self) -> bool {
        let frame = &self.frame_observations;
        let caret_right = frame.caret.x.checked_add(frame.caret.width);
        let caret_bottom = frame.caret.y.checked_add(frame.caret.height);
        let accesskit_right = frame
            .accesskit
            .bounds
            .x
            .checked_add(frame.accesskit.bounds.width);
        let accesskit_bottom = frame
            .accesskit
            .bounds
            .y
            .checked_add(frame.accesskit.bounds.height);
        frame.measurement_width == 0
            || frame.measurement_height == 0
            || frame.caret.width == 0
            || frame.caret.height == 0
            || caret_right.is_none()
            || caret_bottom.is_none()
            || caret_right.unwrap_or(u32::MAX) > frame.measurement_width
            || caret_bottom.unwrap_or(u32::MAX) > frame.measurement_height
            || accesskit_right.is_none()
            || accesskit_bottom.is_none()
            || frame.hit_tests.is_empty()
            || frame.accesskit.role != "MultilineTextInput"
            || frame.accesskit.value != frame.final_text
            || frame.accesskit.bounds.width == 0
            || frame.accesskit.bounds.height == 0
            || frame.root_id.trim().is_empty()
            || frame.frame_id.trim().is_empty()
            || frame.root_id != self.observations.root_id
            || frame.frame_id != self.observations.frame_id
    }
}
