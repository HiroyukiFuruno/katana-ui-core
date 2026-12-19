use super::*;

#[test]
fn enter_submits_and_shift_enter_inserts_newline() {
    let mut text_area = TextArea::new("Composer")
        .submit_key(TextAreaSubmitKey::Enter)
        .newline_key(TextAreaNewlineKey::ShiftEnter);

    let submit = text_area.handle_key(TextAreaKeyChord::enter());
    let newline = text_area.handle_key(TextAreaKeyChord::shift_enter());

    let submit_event = TextAreaEvent::Submit(String::new());
    assert!(
        submit
            .as_ref()
            .is_ok_and(|outcome| outcome.events.contains(&submit_event))
    );
    assert!(
        newline
            .as_ref()
            .is_ok_and(|outcome| outcome.events.contains(&TextAreaEvent::InsertNewline))
    );
    assert_eq!("\n", text_area.state().value);
}

#[test]
fn unconfigured_key_chord_is_ignored_without_mutating_state() {
    let mut text_area = TextArea::new("Composer");
    let before = text_area.state().clone();

    let outcome = text_area.handle_key(TextAreaKeyChord {
        key: TextAreaKey::Enter,
        shift: true,
        primary_modifier: true,
    });
    assert!(outcome.is_ok(), "valid text area");
    let Ok(outcome) = outcome else {
        return;
    };

    assert!(!outcome.handled);
    assert!(outcome.events.is_empty());
    assert_eq!(&before, text_area.state());
}

#[test]
fn conflicting_submit_and_newline_keys_fail_contract_validation() {
    let conflict = TextArea::new("Composer")
        .submit_key(TextAreaSubmitKey::Enter)
        .newline_key(TextAreaNewlineKey::Enter);
    let disabled = TextArea::new("Composer")
        .submit_key(TextAreaSubmitKey::Disabled)
        .newline_key(TextAreaNewlineKey::Disabled);

    let conflict_error = Err(TextAreaValidationError::ConflictingKeyBindings);
    assert_eq!(conflict_error, conflict.validate());
    assert_eq!(Ok(()), disabled.validate());
}

#[test]
fn editable_clear_common_props_and_fixed_row_measurement_are_explicit() {
    let mut editable = TextArea::new("Editable").value("draft");
    let cleared = editable.apply_text_area_action(TextAreaAction::Clear);
    assert!(cleared.handled);
    assert_eq!("", editable.state().value);
    assert_eq!(
        [TextAreaEvent::Change(String::new())],
        cleared.events.as_slice()
    );

    let common = UiCommonProps {
        disabled: true,
        ..UiCommonProps::default()
    };
    let fixed = TextArea::new("Fixed")
        .value("one\ntwo")
        .min_rows(0)
        .max_rows(0)
        .auto_grow(false)
        .common(common);
    assert_eq!(1, fixed.state().measured_rows);
    assert!(fixed.state().internal_scroll);
    let node = UiNode::from(fixed);
    assert!(node.props().common.disabled);
    assert!(node.props().disabled);
}

#[test]
fn grapheme_caret_and_delete_treat_joined_emoji_as_one_unit() {
    let emoji = "👨‍👩‍👧‍👦";
    let mut text_area = TextArea::new("Emoji").value(format!("a{emoji}b"));
    let after_a = "a".len();
    let after_emoji = format!("a{emoji}").len();

    let move_after_emoji = TextAreaAction::MoveCaret(TextAreaCaretMove::To(after_emoji));
    let _ = text_area.apply_text_area_action(move_after_emoji.clone());
    let _ = text_area.apply_text_area_action(TextAreaAction::MoveCaret(
        TextAreaCaretMove::PreviousGrapheme,
    ));
    assert_eq!(after_a, text_area.state().caret);

    let _ = text_area.apply_text_area_action(move_after_emoji);
    let _ = text_area.apply_text_area_action(TextAreaAction::DeleteBackward);
    assert_eq!("ab", text_area.state().value);
    assert_eq!(after_a, text_area.state().caret);
}

#[test]
fn type_emoji_emits_emoji_input_event_with_typed_value_grapheme_count_for_star_emoji()
-> Result<(), Box<dyn Error>> {
    let mut text_area = TextArea::new("Emoji");

    let result = text_area.apply_text_area_action(TextAreaAction::Type("⭐️".to_string()));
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
    let expected_grapheme_count = "⭐️".graphemes(true).count();

    assert!(result.handled);
    assert_eq!("⭐️", text_area.state().value);
    assert!(result.events.contains(&expected_event));
    assert_eq!(expected_grapheme_count, grapheme_count);
    assert_eq!(3, result.events.len());
    Ok(())
}

#[test]
fn tab_behavior_moves_focus_or_inserts_tab_explicitly() {
    let mut move_focus = TextArea::new("Form").tab_behavior(TextAreaTabBehavior::MoveFocus);
    let mut insert_tab = TextArea::new("Code").tab_behavior(TextAreaTabBehavior::InsertTab);

    let focus = move_focus.handle_key(TextAreaKeyChord::tab());
    let insert = insert_tab.handle_key(TextAreaKeyChord::tab());

    assert!(
        focus
            .as_ref()
            .is_ok_and(|outcome| outcome.events.contains(&TextAreaEvent::FocusMove))
    );
    assert_eq!("", move_focus.state().value);
    let tab_event = TextAreaEvent::Change("\t".to_string());
    assert!(
        insert
            .as_ref()
            .is_ok_and(|outcome| outcome.events.contains(&tab_event))
    );
    assert_eq!("\t", insert_tab.state().value);
}
