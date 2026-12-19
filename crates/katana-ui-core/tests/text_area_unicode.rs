use katana_ui_core::atom::{TextArea, TextAreaAction, TextAreaSelection};
use katana_ui_core::component::ComponentAction;
use katana_ui_core::interaction::UiAction;

#[test]
fn paste_after_native_selection_replaces_only_selected_bytes() {
    let mut area = TextArea::new("Editor").value("あいう");
    let target = area.state_id().clone();
    let selection = TextAreaSelection { start: 3, end: 0 };
    let _ = area.apply_text_area_action(TextAreaAction::Select(selection));
    assert!(
        area.apply_action(&UiAction::paste_text(target, "星"))
            .handled
    );
    assert_eq!(area.state().value, "星いう");
    assert_eq!(area.state().selection, TextAreaSelection::collapsed(3));
    let _ = area.apply_text_area_action(TextAreaAction::Type("!".into()));
    assert_eq!(area.state().value, "星!いう");
}

#[test]
fn component_selection_and_native_typing_agree_across_lines() {
    let mut area = TextArea::new("Editor").value("あ\n👩‍💻い");
    let target = area.state_id().clone();
    let select = UiAction::cursor_selection(target.clone(), 3, 2, 3);
    assert!(area.apply_action(&select).handled);
    let _ = area.apply_text_area_action(TextAreaAction::Type("星".into()));
    assert_eq!(area.state().value, "あ\n星い");
    assert!(
        area.apply_action(&UiAction::paste_text(target, "!"))
            .handled
    );
    assert_eq!(area.state().value, "あ\n星!い");
}

#[test]
fn deletion_keeps_flags_and_combining_kana_whole() {
    for unit in ["🇯🇵", "か\u{3099}", "\r\n"] {
        let mut area = TextArea::new("Editor").value(format!("a{unit}"));
        let _ = area.apply_text_area_action(TextAreaAction::DeleteBackward);
        assert_eq!(area.state().value, "a");
        let mut area = TextArea::new("Editor").value(format!("{unit}b"));
        area.synchronize_selection(TextAreaSelection::collapsed(0));
        let _ = area.apply_text_area_action(TextAreaAction::DeleteForward);
        assert_eq!(area.state().value, "b");
    }
}

#[test]
fn native_selection_reestablishes_an_ime_range_after_invalid_offsets() {
    use katana_ui_core::atom::TextAreaCompositionPhase;
    let mut area = TextArea::new("Editor").value("あ");
    let select = UiAction::cursor_selection(area.state_id().clone(), 2, 0, 2);
    assert!(area.apply_action(&select).handled);
    let update = || TextAreaAction::composition(TextAreaCompositionPhase::Update, "X", 1);
    assert!(area.apply_text_area_action(update()).handled);
    assert!(area.state().composition.is_none());
    area.synchronize_selection(TextAreaSelection::collapsed(3));
    assert!(area.apply_text_area_action(update()).handled);
    assert!(area.state().composition.is_some());
}

#[test]
fn composition_accepts_grapheme_positions_even_inside_utf8_byte_sequences() {
    use katana_ui_core::atom::TextAreaCompositionPhase;
    for unit in ["あ", "👩‍💻", "か\u{3099}"] {
        for start in [0, 1] {
            let mut area = TextArea::new("Editor").value(unit);
            let select = UiAction::cursor_selection(area.state_id().clone(), 1, start, 1);
            assert!(area.apply_action(&select).handled);
            assert_eq!(area.state().caret, unit.len());
            let update = TextAreaAction::composition(TextAreaCompositionPhase::Update, "X", 1);
            let result = area.apply_text_area_action(update);
            assert!(result.handled && !result.events.is_empty());
            assert!(area.state().composition.is_some());
            assert_eq!(area.state().value, unit);
        }
    }
}

#[test]
fn boundary_actions_preserve_value_and_reject_an_unrelated_target() {
    let mut area = TextArea::new("Editor").value("星");
    let unrelated = TextArea::new("Different");
    let wrong = UiAction::set_value(unrelated.state_id().clone(), "other");
    assert!(!area.apply_action(&wrong).handled);
    assert_eq!(area.state().value, "星");
    let update = UiAction::set_value(area.state_id().clone(), "星空");
    assert!(area.apply_action(&update).handled);
    area.synchronize_selection(TextAreaSelection::collapsed("星空".len()));
    let end = area.apply_text_area_action(TextAreaAction::DeleteForward);
    assert!(!end.handled);
    assert_eq!(area.state().value, "星空");
}
