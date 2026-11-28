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

#[test]
fn command_chrome_script_covers_the_complete_actual_egui_raw_input_contract()
-> Result<(), Box<dyn Error>> {
    let sequence = run_scripted_sequence()?;
    let frames = &sequence.frames;

    assert_eq!(FRAME_COUNT, frames.len());
    assert_fixture_inventory(&frames[FRAME_INITIAL]);
    assert_initial_floating_surface(&frames[FRAME_INITIAL])?;
    assert_hover_tooltip(&frames[FRAME_HOVER])?;
    assert_floating_and_dropdown_contract(frames)?;
    assert_text_and_search_contract(frames);
    assert_accesskit_labels(frames);
    Ok(())
}

fn assert_floating_and_dropdown_contract(
    frames: &[CommandChromeScriptFrame],
) -> Result<(), Box<dyn Error>> {
    assert_floating_event(
        &frames[FRAME_FLOATING_FOCUS],
        FloatingCommandToolbarEvent::FocusRetained,
    );
    assert_floating_command(&frames[FRAME_FLOATING_FOCUS], "floating-bold");
    assert_floating_closed(
        &frames[FRAME_FLOATING_OUTSIDE_CLOSE],
        FloatingCommandToolbarCloseReason::OutsideClick,
    );
    assert_no_toolbar_command(&frames[FRAME_FLOATING_OUTSIDE_CLOSE]);

    assert_no_command(frames, "disabled");
    assert_toolbar_command(&frames[FRAME_INLINE_BOLD], "inline-bold");

    assert_dropdown_opened(&frames[FRAME_DROPDOWN_OPEN])?;
    assert_dropdown_focus(&frames[FRAME_DROPDOWN_OPEN], "code-01");
    assert_dropdown_focus(&frames[FRAME_DROPDOWN_NEXT], "code-02");
    assert_dropdown_focus(&frames[FRAME_DROPDOWN_PREVIOUS], "code-01");
    assert!(
        frames[FRAME_DROPDOWN_HOME].toolbar.events.is_empty(),
        "Home keeps code-01 focused"
    );
    assert_dropdown_focus(&frames[FRAME_DROPDOWN_END], "code-17");
    assert_dropdown_item_activated(&frames[FRAME_DROPDOWN_ACTIVATE_SELECTED], "code-17");
    assert_dropdown_opened(&frames[FRAME_DROPDOWN_REOPEN])?;
    assert_dropdown_item_activated(&frames[FRAME_DROPDOWN_ACTIVATE_FIRST], "code-01");
    assert_dropdown_opened(&frames[FRAME_DROPDOWN_REOPEN_OUTSIDE])?;
    assert_dropdown_closed(
        &frames[FRAME_DROPDOWN_OUTSIDE_CLOSE],
        CommandChromeDropdownCloseReason::OutsideClick,
    );
    assert_no_toolbar_command(&frames[FRAME_DROPDOWN_OUTSIDE_CLOSE]);
    assert_dropdown_opened(&frames[FRAME_DROPDOWN_REOPEN_ESCAPE])?;
    assert_dropdown_closed(
        &frames[FRAME_DROPDOWN_ESCAPE_CLOSE],
        CommandChromeDropdownCloseReason::Escape,
    );

    assert_floating_closed(
        &frames[FRAME_FLOATING_ESCAPE_CLOSE],
        FloatingCommandToolbarCloseReason::Escape,
    );
    Ok(())
}

fn assert_text_and_search_contract(frames: &[CommandChromeScriptFrame]) {
    assert_text_and_ime_contract(frames);
    assert_search_control_contract(frames);
}

fn assert_text_and_ime_contract(frames: &[CommandChromeScriptFrame]) {
    assert_text_event(
        &frames[FRAME_TEXT_INPUT],
        |event| matches!(event, TextAreaEvent::TextInput(value) if value == "日本語 ⭐️"),
    );
    assert_text_event(&frames[FRAME_TEXT_INPUT], |event| {
        matches!(event, TextAreaEvent::EmojiInput { grapheme_count: 5 })
    });
    assert_text_event(
        &frames[FRAME_IME_PREEDIT],
        |event| matches!(event, TextAreaEvent::ImeComposition(state) if state.preedit == "ほし"),
    );
    assert!(
        frames[FRAME_IME_PREEDIT].search.events.is_empty(),
        "IME preedit must not publish a committed search mutation"
    );
    assert!(
        frames[FRAME_CONTROLLED_PRESENTATION]
            .search
            .events
            .is_empty(),
        "controlled presentation must not synthesize a search command"
    );
    assert!(
        frames[FRAME_CONTROLLED_PRESENTATION]
            .search
            .record
            .query
            .frame
            .layout_identity
            .contains("同期検索 ⭐️")
    );
    assert_text_event(
        &frames[FRAME_IME_COMMIT],
        |event| matches!(event, TextAreaEvent::ImeCommit(value) if value == "⭐️"),
    );
}

fn assert_search_control_contract(frames: &[CommandChromeScriptFrame]) {
    assert_search_query_and_options_contract(frames);
    assert_search_replace_and_close_contract(frames);
}

fn assert_search_query_and_options_contract(frames: &[CommandChromeScriptFrame]) {
    assert_search_event(
        &frames[FRAME_TEXT_INPUT],
        |event| matches!(event, SearchControlStripEvent::SearchQueryChanged(value) if value.contains("日本語") && value.contains('⭐')),
    );
    assert_search_event(&frames[FRAME_MATCH_CASE], |event| {
        matches!(
            event,
            SearchControlStripEvent::SearchOptionChanged {
                option: SearchOptionKind::MatchCase,
                enabled: true,
            }
        )
    });
    assert_search_event(&frames[FRAME_WHOLE_WORD], |event| {
        matches!(
            event,
            SearchControlStripEvent::SearchOptionChanged {
                option: SearchOptionKind::WholeWord,
                enabled: true,
            }
        )
    });
}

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

#[test]
fn command_chrome_script_is_deterministic_for_every_actual_adapter_artifact()
-> Result<(), Box<dyn Error>> {
    let first = run_scripted_sequence()?;
    let second = run_scripted_sequence()?;

    assert_eq!(FRAME_COUNT, first.frames.len());
    assert_eq!(first.frames.len(), second.frames.len());
    for (index, (left, right)) in first.frames.iter().zip(&second.frames).enumerate() {
        assert_eq!(
            artifact_hashes(left),
            artifact_hashes(right),
            "frame {index} changed across independently constructed actual-egui runs"
        );
    }
    Ok(())
}
