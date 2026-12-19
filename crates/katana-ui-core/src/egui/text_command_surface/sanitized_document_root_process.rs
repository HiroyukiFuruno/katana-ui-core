#[path = "sanitized_document_root_surface.rs"]
mod sanitized_document_root_surface;

use super::super::root::{
    EguiTextCommandSurfaceRoot, EguiTextCommandSurfaceRootError, EguiTextCommandSurfaceRootOutput,
};

use super::super::types::TextCommandSurfaceStyle;

use super::sanitized_document_root_input::SanitizedDocumentRootInput;

use super::sanitized_document_root_style::resolve_style;

use super::sanitized_search_projection::SanitizedSearchProjection;

use super::sanitized_tab_projection::adapter::{
    SanitizedTabProjectionAdapter, SanitizedTabProjectionClosedEvent, SanitizedTabProjectionFrame,
};

use crate::text_raster::{PlatformTextRasterConfig, PlatformTextRasterResources};

use std::cell::Cell;

use std::rc::Rc;

/// Private process state for one retained generic document root.
pub(super) struct SanitizedDocumentRootProcess {
    pub(super) input: SanitizedDocumentRootInput,
    root: EguiTextCommandSurfaceRoot,
    style: TextCommandSurfaceStyle,
    tab_adapter: SanitizedTabProjectionAdapter,
    tab_frame: Option<SanitizedTabProjectionFrame>,
    tab_rendered: bool,
    pub(super) generation: Rc<Cell<u64>>,
    search_projection: Option<SanitizedSearchProjection>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum SanitizedDocumentRootProcessError {
    IdentityChanged,
    StaleRevision { current: u64, received: u64 },
    RevisionConflict { revision: u64 },
    Style(String),
}

#[cfg(test)]
#[path = "sanitized_document_root_process_test_support_tests.rs"]
mod test_support;

#[cfg(test)]
pub(crate) use test_support::SearchProjectionForIme;

#[cfg(test)]
#[path = "sanitized_document_root_process_inline_tests.rs"]
mod tests;

#[path = "sanitized_document_root_process/tab_events_search.rs"]
mod tab_events_search;
#[cfg(test)]
pub(super) use tab_events_search::render_style_error;
