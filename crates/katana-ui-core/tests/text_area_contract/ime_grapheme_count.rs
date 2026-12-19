use super::*;

#[test]
fn ime_composition_lifecycle_commits_once() {
    let mut text_area = TextArea::new("IME").ime_enabled(true);

    let start = TextAreaAction::composition(TextAreaCompositionPhase::Start, "に", 3);
    let _ = text_area.apply_text_area_action(start);
    let _ = text_area.apply_text_area_action(TextAreaAction::composition(
        TextAreaCompositionPhase::Update,
        "日本\n語",
        "日本\n語".len(),
    ));
    let commit = text_area.apply_text_area_action(TextAreaAction::ime_commit("日本語"));

    assert!(text_area.state().composition.is_none());
    assert_eq!("日本語", text_area.state().value);
    let commit_event = TextAreaEvent::ImeCommit("日本語".to_string());
    assert!(commit.events.contains(&commit_event));
    assert_eq!(
        1,
        text_area
            .events()
            .iter()
            .filter(|event| matches!(event, TextAreaEvent::ImeCommit(_)))
            .count()
    );
}

#[test]
fn ime_commit_emoji_emits_emoji_input_event_with_typed_value_grapheme_count_for_star_emoji()
-> Result<(), Box<dyn Error>> {
    let mut text_area = TextArea::new("Emoji").ime_enabled(true);

    let result = text_area.apply_text_area_action(TextAreaAction::ImeCommit("⭐️".to_string()));
    let grapheme_count = result
        .events
        .iter()
        .find_map(|event| {
            if let TextAreaEvent::EmojiInput { grapheme_count } = event {
                Some(*grapheme_count)
            } else {
                None
            }
        })
        .ok_or_else(|| std::io::Error::other("EmojiInput should be emitted"))?;
    let expected_event = TextAreaEvent::EmojiInput { grapheme_count: 1 };
    let expected_commit = TextAreaEvent::ImeCommit("⭐️".to_string());
    let expected_change = TextAreaEvent::Change("⭐️".to_string());
    let expected_grapheme_count = "⭐️".graphemes(true).count();

    assert!(result.handled);
    assert_eq!("⭐️", text_area.state().value);
    assert!(result.events.contains(&expected_commit));
    assert!(result.events.contains(&expected_event));
    assert!(result.events.contains(&expected_change));
    assert_eq!(expected_grapheme_count, grapheme_count);
    assert_eq!(3, result.events.len());
    Ok(())
}

#[test]
fn type_multiple_emojis_emits_emoji_input_event_with_grapheme_count_of_whole_typed_value()
-> Result<(), Box<dyn Error>> {
    let mut text_area = TextArea::new("Emoji");
    let value = "🙂😄";

    let result = text_area.apply_text_area_action(TextAreaAction::Type(value.to_string()));
    let grapheme_count = result
        .events
        .iter()
        .find_map(|event| {
            if let TextAreaEvent::EmojiInput { grapheme_count } = event {
                Some(*grapheme_count)
            } else {
                None
            }
        })
        .ok_or_else(|| std::io::Error::other("EmojiInput should be emitted"))?;

    assert!(result.handled);
    assert_eq!(value, text_area.state().value);
    assert_eq!(2, grapheme_count);
    assert_eq!(value.graphemes(true).count(), grapheme_count);
    Ok(())
}

#[test]
fn text_area_grapheme_navigation_selection_and_disabled_ime_cover_boundaries() {
    let value = "e\u{301}👍🏻✈️";
    let mut text_area = TextArea::new("Unicode").value(value);

    assert!(
        text_area
            .apply_text_area_action(TextAreaAction::MoveCaret(TextAreaCaretMove::Start))
            .handled
    );
    assert!(
        text_area
            .apply_text_area_action(TextAreaAction::MoveCaret(TextAreaCaretMove::NextGrapheme))
            .handled
    );
    assert_eq!("e\u{301}".len(), text_area.state().caret);
    assert!(
        text_area
            .apply_text_area_action(TextAreaAction::MoveCaret(TextAreaCaretMove::End))
            .handled
    );
    assert_eq!(value.len(), text_area.state().caret);
    assert!(
        text_area
            .apply_text_area_action(TextAreaAction::MoveCaret(TextAreaCaretMove::To(2)))
            .handled
    );
    assert_eq!(1, text_area.state().caret);
    let _ = text_area.apply_text_area_action(TextAreaAction::MoveCaret(TextAreaCaretMove::Start));
    assert!(
        !text_area
            .apply_text_area_action(TextAreaAction::DeleteBackward)
            .handled
    );

    let selected = text_area.apply_text_area_action(TextAreaAction::Select(TextAreaSelection {
        start: value.len(),
        end: 0,
    }));
    assert!(selected.handled);
    assert_eq!(0, selected.state.caret);
    let replaced = text_area.apply_text_area_action(TextAreaAction::Type("🙂".to_string()));
    assert_eq!("🙂", replaced.state.value);
    assert!(
        replaced
            .events
            .iter()
            .any(|event| matches!(event, TextAreaEvent::EmojiInput { grapheme_count: 1 }))
    );

    let mut no_ime = TextArea::new("No IME").ime_enabled(false);
    assert!(
        !no_ime
            .apply_text_area_action(TextAreaAction::composition(
                TextAreaCompositionPhase::Start,
                "に",
                3
            ))
            .handled
    );
    assert!(
        !no_ime
            .apply_text_area_action(TextAreaAction::ime_commit("日本語"))
            .handled
    );
}
