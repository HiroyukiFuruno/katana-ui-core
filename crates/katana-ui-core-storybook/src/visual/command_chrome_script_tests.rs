use super::command_chrome_script::{CommandChromeScriptFrame, run_scripted_sequence};

#[path = "command_chrome_script_assertions_tests.rs"]
mod command_chrome_script_assertions_tests;

use command_chrome_script_assertions_tests::{
    FRAME_COUNT, artifact_hashes, assert_dropdown_closed, assert_dropdown_focus,
    assert_dropdown_item_activated, assert_dropdown_opened, assert_fixture_inventory,
    assert_floating_closed, assert_floating_command, assert_floating_event, assert_hover_tooltip,
    assert_initial_floating_surface, assert_no_command, assert_no_toolbar_command,
    assert_search_event, assert_text_event, assert_toolbar_command,
};

use katana_ui_core::atom::TextAreaEvent;

use katana_ui_core::molecule::command_chrome::{
    CommandChromeDropdownCloseReason, CommandChromeSearchEvent, FloatingCommandToolbarCloseReason,
    FloatingCommandToolbarEvent,
};

use katana_ui_core::molecule::structured::{
    SearchControlStripEvent, SearchOptionKind, SearchReplaceScope,
};

use std::error::Error;

const FRAME_INITIAL: usize = 0;

const FRAME_HOVER: usize = 1;

const FRAME_FLOATING_FOCUS: usize = 2;

const FRAME_FLOATING_OUTSIDE_CLOSE: usize = 3;

const FRAME_INLINE_BOLD: usize = 5;

const FRAME_DROPDOWN_OPEN: usize = 6;

const FRAME_DROPDOWN_NEXT: usize = 7;

const FRAME_DROPDOWN_PREVIOUS: usize = 8;

const FRAME_DROPDOWN_HOME: usize = 9;

const FRAME_DROPDOWN_END: usize = 10;

const FRAME_DROPDOWN_ACTIVATE_SELECTED: usize = 11;

const FRAME_DROPDOWN_REOPEN: usize = 12;

const FRAME_DROPDOWN_ACTIVATE_FIRST: usize = 13;

const FRAME_DROPDOWN_REOPEN_OUTSIDE: usize = 14;

const FRAME_DROPDOWN_OUTSIDE_CLOSE: usize = 15;

const FRAME_DROPDOWN_REOPEN_ESCAPE: usize = 16;

const FRAME_DROPDOWN_ESCAPE_CLOSE: usize = 17;

const FRAME_FLOATING_ESCAPE_CLOSE: usize = 19;

const FRAME_TEXT_INPUT: usize = 21;

const FRAME_IME_PREEDIT: usize = 22;

const FRAME_CONTROLLED_PRESENTATION: usize = 23;

const FRAME_IME_COMMIT: usize = 24;

const FRAME_MATCH_CASE: usize = 25;

const FRAME_WHOLE_WORD: usize = 26;

const FRAME_REPLACE_VALUE: usize = 28;

const FRAME_REPLACE_ONE: usize = 29;

const FRAME_REPLACE_ALL: usize = 30;

const FRAME_REGEX_UNAVAILABLE: usize = 31;

const FRAME_SEARCH_CLOSE: usize = 32;

const FRAME_FLOATING_HIDDEN: usize = 33;

fn assert_search_replace_and_close_contract(frames: &[CommandChromeScriptFrame]) {
    assert_search_event(
        &frames[FRAME_REPLACE_VALUE],
        |event| matches!(event, SearchControlStripEvent::ReplaceValueChanged(value) if value.contains("置換") && value.contains('⭐')),
    );
    assert_search_event(&frames[FRAME_REPLACE_ONE], |event| {
        matches!(
            event,
            SearchControlStripEvent::ReplaceRequested {
                scope: SearchReplaceScope::One,
                ..
            }
        )
    });
    assert_search_event(&frames[FRAME_REPLACE_ALL], |event| {
        matches!(
            event,
            SearchControlStripEvent::ReplaceRequested {
                scope: SearchReplaceScope::All,
                ..
            }
        )
    });
    assert!(
        frames[FRAME_REGEX_UNAVAILABLE].search.events.is_empty(),
        "the unavailable regex capability must not publish an event"
    );
    assert!(
        frames[FRAME_SEARCH_CLOSE]
            .search
            .events
            .contains(&CommandChromeSearchEvent::CloseRequested)
    );
    assert!(frames[FRAME_FLOATING_HIDDEN].floating.events.is_empty());
    assert!(frames[FRAME_FLOATING_HIDDEN].floating.record.is_some());
}

fn assert_accesskit_labels(frames: &[CommandChromeScriptFrame]) {
    let accesskit_labels = frames
        .iter()
        .flat_map(|frame| frame.accesskit_labels.iter())
        .collect::<Vec<_>>();
    assert!(
        accesskit_labels
            .iter()
            .any(|label| label.as_str() == "検索 ⭐️")
    );
    assert!(
        accesskit_labels
            .iter()
            .any(|label| label.as_str() == "太字 ⭐️")
    );
    assert!(
        accesskit_labels
            .iter()
            .any(|label| label.as_str() == "リンク ⭐️")
    );
}

#[path = "command_chrome_script_tests/contract_assert_search.rs"]
mod contract_assert_search;
