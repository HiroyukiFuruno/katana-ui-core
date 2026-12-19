use super::*;

#[test]
fn action_targets_only_the_matching_component_state() {
    let mut first = Button::new("Save");
    let mut second = Button::new("Save");
    let action = UiAction::button_press(first.state_id().clone());

    let first_result = first.apply_action(&action);
    let second_result = second.apply_action(&action);

    assert!(first_result.handled);
    assert!(!second_result.handled);
    assert_eq!(1, first_result.callback_log.len());
    assert_eq!("button_press", first_result.callback_log[0].action);
}

#[test]
fn app_global_state_updates_component_owned_state_via_handle() {
    let mut button = Button::new("Next page").loading(true);
    let button_state = button.state_handle();
    let press_while_loading = UiAction::button_press(button.state_id().clone());

    assert!(!button.apply_action(&press_while_loading).handled);
    button_state.update(|state| {
        state.loading = false;
    });
    let mut button = button.sync_state(&button_state);
    let press_after_loading = UiAction::button_press(button.state_id().clone());

    assert!(button.apply_action(&press_after_loading).handled);
}

#[test]
fn component_state_binding_defaults_and_atom_update_state_keep_snapshot_in_sync() {
    let mut button = Button::new("Save");
    let handle = ComponentStateBinding::state_handle(&button);
    handle.update(|state| state.interaction.value = "from-handle".to_string());
    ComponentStateBinding::sync_state(&mut button, &handle);
    assert_eq!(
        "from-handle",
        ComponentStateBinding::state_snapshot(&button)
            .interaction
            .value
    );

    ComponentStateBinding::update_state(&mut button, |state| {
        state.loading = true;
    });
    assert!(ComponentStateBinding::state_snapshot(&button).loading);

    let updated = Button::new("Updated").update_state(|state| {
        state.interaction.value = "from-builder".to_string();
    });
    assert_eq!("from-builder", updated.state_snapshot().interaction.value);

    let mut replacement = Button::new("Replacement").state_snapshot();
    replacement.interaction.value = "from-set-state".to_string();
    let replaced = Button::new("Replaced").set_state(replacement);
    assert_eq!(
        "from-set-state",
        replaced.state_snapshot().interaction.value
    );
}

#[test]
fn state_handle_supports_react_like_get_set_and_update_without_global_store() {
    let mut initial_state = Button::new("Save").state_snapshot();
    initial_state.loading = true;
    let state_handle = UiStateHandle::new(initial_state);

    assert!(state_handle.get().loading);
    state_handle.update(|state| {
        state.loading = false;
        state.interaction.value = "ready".to_string();
    });
    assert!(!state_handle.get().loading);
    assert_eq!("ready", state_handle.get().interaction.value);

    let mut next_state = state_handle.get();
    next_state.disabled = true;
    state_handle.set(next_state);

    assert!(state_handle.with(|state| state.disabled));
}

#[test]
fn passive_text_ignores_click_but_button_accepts_generic_click() {
    let mut text = katana_ui_core::atom::Text::new("Tree row");
    let mut button = Button::new("Open row");
    let text_result = text.apply_action(&UiAction::click(text.state_id().clone()));
    let button_result = button.apply_action(&UiAction::click(button.state_id().clone()));

    assert!(!text_result.handled);
    assert!(button_result.handled);
    assert_eq!("click", button_result.callback_log[0].action);
    assert_eq!(button.state_id(), &button_result.callback_log[0].target);
}

#[test]
fn state_id_is_unique_and_value_updates_only_matching_target() {
    let mut first = Input::new("Name");
    let mut second = Input::new("Name");
    let action = UiAction::input_value(first.state_id().clone(), "KUC");

    assert_ne!(first.state_id(), second.state_id());
    let first_result = first.apply_action(&action);
    let second_result = second.apply_action(&action);

    assert!(first_result.handled);
    assert!(!second_result.handled);
    assert_eq!("KUC", UiNode::from(first).props().interaction.value);
    assert_eq!("", UiNode::from(second).props().interaction.value);
}

#[test]
fn component_action_updates_owned_state_before_rendering() {
    let mut input = Input::new("Text input");
    let action = UiAction::input_value(input.state_id().clone(), "typed");

    let result = input.apply_action(&action);
    let node = UiNode::from(input);

    assert!(result.handled);
    assert_eq!("typed", result.after.value);
    assert_eq!("typed", node.props().interaction.value);
    assert_eq!("input_value", result.callback_log[0].action);
}

#[test]
fn focus_hover_active_and_cursor_state_are_owned_by_target_component() {
    let mut button = Button::new("Save").focusable(true);
    let mut input = Input::new("Text input");

    let focus_result = button.apply_action(&UiAction::focus(button.state_id().clone()));
    let hover_result = button.apply_action(&UiAction::hover(button.state_id().clone(), true));
    let active_result = button.apply_action(&UiAction::active(button.state_id().clone(), true));
    let cursor_result = input.apply_action(&UiAction::cursor_selection(
        input.state_id().clone(),
        3,
        1,
        3,
    ));

    let button_node = UiNode::from(button);
    let input_node = UiNode::from(input);

    assert!(focus_result.handled);
    assert!(hover_result.handled);
    assert!(active_result.handled);
    assert!(cursor_result.handled);
    assert!(button_node.props().interaction.focused);
    assert!(button_node.props().interaction.hovered);
    assert!(button_node.props().interaction.active);
    assert_eq!(3, input_node.props().interaction.cursor);
    assert_eq!(1, input_node.props().interaction.selection_start);
    assert_eq!(3, input_node.props().interaction.selection_end);
}
