use super::{TextArea, TextAreaAction, TextAreaSelection};

#[test]
fn forward_delete_removes_one_grapheme_or_the_selected_range() {
    let mut area = TextArea::new("forward-delete").value("あ⭐️x");
    let _ = area.apply_text_area_action(TextAreaAction::Select(TextAreaSelection::collapsed(3)));
    let first = area.apply_text_area_action(TextAreaAction::DeleteForward);
    assert!(first.handled);
    assert_eq!(area.state().value, "あx");
    assert_eq!(area.state().selection, TextAreaSelection::collapsed(3));

    let _ = area.apply_text_area_action(TextAreaAction::Select(TextAreaSelection {
        start: 0,
        end: 3,
    }));
    let selected = area.apply_text_area_action(TextAreaAction::DeleteForward);
    assert!(selected.handled);
    assert_eq!(area.state().value, "x");
    assert_eq!(area.state().selection, TextAreaSelection::collapsed(0));
}

#[test]
fn cancelling_without_an_ime_composition_is_ignored() {
    let mut area = TextArea::new("area");
    assert!(!area.cancel_ime_composition().handled);
}
