use super::*;
use katana_ui_core::render_model::UiInteractionState;

#[test]
fn modal_rejects_closed_unfocused_and_invalid_core_results() {
    let mut state = StorybookScreenState {
        modal_open: false,
        ..StorybookScreenState::default()
    };
    assert!(!state.register_modal_escape_close());
    assert!(!state.register_modal_focus_trap());
    assert!(!state.register_modal_keyboard_escape());

    state.modal_open = true;
    assert!(!state.register_modal_keyboard_escape());
    assert_eq!("modal_keyboard_ignored", state.last_event);
    assert!(!state.register_modal_focus_trap_with(false));

    let ignored = ignored_result(true);
    assert!(!state.register_modal_escape_result(ignored.clone()));
    state.register_modal_overlay_backdrop_result(ignored.clone());
    state.register_modal_overlay_hover_result(ignored.clone());
    state.register_modal_overlay_focus_result(ignored.clone());
    state.register_modal_overlay_escape_result(ignored);
    state.register_modal_overlay_context_result(ignored_result(false));
    assert_eq!(0, state.action_count);
}

#[test]
fn modal_overlay_hover_is_idempotent_after_the_first_core_event() {
    let mut state = StorybookScreenState::default();
    state.register_modal_overlay_hover();
    let count = state.action_count;
    state.register_modal_overlay_hover();

    assert_eq!(count, state.action_count);
    assert!(state.preview_hovered);
    assert_eq!("modal_overlay_hovered", state.last_event);
}

#[test]
fn modal_and_overlay_register_successful_core_actions() {
    let mut modal = StorybookScreenState::default();
    assert!(modal.register_modal_focus_trap());
    assert!(modal.register_modal_keyboard_escape());
    modal.modal_open = true;
    assert!(modal.register_modal_escape_close());

    let mut overlay = StorybookScreenState::default();
    overlay.register_modal_overlay_backdrop_close();
    overlay.register_modal_overlay_hover();
    overlay.register_modal_overlay_focus();
    overlay.register_modal_overlay_keyboard_escape();
    overlay.register_modal_overlay_context_block();

    assert_eq!(5, overlay.action_count);
    assert_eq!("modal_overlay_context_block", overlay.last_action);
    assert_eq!("interaction=blocked", overlay.state_label);
}

#[test]
fn modal_overlay_keyboard_requires_focus_and_result_state() {
    let mut state = StorybookScreenState::default();
    state.register_modal_overlay_keyboard_escape();
    assert_eq!("modal_overlay_keyboard_ignored", state.last_event);

    let open = handled_result(true, false, false);
    assert!(!state.register_modal_escape_result(open.clone()));
    state.register_modal_overlay_backdrop_result(open.clone());
    state.register_modal_overlay_escape_result(open.clone());
    state.register_modal_overlay_context_result(open);
    state.register_modal_overlay_hover_result(handled_result(false, false, false));
    state.register_modal_overlay_focus_result(handled_result(false, false, false));

    assert_eq!(0, state.action_count);
}

fn ignored_result(open: bool) -> UiActionResult {
    UiActionResult::ignored(
        modal_fixture().state_id().clone(),
        UiInteractionState {
            open,
            ..UiInteractionState::default()
        },
    )
}

fn handled_result(open: bool, hovered: bool, focused: bool) -> UiActionResult {
    let target = modal_fixture().state_id().clone();
    UiActionResult::handled(
        target.clone(),
        &UiAction::modal_escape(target),
        UiInteractionState::default(),
        UiInteractionState {
            open,
            hovered,
            focused,
            ..UiInteractionState::default()
        },
    )
}
