use super::{FullTextCommandSurfaceRawInputStage, KucOpaqueMotionContinuationError};

impl FullTextCommandSurfaceRawInputStage {
    pub(super) fn new(input: egui::RawInput) -> Self {
        Self { input }
    }

    /// Adds this stage to a consumer-owned egui frame input.
    pub fn apply_to(&self, input: &mut egui::RawInput) {
        input.events.extend(self.input.events.iter().cloned());
        input.screen_rect = self.input.screen_rect;
        input.viewports.extend(self.input.viewports.clone());
    }

    /// Returns the number of events in this deterministic stage.
    #[must_use]
    pub fn event_count(&self) -> usize {
        self.input.events.len()
    }
}

impl std::fmt::Debug for FullTextCommandSurfaceRawInputStage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FullTextCommandSurfaceRawInputStage")
            .field("event_count", &self.event_count())
            .finish_non_exhaustive()
    }
}

impl std::fmt::Display for KucOpaqueMotionContinuationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Selection(error) => write!(formatter, "selection continuation failed: {error}"),
            Self::Search(error) => write!(formatter, "search continuation failed: {error}"),
            Self::Click(error) => write!(formatter, "click continuation failed: {error}"),
        }
    }
}
