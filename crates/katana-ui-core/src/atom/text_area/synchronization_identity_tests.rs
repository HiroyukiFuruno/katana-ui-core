use super::{
    TextArea, TextAreaAction, TextAreaCompositionPhase, TextAreaNewlineKey, TextAreaSelection,
    TextAreaSubmitKey, TextAreaTabBehavior,
};

#[test]
fn controlled_identity_sync_changes_only_the_text_area_identity() {
    let value = "\u{65e5}\u{672c}\u{8a9e} \u{2b50}\u{fe0f}";
    let mut area = TextArea::new("editor")
        .stable_state_id("editor.before")
        .value(value);
    let _ = area.apply_text_area_action(TextAreaAction::Select(TextAreaSelection {
        start: 3,
        end: value.len(),
    }));
    let _ = area.apply_text_area_action(TextAreaAction::composition(
        TextAreaCompositionPhase::Update,
        "\u{5165}\u{529b}\u{4e2d} \u{2b50}\u{fe0f}",
        "\u{5165}".len(),
    ));
    let before_state = area.state().clone();
    let before_events = area.events().to_vec();

    assert!(area.synchronize_state_id("editor.after"));
    assert_eq!(area.state_id().as_str(), "editor.after");
    assert_eq!(area.state().value, value);
    assert_eq!(area.state().selection, before_state.selection);
    assert_eq!(area.state().caret, before_state.caret);
    assert!(area.state().composition.is_none());
    assert_eq!(area.events(), before_events);
}

#[test]
fn identity_change_rejects_only_the_previous_composition_commit() {
    let mut area = TextArea::new("editor")
        .stable_state_id("editor.before")
        .value("before");
    let _ = area.apply_text_area_action(TextAreaAction::composition(
        TextAreaCompositionPhase::Update,
        "かな",
        "かな".len(),
    ));

    assert!(area.synchronize_state_id("editor.after"));
    let stale = area.apply_text_area_action(TextAreaAction::ime_commit("入力"));
    assert!(!stale.handled);
    assert_eq!(area.state().value, "before");

    let _ = area.apply_text_area_action(TextAreaAction::composition(
        TextAreaCompositionPhase::Update,
        "新規",
        "新規".len(),
    ));
    let fresh = area.apply_text_area_action(TextAreaAction::ime_commit("新規"));
    assert!(fresh.handled);
    assert_eq!(area.state().value, "before新規");
}

#[test]
fn identity_change_quarantines_continued_composition_until_the_old_commit() {
    let mut area = TextArea::new("editor")
        .stable_state_id("editor.before")
        .value("before");
    let old_composition =
        TextAreaAction::composition(TextAreaCompositionPhase::Update, "旧かな", "旧かな".len());
    assert!(area.apply_text_area_action(old_composition).handled);

    assert!(area.synchronize_state_id("editor.after"));
    let old_update = TextAreaAction::composition(
        TextAreaCompositionPhase::Update,
        "旧かな続",
        "旧かな続".len(),
    );
    assert!(!area.apply_text_area_action(old_update).handled);
    assert!(
        !area
            .apply_text_area_action(TextAreaAction::ime_commit("旧確定"))
            .handled
    );

    let new_composition =
        TextAreaAction::composition(TextAreaCompositionPhase::Update, "新かな", "新かな".len());
    assert!(area.apply_text_area_action(new_composition).handled);
    assert!(
        area.apply_text_area_action(TextAreaAction::ime_commit("新確定"))
            .handled
    );
    assert_eq!(area.state().value, "before新確定");
}

#[test]
fn stale_commit_ends_quarantine_while_input_policy_blocks_mutation() {
    for (readonly, disabled, ime_enabled) in [
        (true, false, true),
        (false, true, true),
        (false, false, false),
    ] {
        let mut area = TextArea::new("editor")
            .stable_state_id("editor.before")
            .value("before");
        assert!(
            area.apply_text_area_action(TextAreaAction::composition(
                TextAreaCompositionPhase::Update,
                "旧かな",
                "旧かな".len(),
            ))
            .handled
        );
        assert!(area.synchronize_state_id("editor.after"));
        assert!(synchronize_test_input_policy(
            &mut area,
            (readonly, disabled, ime_enabled),
        ));

        let stale = area.apply_text_area_action(TextAreaAction::ime_commit("旧確定"));
        assert!(!stale.handled);
        assert!(stale.events.is_empty());
        assert_eq!(area.state().value, "before");

        assert!(synchronize_test_input_policy(
            &mut area,
            (false, false, true)
        ));
        assert!(
            area.apply_text_area_action(TextAreaAction::composition(
                TextAreaCompositionPhase::Update,
                "新かな",
                "新かな".len(),
            ))
            .handled
        );
        assert!(
            area.apply_text_area_action(TextAreaAction::ime_commit("新確定"))
                .handled
        );
        assert_eq!(area.state().value, "before新確定");
    }
}

fn synchronize_test_input_policy(
    area: &mut TextArea,
    (readonly, disabled, ime_enabled): (bool, bool, bool),
) -> bool {
    area.synchronize_input_policy(
        readonly,
        disabled,
        ime_enabled,
        TextAreaSubmitKey::Enter,
        TextAreaNewlineKey::ShiftEnter,
        TextAreaTabBehavior::MoveFocus,
    )
}

#[test]
fn controlled_identity_sync_returns_false_for_the_existing_text_area_identity() {
    let mut area = TextArea::new("editor").stable_state_id("editor.identity");

    assert!(!area.synchronize_state_id("editor.identity"));
    assert_eq!(area.state_id().as_str(), "editor.identity");
    assert!(area.events().is_empty());
}
