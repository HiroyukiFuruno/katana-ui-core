use super::targets::{TEXT_SURFACE_CONTEXT_TARGET_ID, center, overlapping_enabled_bounds};

use super::types::{
    KucInteractionActionClass, KucInteractionLocator, KucInteractionLocatorError,
    KucInteractionRequestError, KucInteractionSelector, KucOpaqueClickContinuation,
    KucOpaqueInteractionRequest, KucOpaqueSearchTraceContinuation,
    KucOpaqueTextSelectionContinuation, KucSearchTraceContinuationError,
    KucTextSelectionContinuationError, OpaqueClickPhase, SearchTracePhase, TextSelectionGeometry,
    TextSelectionPhase,
};

use super::{
    BoundAccessKitEvidence, EguiTextCommandSurfaceOutput, HashSet, KucRootEventBatchContext,
    RefCell,
};

#[path = "locator/begin_text_focus.rs"]
mod begin_text_focus;

#[path = "locator/request.rs"]
mod request;
