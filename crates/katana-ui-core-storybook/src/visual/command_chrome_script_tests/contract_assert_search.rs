use super::*;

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

pub(super) fn assert_floating_and_dropdown_contract(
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

pub(super) fn assert_text_and_search_contract(frames: &[CommandChromeScriptFrame]) {
    assert_text_and_ime_contract(frames);
    assert_search_control_contract(frames);
}

pub(super) fn assert_text_and_ime_contract(frames: &[CommandChromeScriptFrame]) {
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

pub(super) fn assert_search_control_contract(frames: &[CommandChromeScriptFrame]) {
    assert_search_query_and_options_contract(frames);
    assert_search_replace_and_close_contract(frames);
}

pub(super) fn assert_search_query_and_options_contract(frames: &[CommandChromeScriptFrame]) {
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
