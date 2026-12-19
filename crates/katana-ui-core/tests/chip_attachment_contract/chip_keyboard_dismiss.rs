use super::*;

#[test]
fn chip_keeps_typed_options_and_keyboard_dismisses() {
    let mut backspace_chip = Chip::new("Filter")
        .leading_icon("filter")
        .tone(ChipTone::Danger)
        .variant(ChipVariant::Outline)
        .dismissible(true)
        .accessibility_label("Remove filter")
        .focused(true);
    let backspace_id = backspace_chip.state_id().clone();
    let mut delete_chip = Chip::new("Delete").dismissible(true).focused(true);
    let delete_id = delete_chip.state_id().clone();

    assert_eq!(Some("filter"), backspace_chip.leading_icon_value());
    assert_eq!("chip.outline.danger", backspace_chip.theme_token_key());
    assert_eq!(
        vec![ChipEvent::ChipDismissed { id: backspace_id }],
        backspace_chip.apply_action(ChipAction::Keyboard(ChipKeyboardInput::Backspace))
    );
    assert_eq!(
        vec![ChipEvent::ChipDismissed { id: delete_id }],
        delete_chip.apply_action(ChipAction::Keyboard(ChipKeyboardInput::Delete))
    );
}

#[test]
fn disabled_chip_suppresses_press_and_dismiss() {
    let mut chip = Chip::new("Disabled")
        .interactive(true)
        .dismissible(true)
        .disabled(true)
        .focused(true);

    let blocked = [
        chip.apply_action(ChipAction::Press).is_empty(),
        chip.apply_action(ChipAction::Dismiss).is_empty(),
        chip.apply_action(ChipAction::Keyboard(ChipKeyboardInput::Delete))
            .is_empty(),
    ];
    assert_eq!([true, true, true], blocked);
}

#[test]
fn chip_action_contract_covers_pointer_focus_and_component_dispatch() {
    let mut chip = Chip::new("Interactive").interactive(true).dismissible(true);
    let id = chip.state_id().clone();

    assert_eq!(
        vec![ChipEvent::ChipPressed { id: id.clone() }],
        chip.apply_action(ChipAction::Press)
    );
    assert_eq!(
        vec![ChipEvent::Focus { id: id.clone() }],
        chip.apply_action(ChipAction::Focus)
    );
    assert!(chip.apply_action(ChipAction::Focus).is_empty());
    assert!(
        chip.apply_action(ChipAction::Keyboard(ChipKeyboardInput::Other(
            "Escape".to_string(),
        )))
        .is_empty()
    );
    assert_eq!(
        vec![ChipEvent::Blur { id: id.clone() }],
        chip.apply_action(ChipAction::Blur)
    );
    assert!(chip.apply_action(ChipAction::Blur).is_empty());
    assert_eq!(
        vec![ChipEvent::ChipDismissed { id: id.clone() }],
        chip.apply_action(ChipAction::Dismiss)
    );
    assert_eq!(4, chip.callback_log().len());

    let wrong_target = UiAction::press(UiStateId::new("other"));
    assert!(!ComponentAction::apply_action(&mut chip, &wrong_target).handled);
    let press = UiAction::press(id.clone());
    assert!(ComponentAction::apply_action(&mut chip, &press).handled);
    let focus = UiAction::focus(id.clone());
    assert!(ComponentAction::apply_action(&mut chip, &focus).handled);
    let blur = UiAction::blur(id.clone());
    assert!(ComponentAction::apply_action(&mut chip, &blur).handled);
    let unsupported = UiAction::set_value(id, "ignored");
    assert!(!ComponentAction::apply_action(&mut chip, &unsupported).handled);

    let mut dismissible = Chip::new("Dismiss").dismissible(true);
    let dismiss = UiAction::dismiss(dismissible.state_id().clone());
    assert!(ComponentAction::apply_action(&mut dismissible, &dismiss).handled);
}

#[test]
fn chip_group_menu_overflow_calculates_hidden_chips() {
    let first = Chip::new("first");
    let second = Chip::new("second");
    let third = Chip::new("third");
    let second_id = second.state_id().clone();
    let third_id = third.state_id().clone();
    let mut group = ChipGroup::new("filters")
        .chip(first, 40)
        .chip(second, 40)
        .chip(third, 40)
        .gap(5)
        .available_width(95)
        .overflow_trigger_width(20)
        .wrap(false)
        .overflow(ChipGroupOverflow::Menu);

    let layout = group.layout();
    let events = group.apply_action(ChipGroupAction::OpenOverflow);
    let menu = group.overflow_menu();

    assert_eq!(
        [second_id.clone(), third_id.clone()],
        layout.hidden_chip_ids()
    );
    assert!(menu.as_ref().is_some_and(|it| it.children().len() == 2));
    assert_eq!(
        vec![ChipGroupEvent::OverflowOpened {
            hidden_chip_ids: vec![second_id, third_id],
        }],
        events
    );
}

#[test]
fn chip_group_keyboard_dismiss_moves_focus_to_previous_chip() {
    let first = Chip::new("first");
    let first_id = first.state_id().clone();
    let second = Chip::new("second").dismissible(true).focused(true);
    let second_id = second.state_id().clone();
    let mut group = ChipGroup::new("filters").chip(first, 40).chip(second, 40);

    let events = group.dismiss_focused_with_keyboard(ChipKeyboardInput::Backspace);

    assert_eq!(
        vec![ChipGroupEvent::ChipDismissed {
            chip_id: second_id,
            focus_target: ChipGroupFocusTarget::Chip(first_id),
        }],
        events
    );
    assert!(group.chips()[0].chip().focused_value());
}
