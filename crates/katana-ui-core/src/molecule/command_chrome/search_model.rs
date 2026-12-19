use crate::molecule::structured::{ReplaceMode, SearchControlStrip, SearchOptions};

#[cfg(test)]
use crate::render_model::UiIconProps;

use serde::{Deserialize, Serialize};

#[path = "search_model_contract.rs"]
mod contract;

pub use contract::{
    CommandChromeCapability, CommandChromeText, CommandChromeUnavailableCapability,
    SearchControlCapabilities, SearchControlIconSlot, SearchControlIcons, SearchControlStrings,
    SearchResultSummaryParameters, SearchResultSummaryTemplate,
};

#[cfg(test)]
#[path = "search_model_tests.rs"]
mod tests;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandChromeSearchStrip {
    pub(super) strip: SearchControlStrip,
    pub(super) strings: SearchControlStrings,
    pub(super) capabilities: SearchControlCapabilities,
    pub(super) icons: SearchControlIcons,
    pub(super) query_focus_request: Option<crate::text_surface::TextSurfaceFocusRequest>,
    #[serde(default)]
    pub(super) navigation_focus_scope: SearchNavigationFocusScope,
}

/// Determines which retained text-input focus targets may use Enter to navigate search results.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SearchNavigationFocusScope {
    /// Only the Find input owns search navigation keyboard shortcuts.
    #[default]
    QueryFocused,
    /// Any focused retained text input may use Enter and Shift+Enter for search navigation.
    AnyTextInputFocused,
}

/// Controlled search/replace presentation. Updates are not user interaction events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandChromeSearchPresentation {
    pub query: String,
    pub options: SearchOptions,
    pub result_count: Option<usize>,
    pub active_index: Option<usize>,
    pub replace_mode: ReplaceMode,
    pub replace_value: String,
    pub strings: SearchControlStrings,
    pub capabilities: SearchControlCapabilities,
    pub icons: SearchControlIcons,
}

#[path = "search_model/model_capabilities_focus.rs"]
mod model_capabilities_focus;
