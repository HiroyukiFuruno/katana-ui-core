use crate::molecule::command_chrome::{
    CommandChromeCapability, CommandChromeSearchPresentation, CommandChromeText,
    SearchControlCapabilities, SearchControlIcons, SearchControlStrings,
    SearchResultSummaryTemplate,
};
use crate::molecule::structured::{ReplaceMode, SearchOptions};

use super::sanitized_search_projection::{
    SanitizedSearchProjection, SanitizedSearchTextPresentation,
};

pub(super) struct SanitizedSearchPresentation {
    pub(super) label: String,
    pub(super) value: CommandChromeSearchPresentation,
}

impl From<&SanitizedSearchProjection> for SanitizedSearchPresentation {
    fn from(projection: &SanitizedSearchProjection) -> Self {
        let replace_visible = projection.replace.enabled || projection.replace_all.enabled;
        let navigation_enabled = projection.next.enabled || projection.previous.enabled;
        let regex_enabled = projection.regex.enabled;
        let presentation = &projection.presentation;

        Self {
            label: presentation.controls.strip.visible.clone(),
            value: CommandChromeSearchPresentation {
                query: String::new(),
                options: SearchOptions {
                    match_case: projection.match_case.enabled && projection.match_case.current,
                    whole_word: projection.whole_word.enabled && projection.whole_word.current,
                    use_regex: projection.regex.enabled && projection.regex.current,
                },
                result_count: None,
                active_index: None,
                replace_mode: if replace_visible {
                    ReplaceMode::Visible
                } else {
                    ReplaceMode::Hidden
                },
                replace_value: String::new(),
                strings: search_strings(presentation),
                capabilities: SearchControlCapabilities {
                    regex: capability(regex_enabled, presentation.unavailable.regex.clone()),
                    replace: capability(replace_visible, presentation.unavailable.replace.clone()),
                    navigation: capability(
                        navigation_enabled,
                        presentation.unavailable.navigation.clone(),
                    ),
                    close: capability(
                        projection.close.enabled,
                        presentation.unavailable.close.clone(),
                    ),
                },
                icons: SearchControlIcons::default(),
            },
        }
    }
}

fn search_strings(
    presentation: &super::sanitized_search_projection::SanitizedSearchLocalizedPresentation,
) -> SearchControlStrings {
    SearchControlStrings {
        strip: text(&presentation.controls.strip),
        query: text(&presentation.controls.query),
        replace: text(&presentation.controls.replacement),
        match_case: text(&presentation.controls.match_case),
        whole_word: text(&presentation.controls.whole_word),
        use_regex: text(&presentation.controls.regex),
        previous: text(&presentation.operations.previous),
        next: text(&presentation.operations.next),
        replace_one: text(&presentation.operations.replace),
        replace_all: text(&presentation.operations.replace_all),
        close: text(&presentation.operations.close),
        result_summary: SearchResultSummaryTemplate {
            empty: presentation.result_summary.empty.clone(),
            zero_results: presentation.result_summary.zero_results.clone(),
            single_result: presentation.result_summary.single_result.clone(),
            indexed_result: presentation.result_summary.indexed_result.clone(),
            count_results: presentation.result_summary.count_results.clone(),
        },
    }
}

fn text(value: &SanitizedSearchTextPresentation) -> CommandChromeText {
    CommandChromeText::new(
        value.visible.clone(),
        value.tooltip.clone(),
        value.accessibility_label.clone(),
    )
}

fn capability(enabled: bool, unavailable: String) -> CommandChromeCapability {
    if enabled {
        CommandChromeCapability::available()
    } else {
        CommandChromeCapability::unavailable(unavailable)
    }
}

#[cfg(test)]
#[path = "sanitized_search_projection_adapter/tests.rs"]
mod tests;
