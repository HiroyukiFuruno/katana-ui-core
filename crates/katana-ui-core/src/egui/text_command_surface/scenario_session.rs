//! KUC-owned retained interaction state for a generic full-surface scenario.
use super::scenario::{
    self, FullTextCommandSurfaceScenarioError, FullTextCommandSurfaceScenarioId,
    consumer_artifact_presentation,
};

use super::{
    EguiTextCommandSurfaceHostProjectionLease, KucOpaqueHostEffectBatch, KucRootEventBatchContext,
};

use crate::atom::TextAreaEvent;

use crate::molecule::command_chrome::CommandChromeSearchEvent;

use crate::molecule::structured::{SearchControlStripEvent, SearchOptionKind, SearchOptions};

use crate::text_surface::TextSurfaceEvent;

use std::cell::{Cell, RefCell};

use std::rc::Rc;

mod types;

pub use self::types::FullTextCommandSurfaceScenarioSession;

use self::types::{ScenarioSessionState, ScenarioSessionUpdate};

impl ScenarioSessionState {
    fn presentation(
        &self,
        id: FullTextCommandSurfaceScenarioId,
    ) -> super::EguiTextCommandSurfacePresentation {
        self.apply_to_presentation(scenario::presentation(id))
    }

    fn consumer_artifact_presentation(&self) -> super::EguiTextCommandSurfacePresentation {
        self.apply_to_presentation(consumer_artifact_presentation())
    }

    fn apply_to_presentation(
        &self,
        mut presentation: super::EguiTextCommandSurfacePresentation,
    ) -> super::EguiTextCommandSurfacePresentation {
        if let Some(text) = &self.text {
            presentation.text.value.clone_from(text);
            presentation.text.annotations.clear();
        }
        if let Some((start, end)) = self.selection
            && valid_selection(&presentation.text.value, start, end)
        {
            presentation.text.selection_start = start;
            presentation.text.selection_end = end;
        }
        if self.search_visible == Some(false) {
            presentation.search = None;
        } else if let Some(search) = &mut presentation.search {
            if let Some(query) = &self.search_query {
                search.value.query.clone_from(query);
            }
            if let Some(options) = self.search_options {
                search.value.options = options;
            }
            if let Some(mode) = self.replace_mode {
                search.value.replace_mode = mode;
            }
            if let Some(value) = &self.replace_value {
                search.value.replace_value.clone_from(value);
            }
            if let Some((result_count, active_index)) = self.result_position {
                search.value.result_count = Some(result_count);
                search.value.active_index = active_index;
            }
        }
        presentation
    }

    fn apply(&mut self, update: ScenarioSessionUpdate, projected_text: &str) {
        let selection_source = update.text.as_deref().unwrap_or(projected_text);
        let accepted_selection = update
            .selection
            .filter(|selection| valid_selection(selection_source, selection.0, selection.1));
        if let Some(text) = update.text {
            self.text = Some(text);
        }
        if let Some(selection) = accepted_selection {
            self.selection = Some(selection);
        }
        if let Some(visible) = update.search_visible {
            self.search_visible = Some(visible);
        }
        if let Some(query) = update.search_query {
            self.search_query = Some(query);
        }
        if !update.search_option_changes.is_empty() {
            let options = self
                .search_options
                .get_or_insert_with(SearchOptions::default);
            for (option, enabled) in update.search_option_changes {
                set_search_option(options, option, enabled);
            }
        }
        if let Some(mode) = update.replace_mode {
            self.replace_mode = Some(mode);
        }
        if let Some(value) = update.replace_value {
            self.replace_value = Some(value);
        }
        if let Some(position) = update.result_position {
            self.result_position = Some(position);
        }
    }
}

fn set_search_option(options: &mut SearchOptions, option: SearchOptionKind, enabled: bool) {
    match option {
        SearchOptionKind::MatchCase => options.match_case = enabled,
        SearchOptionKind::WholeWord => options.whole_word = enabled,
        SearchOptionKind::UseRegex => options.use_regex = enabled,
    }
}

fn valid_selection(value: &str, start: usize, end: usize) -> bool {
    start <= end
        && end <= value.len()
        && value.is_char_boundary(start)
        && value.is_char_boundary(end)
}

#[cfg(test)]
#[path = "scenario_session_tests.rs"]
mod tests;

#[path = "scenario_session/session_lifecycle.rs"]
mod session_lifecycle;
