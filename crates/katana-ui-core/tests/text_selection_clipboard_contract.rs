use katana_ui_core::atom::{Input, Text, TextArea};

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::render_model::{UiRect, UiStateId};

use katana_ui_core::text_selection::{
    UiTextGlyphBox, UiTextLineBox, UiTextSelectionModel, UiTextSelectionRange,
};

#[test]
fn input_and_text_area_paste_replace_selection_but_readonly_and_disabled_block_mutation() {
    let input_id = UiStateId::from("input.pasteable");
    let mut input = Input::new("Input")
        .stable_state_id(input_id.clone())
        .value("abcdef");
    input.apply_action(&UiAction::cursor_selection(input_id.clone(), 4, 1, 4));

    let pasted = input.apply_action(&UiAction::paste_text(input_id.clone(), "ZZ"));
    assert!(pasted.handled);
    assert_eq!("aZZef", pasted.after.value);
    assert_eq!(3, pasted.after.cursor);
    assert_eq!(3, pasted.after.selection_start);
    assert_eq!(3, pasted.after.selection_end);

    let readonly = Input::new("Readonly")
        .stable_state_id(UiStateId::from("input.readonly"))
        .value("abcdef")
        .readonly(true);
    let mut readonly = readonly;
    let readonly_paste = readonly.apply_action(&UiAction::paste_text(
        UiStateId::from("input.readonly"),
        "ZZ",
    ));
    assert!(!readonly_paste.handled);

    let disabled_id = UiStateId::from("textarea.disabled");
    let mut text_area = TextArea::new("Disabled")
        .stable_state_id(disabled_id)
        .value("abcdef")
        .disabled(true);
    let disabled_paste = text_area.apply_action(&UiAction::paste_text(
        UiStateId::from("textarea.disabled"),
        "ZZ",
    ));
    assert!(!disabled_paste.handled);
}

#[path = "text_selection_clipboard_contract/selection_caret_text.rs"]
mod selection_caret_text;
