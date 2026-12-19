use super::{
    KucInteractionActionClass, KucInteractionLocator, KucInteractionLocatorError,
    KucInteractionRequestError, KucInteractionSelector, KucOpaqueClickContinuation,
    KucOpaqueClickContinuationError, KucOpaqueInteractionRequest, KucOpaqueSearchTraceContinuation,
    KucOpaqueTextSelectionContinuation, KucSearchTraceContinuationError,
    KucTextSelectionContinuationError,
};

impl KucInteractionSelector {
    #[must_use]
    pub fn new(
        action_identity: impl Into<String>,
        action_class: KucInteractionActionClass,
    ) -> Self {
        Self {
            action_identity: action_identity.into(),
            action_class,
        }
    }
}

impl std::fmt::Display for KucInteractionLocatorError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Missing => "interaction action is missing",
            Self::Disabled => "interaction action is disabled",
            Self::Hidden => "interaction action is hidden",
            Self::Ambiguous => "interaction action is ambiguous",
            Self::Duplicate => "interaction action is duplicated",
        })
    }
}

impl std::error::Error for KucInteractionLocatorError {}

impl std::fmt::Display for KucInteractionRequestError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::RootMismatch => "interaction request belongs to another root",
            Self::Stale => "interaction request is stale",
            Self::Duplicate => "interaction request is duplicated",
            Self::AlreadyQueued => "interaction request is already queued",
        })
    }
}

impl std::error::Error for KucInteractionRequestError {}

impl std::fmt::Display for KucTextSelectionContinuationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Unavailable => "current root frame has no selectable text area",
            Self::RootMismatch => "text-selection continuation belongs to another root",
            Self::FrameDiscontinuity => "text-selection continuation requires the next root frame",
            Self::NotApplied => "text-selection continuation was not applied",
            Self::AlreadyApplied => "text-selection continuation was already applied",
            Self::SelectionNotEstablished => {
                "text-selection continuation did not establish selection"
            }
            Self::FloatingNotVisible => "text-selection continuation did not open floating output",
        })
    }
}

impl std::error::Error for KucTextSelectionContinuationError {}

impl std::fmt::Display for KucSearchTraceContinuationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unavailable => formatter.write_str("search trace is unavailable"),
            Self::RootMismatch => formatter.write_str("search trace belongs to another root"),
            Self::FrameDiscontinuity => {
                formatter.write_str("search trace requires the next root frame")
            }
            Self::NotApplied => formatter.write_str("search trace step was not applied"),
            Self::AlreadyApplied => formatter.write_str("search trace step was already applied"),
            Self::FocusNotEstablished => {
                formatter.write_str("search query focus was not established")
            }
            Self::CloseNotApplied => {
                formatter.write_str("search close did not hide the retained strip")
            }
            Self::Interaction(error) => write!(formatter, "search target failed: {error}"),
            Self::Request(error) => write!(formatter, "search request failed: {error}"),
        }
    }
}

impl std::error::Error for KucSearchTraceContinuationError {}

impl std::fmt::Display for KucOpaqueClickContinuationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::RootMismatch => "click continuation belongs to another root",
            Self::FrameDiscontinuity => "click continuation requires the next root frame",
            Self::NotApplied => "click continuation step was not applied",
            Self::AlreadyApplied => "click continuation step was already applied",
            Self::Interaction(error) => return write!(formatter, "click target failed: {error}"),
        })
    }
}

impl std::error::Error for KucOpaqueClickContinuationError {}

impl std::fmt::Debug for KucOpaqueTextSelectionContinuation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("KucOpaqueTextSelectionContinuation(..)")
    }
}

impl std::fmt::Debug for KucOpaqueSearchTraceContinuation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("KucOpaqueSearchTraceContinuation(..)")
    }
}

impl std::fmt::Debug for KucOpaqueInteractionRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("KucOpaqueInteractionRequest(..)")
    }
}

impl std::fmt::Debug for KucOpaqueClickContinuation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("KucOpaqueClickContinuation(..)")
    }
}

impl std::fmt::Debug for KucInteractionLocator {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("KucInteractionLocator(..)")
    }
}
