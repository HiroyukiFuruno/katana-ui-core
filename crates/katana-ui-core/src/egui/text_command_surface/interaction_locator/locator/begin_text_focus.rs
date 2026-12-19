use super::{
    KucInteractionActionClass, KucInteractionLocator, KucInteractionLocatorError,
    KucInteractionSelector, KucOpaqueInteractionRequest, KucOpaqueSearchTraceContinuation,
    KucOpaqueTextSelectionContinuation, KucSearchTraceContinuationError,
    KucTextSelectionContinuationError, SearchTracePhase, TextSelectionPhase,
};

impl KucInteractionLocator {
    /// Starts a KUC-owned multi-frame pointer selection from this exact root frame.
    pub fn begin_text_selection(
        &self,
    ) -> Result<KucOpaqueTextSelectionContinuation, KucTextSelectionContinuationError> {
        self.begin_text_interaction(true)
    }

    /// Starts a KUC-owned text focus trace without requiring floating command output.
    pub fn begin_text_focus(
        &self,
    ) -> Result<KucOpaqueTextSelectionContinuation, KucTextSelectionContinuationError> {
        self.begin_text_interaction(false)
    }

    pub(super) fn begin_text_interaction(
        &self,
        requires_floating_output: bool,
    ) -> Result<KucOpaqueTextSelectionContinuation, KucTextSelectionContinuationError> {
        let geometry = self
            .selection_geometry
            .ok_or(KucTextSelectionContinuationError::Unavailable)?;
        Ok(KucOpaqueTextSelectionContinuation {
            root_identity: self.root_identity.clone(),
            frame_serial: self.frame_serial,
            geometry,
            phase: TextSelectionPhase::Aim,
            requires_floating_output,
            applied: false,
        })
    }

    /// Starts the KUC-owned generic search trace from the current query input target.
    pub fn begin_search_trace(
        &self,
    ) -> Result<KucOpaqueSearchTraceContinuation, KucSearchTraceContinuationError> {
        let request = self
            .request_search_query_focus()
            .map_err(|error| match error {
                KucInteractionLocatorError::Missing => KucSearchTraceContinuationError::Unavailable,
                other => KucSearchTraceContinuationError::Interaction(other),
            })?;
        Ok(KucOpaqueSearchTraceContinuation {
            root_identity: self.root_identity.clone(),
            frame_serial: self.frame_serial,
            phase: SearchTracePhase::Focus(request),
            applied: false,
        })
    }

    /// Requests focus for the current KUC-owned search query input exactly once.
    pub fn request_search_query_focus(
        &self,
    ) -> Result<KucOpaqueInteractionRequest, KucInteractionLocatorError> {
        let query = self
            .targets
            .iter()
            .filter(|target| target.action_class == KucInteractionActionClass::TextInput)
            .map(|target| target.action_identity.clone())
            .collect::<Vec<_>>();
        let [query] = query.as_slice() else {
            return Err(KucInteractionLocatorError::Missing);
        };
        self.request(KucInteractionSelector::new(
            query.clone(),
            KucInteractionActionClass::TextInput,
        ))
    }
}
