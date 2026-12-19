use super::super::{StoryCatalog, StoryExample};

use super::molecule_virtualization;

use katana_ui_core::atom;

use katana_ui_core::interaction::UiCallbackLog;

use katana_ui_core::molecule;

use katana_ui_core::molecule::{
    CommandKeyboardInput, CommandLauncherAction, CommandResultRow, ReplaceMode,
    SearchControlStripAction, SearchNavigationDirection, SearchOptionKind, SearchReplaceScope,
};

use katana_ui_core::widget::atoms::{KeyCombo, KeyKind, KeyModifiers, NamedKey, ShortcutCombo};

const SEARCH_RESULT_COUNT: usize = 12;

const SEARCH_ACTIVE_INDEX: usize = 2;

fn search_query_and_option_logs(strip: &mut molecule::SearchControlStrip) -> Vec<UiCallbackLog> {
    let target = strip.state_id().clone();
    let query = strip.apply_action(SearchControlStripAction::SetSearchQuery(
        "heading".to_string(),
    ));
    let match_case = strip.apply_action(SearchControlStripAction::ToggleSearchOption(
        SearchOptionKind::MatchCase,
    ));
    let whole_word = strip.apply_action(SearchControlStripAction::ToggleSearchOption(
        SearchOptionKind::WholeWord,
    ));
    let regex = strip.apply_action(SearchControlStripAction::ToggleSearchOption(
        SearchOptionKind::UseRegex,
    ));
    vec![
        UiCallbackLog::new(
            target.clone(),
            "search_query_changed",
            "query=heading",
            format!("events={query:?}"),
        ),
        UiCallbackLog::new(
            target.clone(),
            "search_option_changed",
            "match_case=false",
            format!("events={match_case:?}"),
        ),
        UiCallbackLog::new(
            target.clone(),
            "search_option_changed",
            "whole_word=false",
            format!("events={whole_word:?}"),
        ),
        UiCallbackLog::new(
            target.clone(),
            "search_option_changed",
            "regex=false",
            format!("events={regex:?}"),
        ),
    ]
}

fn search_navigation_logs(strip: &mut molecule::SearchControlStrip) -> Vec<UiCallbackLog> {
    let target = strip.state_id().clone();
    let navigate = strip.apply_action(SearchControlStripAction::Navigate(
        SearchNavigationDirection::Next,
    ));
    let replace = strip.apply_action(SearchControlStripAction::Replace(SearchReplaceScope::All));
    let result_position = strip.apply_action(SearchControlStripAction::SetResultPosition {
        result_count: SEARCH_RESULT_COUNT,
        active_index: Some(SEARCH_ACTIVE_INDEX),
    });
    vec![
        UiCallbackLog::new(
            target.clone(),
            "search_navigation_requested",
            "active=2",
            format!("events={navigate:?}"),
        ),
        UiCallbackLog::new(
            target.clone(),
            "search_replace_requested",
            "replace=title",
            format!("events={replace:?}"),
        ),
        UiCallbackLog::new(
            target,
            "search_result_position_changed",
            "result=3 / 12",
            format!("events={result_position:?}"),
        ),
    ]
}

#[path = "molecule_command_search/command_palette_control.rs"]
mod command_palette_control;
pub(super) use command_palette_control::examples;
