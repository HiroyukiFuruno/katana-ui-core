use super::*;

#[test]
fn specialized_press_names_and_non_checkable_selection_are_public_contracts() {
    let target = katana_ui_core::render_model::UiStateId::new("specialized");
    assert_eq!(
        "color_picker_toggle",
        UiAction::Press {
            target: target.clone(),
            source: UiActionSource::ColorPickerOpen,
        }
        .name()
    );
    assert_eq!(
        "scroll_area_press",
        UiAction::Press {
            target,
            source: UiActionSource::ScrollArea,
        }
        .name()
    );

    let mut checkbox = Checkbox::new("Keep checked").checked(true);
    let result = checkbox.apply_action(&UiAction::select_box_selected(
        checkbox.state_id().clone(),
        0,
    ));
    assert!(result.handled);
    assert!(UiNode::from(checkbox).props().checked);
}

#[test]
fn button_press_is_repeatable_and_does_not_become_selection_state() {
    let mut button = Button::new("Next page");
    let action = UiAction::button_press(button.state_id().clone());

    let first = button.apply_action(&action);
    let second = button.apply_action(&action);
    let node = UiNode::from(button);

    assert!(first.handled);
    assert!(second.handled);
    assert_eq!("button_press", first.callback_log[0].action);
    assert_eq!("button_press", second.callback_log[0].action);
    assert!(!node.props().interaction.has_selection);
    assert!(!node.props().interaction.active);
}

#[test]
fn readonly_input_rejects_value_mutation_actions() {
    let mut input = Input::new("Text input").value("locked").readonly(true);
    let input_value_result =
        input.apply_action(&UiAction::input_value(input.state_id().clone(), "changed"));
    let clear_value_result = input.apply_action(&UiAction::clear_value(input.state_id().clone()));
    let cursor_result = input.apply_action(&UiAction::cursor_selection(
        input.state_id().clone(),
        4,
        1,
        4,
    ));
    let node = UiNode::from(input);

    assert!(!input_value_result.handled);
    assert!(!clear_value_result.handled);
    assert!(cursor_result.handled);
    assert!(input_value_result.callback_log.is_empty());
    assert!(clear_value_result.callback_log.is_empty());
    assert_eq!("locked", node.props().interaction.value);
    assert_eq!(4, node.props().interaction.cursor);
    assert_eq!(1, node.props().interaction.selection_start);
    assert_eq!(4, node.props().interaction.selection_end);
}

#[test]
fn loading_button_suppresses_press_until_loading_finishes() {
    let mut button = Button::new("Save").loading(true);
    let result = button.apply_action(&UiAction::button_press(button.state_id().clone()));

    assert!(!result.handled);
    assert!(result.callback_log.is_empty());
}

#[test]
fn clear_action_clears_input_value_only_when_editable() {
    let mut editable = Input::new("Text input")
        .value("typed")
        .clear_action("Clear");
    let mut disabled = Input::new("Text input").value("locked").disabled(true);
    let clear_editable = UiAction::clear_value(editable.state_id().clone());
    let clear_disabled = UiAction::clear_value(disabled.state_id().clone());

    let editable_result = editable.apply_action(&clear_editable);
    let disabled_result = disabled.apply_action(&clear_disabled);

    assert!(editable_result.handled);
    assert!(!disabled_result.handled);
    assert_eq!("", UiNode::from(editable).props().interaction.value);
    assert_eq!("locked", UiNode::from(disabled).props().interaction.value);
}

#[test]
fn selection_actions_update_only_their_owned_state() {
    let mut checkbox = Checkbox::new("Enabled");
    let mut radio = Radio::new("Manual");
    let mut toggle = Toggle::new("Live");

    let checkbox_result = checkbox.apply_action(&UiAction::checkbox_checked(
        checkbox.state_id().clone(),
        true,
    ));
    let radio_result = radio.apply_action(&UiAction::radio_selected(radio.state_id().clone()));
    let toggle_result =
        toggle.apply_action(&UiAction::toggle_checked(toggle.state_id().clone(), true));
    let checkbox_focus = checkbox.apply_action(&UiAction::focus(checkbox.state_id().clone()));
    let radio_hover = radio.apply_action(&UiAction::hover(radio.state_id().clone(), true));
    let toggle_focus = toggle.apply_action(&UiAction::focus(toggle.state_id().clone()));
    let toggle_hover = toggle.apply_action(&UiAction::hover(toggle.state_id().clone(), true));

    assert!(checkbox_result.handled);
    assert!(radio_result.handled);
    assert!(toggle_result.handled);
    assert!(checkbox_focus.handled);
    assert!(radio_hover.handled);
    assert!(toggle_focus.handled);
    assert!(toggle_hover.handled);
    assert!(UiNode::from(checkbox).props().checked);
    let radio_node = UiNode::from(radio);
    let toggle_node = UiNode::from(toggle);
    assert!(radio_node.props().checked);
    assert!(radio_node.props().interaction.hovered);
    assert!(toggle_node.props().checked);
    assert!(toggle_node.props().interaction.focused);
    assert!(toggle_node.props().interaction.hovered);
    assert_eq!("checkbox_checked", checkbox_result.callback_log[0].action);
    assert_eq!("radio_selected", radio_result.callback_log[0].action);
    assert_eq!("toggle_checked", toggle_result.callback_log[0].action);
    assert!(checkbox_focus.after.focused);
}

#[test]
fn slide_action_updates_value_with_component_specific_event_name() {
    let mut slide = SlideControl::new("Opacity");
    let result = slide.apply_action(&UiAction::slide_changed(slide.state_id().clone(), "0.72"));
    let focus = slide.apply_action(&UiAction::focus(slide.state_id().clone()));
    let hover = slide.apply_action(&UiAction::hover(slide.state_id().clone(), true));
    let dragging = slide.apply_action(&UiAction::dragging(slide.state_id().clone(), true));
    let node = UiNode::from(slide);

    assert!(result.handled);
    assert!(focus.handled);
    assert!(hover.handled);
    assert!(dragging.handled);
    assert_eq!("0.72", node.props().interaction.value);
    assert!(node.props().interaction.focused);
    assert!(node.props().interaction.hovered);
    assert!(node.props().interaction.dragging);
    assert_eq!("slide_changed", result.callback_log[0].action);
}
