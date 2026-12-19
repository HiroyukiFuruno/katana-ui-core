use super::*;

#[test]
fn text_area_options_are_typed_and_rendered() {
    let node = UiNode::from(
        TextArea::new("Composer")
            .value("draft")
            .placeholder("Message")
            .font_role("body")
            .disabled(true)
            .readonly(true)
            .invalid(true)
            .min_rows(2)
            .max_rows(8)
            .auto_grow(true)
            .wrap_policy(TextAreaWrapPolicy::Soft)
            .submit_key(TextAreaSubmitKey::Enter)
            .newline_key(TextAreaNewlineKey::ShiftEnter)
            .tab_behavior(TextAreaTabBehavior::MoveFocus)
            .ime_enabled(true)
            .leading_slot("Attach")
            .trailing_slot("Send")
            .visual_role(UiVisualRole::Input),
    );

    assert_eq!(UiNodeKind::TextArea, node.kind());
    assert_eq!("draft", node.props().interaction.value);
    assert_eq!("Message", node.props().placeholder);
    assert_eq!("body", node.props().font_role);
    assert!(node.props().disabled);
    assert!(node.props().readonly);
    assert!(node.props().invalid);
    let text_area = &node.props().text_area;
    assert_eq!(2, text_area.min_rows);
    assert_eq!(8, text_area.max_rows);
    assert!(text_area.auto_grow);
    assert_eq!(TextAreaWrapPolicy::Soft, text_area.wrap_policy);
    assert_eq!(TextAreaSubmitKey::Enter, text_area.submit_key);
    assert_eq!(TextAreaNewlineKey::ShiftEnter, text_area.newline_key);
    assert_eq!(TextAreaTabBehavior::MoveFocus, text_area.tab_behavior);
    assert!(text_area.ime_enabled);
    assert_eq!(UiVisualRole::Input, node.props().visual_role);
    let text_entry = &node.props().text_entry;
    assert_eq!(
        Some(UiSlotPlacement::Leading),
        text_entry.leading_slot.as_ref().map(|slot| slot.placement)
    );
    assert_eq!(
        Some("Send"),
        text_entry
            .trailing_slot
            .as_ref()
            .map(|slot| slot.label.as_str())
    );
}

#[test]
fn disabled_and_readonly_suppress_text_area_actions() {
    let mut disabled = TextArea::new("Disabled").value("locked").disabled(true);
    let mut readonly = TextArea::new("Readonly").value("locked").readonly(true);

    let disabled_result = disabled.apply_text_area_action(TextAreaAction::Type("x".to_string()));
    let readonly_result = readonly.apply_text_area_action(TextAreaAction::Clear);

    assert!(!disabled_result.handled);
    assert!(!readonly_result.handled);
    assert!(disabled_result.events.is_empty());
    assert!(readonly_result.events.is_empty());
    assert_eq!("locked", disabled.state().value);
    assert_eq!("locked", readonly.state().value);
}

#[test]
fn readonly_text_area_allows_focus_selection_and_submit_without_value_mutation() {
    let mut readonly = TextArea::new("Readonly").value("locked").readonly(true);

    let write = readonly.apply_action(&UiAction::input_value(
        readonly.state_id().clone(),
        "changed",
    ));
    let focus = readonly.apply_action(&UiAction::focus(readonly.state_id().clone()));
    let selection = readonly.apply_action(&UiAction::cursor_selection(
        readonly.state_id().clone(),
        4,
        1,
        4,
    ));
    let submit = readonly.apply_text_area_action(TextAreaAction::Submit);
    let node = UiNode::from(readonly);

    assert!(!write.handled);
    assert!(focus.handled);
    assert!(selection.handled);
    assert!(submit.handled);
    assert_eq!("locked", node.props().interaction.value);
    assert!(node.props().interaction.focused);
    assert_eq!(4, node.props().interaction.cursor);
    assert_eq!(1, node.props().interaction.selection_start);
    assert_eq!(4, node.props().interaction.selection_end);
}

#[test]
fn text_area_component_actions_options_and_key_validation_cover_remaining_paths() {
    let mut text_area = TextArea::new("Composer").value("draft");
    assert_eq!("draft", text_area.options().value);

    assert!(
        text_area
            .apply_action(&UiAction::copy_selection(text_area.state_id().clone()))
            .handled
    );
    assert!(
        text_area
            .apply_action(&UiAction::input_submitted(text_area.state_id().clone()))
            .handled
    );
    assert!(
        text_area
            .apply_action(&UiAction::clear_value(text_area.state_id().clone()))
            .handled
    );
    assert_eq!("", text_area.state().value);
    assert!(
        text_area
            .apply_action(&UiAction::blur(text_area.state_id().clone()))
            .handled
    );
    assert!(text_area.events().contains(&TextAreaEvent::Blur));

    assert_eq!(
        Err(TextAreaValidationError::MinRowsMustBePositive),
        TextArea::new("Rows").min_rows(0).validate()
    );
    assert_eq!(
        Err(TextAreaValidationError::MaxRowsBelowMinRows),
        TextArea::new("Rows").min_rows(4).max_rows(3).validate()
    );

    let mut mod_enter = TextArea::new("Submit")
        .submit_key(TextAreaSubmitKey::ModEnter)
        .newline_key(TextAreaNewlineKey::Disabled);
    assert!(
        mod_enter
            .handle_key(TextAreaKeyChord::mod_enter())
            .is_ok_and(|outcome| outcome.handled)
    );
}
