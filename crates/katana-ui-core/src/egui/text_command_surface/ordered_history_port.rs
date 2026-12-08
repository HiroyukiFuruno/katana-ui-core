use super::host_root::{KucUiSelectionRestoreRequest, KucUiSelectionSnapshot};
use crate::text_surface::{TextSurfaceEvent, TextSurfaceHistoryOperation, TextSurfacePresentation};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KucOrderedHistoryRequest {
    operation: TextSurfaceHistoryOperation,
    delivery: KucOrderedHistoryDelivery,
}

impl KucOrderedHistoryRequest {
    #[must_use]
    pub const fn operation(self) -> TextSurfaceHistoryOperation {
        self.operation
    }
    #[must_use]
    pub const fn delivery(self) -> KucOrderedHistoryDelivery {
        self.delivery
    }
    pub(crate) const fn new(
        operation: TextSurfaceHistoryOperation,
        delivery: KucOrderedHistoryDelivery,
    ) -> Self {
        Self {
            operation,
            delivery,
        }
    }
}

/// Identifies one physical shortcut delivery, including retries of a discarded egui pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KucOrderedHistoryDelivery {
    frame: u64,
    event_index: usize,
}

impl KucOrderedHistoryDelivery {
    #[must_use]
    pub const fn frame(self) -> u64 {
        self.frame
    }

    #[must_use]
    pub const fn event_index(self) -> usize {
        self.event_index
    }

    pub(crate) const fn new(frame: u64, event_index: usize) -> Self {
        Self { frame, event_index }
    }
}

pub struct KucOrderedHistoryResponse {
    presentation: Option<TextSurfacePresentation>,
    selection: Option<KucUiSelectionRestoreRequest>,
    used: AtomicBool,
}

impl KucOrderedHistoryResponse {
    #[must_use]
    pub fn new(
        presentation: TextSurfacePresentation,
        selection: KucUiSelectionRestoreRequest,
    ) -> Self {
        Self {
            presentation: Some(presentation),
            selection: Some(selection),
            used: AtomicBool::new(false),
        }
    }
    pub fn take_once(
        &mut self,
    ) -> Result<(TextSurfacePresentation, KucUiSelectionRestoreRequest), KucOrderedHistoryPortError>
    {
        if self.used.swap(true, Ordering::AcqRel) {
            return Err(KucOrderedHistoryPortError::ResponseReused);
        }
        let presentation = self
            .presentation
            .take()
            .ok_or(KucOrderedHistoryPortError::ResponseReused)?;
        let selection = self
            .selection
            .take()
            .ok_or(KucOrderedHistoryPortError::ResponseReused)?;
        Ok((presentation, selection))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KucOrderedHistoryPortError {
    StaleRequest,
    ResponseReused,
}

pub trait KucOrderedHistoryPort {
    fn resolve(
        &mut self,
        request: KucOrderedHistoryRequest,
    ) -> Result<Option<KucOrderedHistoryResponse>, KucOrderedHistoryPortError>;

    /// Resolves history with the text surface events since the start of input
    /// or the previous history operation in that input. These events include accepted
    /// text and selection changes and also appear in the regular text event stream.
    /// The snapshot captures the restorable selection at the operation boundary.
    fn resolve_at_boundary(
        &mut self,
        request: KucOrderedHistoryRequest,
        _preceding_events: &[TextSurfaceEvent],
        _selection: Option<&KucUiSelectionSnapshot>,
    ) -> Result<Option<KucOrderedHistoryResponse>, KucOrderedHistoryPortError> {
        self.resolve(request)
    }
}
