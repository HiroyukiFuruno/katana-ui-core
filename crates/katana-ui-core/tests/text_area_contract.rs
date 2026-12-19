use katana_ui_core::atom::{
    TextArea, TextAreaAction, TextAreaCaretMove, TextAreaCompositionPhase, TextAreaEvent,
    TextAreaKey, TextAreaKeyChord, TextAreaNewlineKey, TextAreaSelection, TextAreaSubmitKey,
    TextAreaTabBehavior, TextAreaValidationError, TextAreaWrapPolicy,
};

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::render_model::{
    UiCommonProps, UiNode, UiNodeKind, UiSlotPlacement, UiVisualRole,
};

use std::error::Error;

use unicode_segmentation::UnicodeSegmentation;

#[test]
fn text_area_component_action_replaces_selected_graphemes_on_paste() {
    let mut text_area = TextArea::new("Composer").value("a日本語z");
    let target = text_area.state_id().clone();

    assert!(
        text_area
            .apply_action(&UiAction::cursor_selection(target.clone(), 4, 1, 4))
            .handled
    );
    let pasted = text_area.apply_action(&UiAction::paste_text(target, "KUC"));

    assert!(pasted.handled);
    assert_eq!("aKUCz", text_area.state().value);
    assert_eq!(4, text_area.state().caret);
    assert_eq!(TextAreaSelection::collapsed(4), text_area.state().selection);
}

#[path = "text_area_contract/area_text_options.rs"]
mod area_text_options;

#[path = "text_area_contract/ime_grapheme_count.rs"]
mod ime_grapheme_count;

#[path = "text_area_contract/inserts_newline_emoji.rs"]
mod inserts_newline_emoji;
