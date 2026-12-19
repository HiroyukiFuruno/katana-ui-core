use super::*;

use crate::interaction::RgbaActionValue;

use crate::render_model::UiStateId;

#[test]
fn loading_readonly_disabled_and_wrong_kind_are_blocked() {
    let target = UiStateId::new("atom");
    assert!(AtomActionPolicy::blocks(
        UiNodeKind::TextButton,
        &UiAction::button_press(target.clone()),
        false,
        true,
        false,
    ));
    assert!(AtomActionPolicy::blocks(
        UiNodeKind::Input,
        &UiAction::paste_text(target.clone(), "blocked"),
        false,
        false,
        true,
    ));
    assert!(AtomActionPolicy::blocks(
        UiNodeKind::Input,
        &UiAction::focus(target.clone()),
        true,
        false,
        false,
    ));
    assert!(AtomActionPolicy::blocks(
        UiNodeKind::Text,
        &UiAction::focus(target),
        false,
        false,
        false,
    ));
}

#[test]
fn typed_action_helpers_reject_unrelated_action_families() {
    let target = UiStateId::new("atom-rejection");
    let unrelated = UiAction::animation_tick(target, 1);

    assert!(!AtomActionPolicy::is_button_like(UiNodeKind::Text));
    assert!(!AtomActionPolicy::is_button_action(&unrelated));
    assert!(!AtomActionPolicy::is_input_action(&unrelated));
    assert!(!AtomActionPolicy::is_selection_action(&unrelated));
    assert!(!AtomActionPolicy::is_progress_action(&unrelated));
    assert!(!AtomActionPolicy::is_color_action(&unrelated));
    assert!(!AtomActionPolicy::is_passive_status_action(&unrelated));
    assert!(!AtomActionPolicy::is_loading_action(&UiAction::focus(
        UiStateId::new("loading")
    )));
    assert!(!AtomActionPolicy::is_slide_action(&unrelated));
}

#[path = "tests/policy_assert_action.rs"]
mod policy_assert_action;
