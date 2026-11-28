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

impl SearchControlCapabilities {
    #[must_use]
    pub const fn all_available() -> Self {
        Self {
            regex: CommandChromeCapability::Available,
            replace: CommandChromeCapability::Available,
            navigation: CommandChromeCapability::Available,
            close: CommandChromeCapability::Available,
        }
    }
}

impl Default for SearchControlCapabilities {
    fn default() -> Self {
        Self::all_available()
    }
}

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

impl CommandChromeSearchStrip {
    #[must_use]
    pub fn new(strip: SearchControlStrip, strings: SearchControlStrings) -> Self {
        Self {
            strip,
            strings,
            capabilities: SearchControlCapabilities::default(),
            icons: SearchControlIcons::default(),
            query_focus_request: None,
            navigation_focus_scope: SearchNavigationFocusScope::default(),
        }
    }

    #[must_use]
    pub fn capabilities(mut self, value: SearchControlCapabilities) -> Self {
        self.capabilities = value;
        self
    }

    #[must_use]
    pub fn icons(mut self, value: SearchControlIcons) -> Self {
        self.icons = value;
        self
    }

    #[must_use]
    pub const fn strings_model(&self) -> &SearchControlStrings {
        &self.strings
    }

    /// Applies a one-shot query focus request without producing a search event.
    pub fn synchronize_query_focus_request(
        &mut self,
        value: Option<crate::text_surface::TextSurfaceFocusRequest>,
    ) -> bool {
        if self.query_focus_request == value {
            return false;
        }
        self.query_focus_request = value;
        true
    }

    #[cfg(feature = "egui")]
    pub(crate) const fn query_focus_request_model(
        &self,
    ) -> Option<&crate::text_surface::TextSurfaceFocusRequest> {
        self.query_focus_request.as_ref()
    }

    #[must_use]
    pub const fn capabilities_model(&self) -> &SearchControlCapabilities {
        &self.capabilities
    }

    #[must_use]
    pub const fn icons_model(&self) -> &SearchControlIcons {
        &self.icons
    }

    #[must_use]
    pub const fn navigation_focus_scope_model(&self) -> SearchNavigationFocusScope {
        self.navigation_focus_scope
    }

    #[cfg(feature = "egui")]
    pub(crate) fn accepts_non_query_enter_navigation(&self) -> bool {
        self.navigation_focus_scope == SearchNavigationFocusScope::AnyTextInputFocused
            && self.capabilities.navigation.is_available()
            && self
                .strip
                .result_count_model()
                .is_some_and(|count| count > 0)
    }

    /// Synchronizes the public retained-input scope for Enter search navigation.
    pub fn synchronize_navigation_focus_scope(
        &mut self,
        value: SearchNavigationFocusScope,
    ) -> bool {
        if self.navigation_focus_scope == value {
            return false;
        }
        self.navigation_focus_scope = value;
        true
    }

    #[must_use]
    pub fn query_model(&self) -> &str {
        self.strip.query_model()
    }

    #[must_use]
    pub fn state_id_model(&self) -> &crate::render_model::UiStateId {
        self.strip.state_id()
    }

    #[must_use]
    pub const fn options_model(&self) -> &SearchOptions {
        self.strip.options_model()
    }

    #[must_use]
    pub const fn replace_mode_model(&self) -> ReplaceMode {
        self.strip.replace_mode_model()
    }

    #[must_use]
    pub const fn result_count_model(&self) -> Option<usize> {
        self.strip.result_count_model()
    }

    #[must_use]
    pub const fn active_index_model(&self) -> Option<usize> {
        self.strip.active_index_model()
    }

    #[must_use]
    pub fn replace_value_model(&self) -> &str {
        self.strip.replace_value_model()
    }

    #[must_use]
    pub fn result_summary_model(&self) -> String {
        self.strings
            .result_summary
            .format(SearchResultSummaryParameters::new(
                self.strip.result_count_model(),
                self.strip.active_index_model(),
            ))
    }
}
