use super::*;

#[test]
fn policy_accepts_each_typed_atom_action_family() {
    let target = UiStateId::new("atom");
    let cases = [
        (UiNodeKind::Text, UiAction::copy_selection(target.clone())),
        (UiNodeKind::Button, UiAction::button_press(target.clone())),
        (UiNodeKind::Input, UiAction::input_submitted(target.clone())),
        (
            UiNodeKind::Checkbox,
            UiAction::checkbox_checked(target.clone(), true),
        ),
        (
            UiNodeKind::ProgressBar,
            UiAction::progress_changed(target.clone(), true, 50),
        ),
        (
            UiNodeKind::ColorSwatch,
            UiAction::color_drag(
                target.clone(),
                RgbaActionValue::new(1, 2, 3, 255),
                120,
                true,
            ),
        ),
        (UiNodeKind::Badge, UiAction::focus(target.clone())),
        (
            UiNodeKind::LoadingDots,
            UiAction::animation_tick(target.clone(), 1),
        ),
        (
            UiNodeKind::Spinner,
            UiAction::reduced_motion(target.clone(), true),
        ),
        (
            UiNodeKind::SlideControl,
            UiAction::slide_changed(target.clone(), "0.5"),
        ),
    ];

    for (kind, action) in cases {
        assert!(!AtomActionPolicy::blocks(
            kind, &action, false, false, false
        ));
    }
}

#[test]
fn policy_covers_each_button_kind_and_action_family_boundary() {
    let target = UiStateId::new("atom-boundary");
    assert_button_policy(&target);
    assert_input_policy(&target);
    assert_selection_policy(&target);
    assert_specialized_policy(target);
}

pub(super) fn assert_button_policy(target: &UiStateId) {
    for kind in [
        UiNodeKind::Button,
        UiNodeKind::SvgButton,
        UiNodeKind::TextButton,
        UiNodeKind::IconTextButton,
    ] {
        assert!(!AtomActionPolicy::blocks(
            kind,
            &UiAction::hover(target.clone(), true),
            false,
            false,
            false,
        ));
        assert!(AtomActionPolicy::blocks(
            kind,
            &UiAction::button_press(target.clone()),
            false,
            true,
            false,
        ));
    }
}

pub(super) fn assert_input_policy(target: &UiStateId) {
    for action in [
        UiAction::input_value(target.clone(), "value"),
        UiAction::clear_value(target.clone()),
        UiAction::cursor_selection(target.clone(), 1, 0, 1),
        UiAction::copy_selection(target.clone()),
        UiAction::paste_text(target.clone(), "pasted"),
        UiAction::invoke_callback(target.clone(), "clear"),
    ] {
        assert!(!AtomActionPolicy::blocks(
            UiNodeKind::Input,
            &action,
            false,
            false,
            false,
        ));
    }
}

pub(super) fn assert_selection_policy(target: &UiStateId) {
    for kind in [UiNodeKind::Checkbox, UiNodeKind::Radio, UiNodeKind::Toggle] {
        assert!(!AtomActionPolicy::blocks(
            kind,
            &UiAction::press(target.clone()),
            false,
            false,
            false,
        ));
    }
}

pub(super) fn assert_specialized_policy(target: UiStateId) {
    assert!(!AtomActionPolicy::blocks(
        UiNodeKind::ColorSwatch,
        &UiAction::focus(target.clone()),
        false,
        false,
        false,
    ));
    assert!(!AtomActionPolicy::blocks(
        UiNodeKind::Badge,
        &UiAction::copy_selection(target.clone()),
        false,
        false,
        false,
    ));
    assert!(!AtomActionPolicy::blocks(
        UiNodeKind::LoadingDots,
        &UiAction::reduced_motion(target.clone(), true),
        false,
        false,
        false,
    ));
    assert!(!AtomActionPolicy::blocks(
        UiNodeKind::SlideControl,
        &UiAction::dragging(target.clone(), true),
        false,
        false,
        false,
    ));
    assert!(AtomActionPolicy::blocks(
        UiNodeKind::ImageSurface,
        &UiAction::focus(target),
        false,
        false,
        false,
    ));
}
