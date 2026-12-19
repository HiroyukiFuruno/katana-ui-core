use katana_ui_core::atom::{
    TextArea, TextAreaAction, TextAreaCaretMove, TextAreaCompositionPhase,
    TextAreaCompositionState, TextAreaEvent, TextAreaKeyChord, TextAreaNewlineKey, TextAreaOptions,
    TextAreaResizeDelta, TextAreaResizeEvent, TextAreaSelection, TextAreaState, TextAreaSubmitKey,
    TextAreaTabBehavior, TextAreaValidationError, TextAreaWrapPolicy,
};

use katana_ui_core::render_model::UiStateId;

#[test]
fn legacy_text_area_action_and_event_consumers_remain_exhaustive() {
    let composition = TextAreaCompositionState::new(TextAreaCompositionPhase::Start, "に", 3);
    let actions = vec![
        TextAreaAction::Type("日本語".to_string()),
        TextAreaAction::Submit,
        TextAreaAction::InsertNewline,
        TextAreaAction::Clear,
        TextAreaAction::MoveCaret(TextAreaCaretMove::PreviousGrapheme),
        TextAreaAction::MoveCaret(TextAreaCaretMove::NextGrapheme),
        TextAreaAction::MoveCaret(TextAreaCaretMove::Start),
        TextAreaAction::MoveCaret(TextAreaCaretMove::End),
        TextAreaAction::MoveCaret(TextAreaCaretMove::To(3)),
        TextAreaAction::Select(TextAreaSelection { start: 0, end: 3 }),
        TextAreaAction::ImeComposition(composition.clone()),
        TextAreaAction::ImeCommit("⭐️".to_string()),
        TextAreaAction::DeleteBackward,
        TextAreaAction::Resize(TextAreaResizeDelta::new(8, 4)),
    ];
    let events = vec![
        TextAreaEvent::KeyInput(TextAreaKeyChord::enter()),
        TextAreaEvent::TextInput("日本語".to_string()),
        TextAreaEvent::ImeComposition(composition),
        TextAreaEvent::ImeCommit("⭐️".to_string()),
        TextAreaEvent::EmojiInput { grapheme_count: 1 },
        TextAreaEvent::Submit("submitted".to_string()),
        TextAreaEvent::Change("changed".to_string()),
        TextAreaEvent::Focus,
        TextAreaEvent::Blur,
        TextAreaEvent::Resize(TextAreaResizeEvent {
            rows: 3,
            internal_scroll: true,
            width_delta: 8,
            height_delta: 4,
        }),
        TextAreaEvent::InsertNewline,
        TextAreaEvent::FocusMove,
    ];

    assert_eq!(
        vec![
            "type",
            "submit",
            "newline",
            "clear",
            "move",
            "move",
            "move",
            "move",
            "move",
            "select",
            "composition",
            "commit",
            "delete",
            "resize",
        ],
        actions
            .into_iter()
            .map(legacy_action_name)
            .collect::<Vec<_>>(),
    );
    assert_eq!(
        vec![
            "key",
            "text",
            "composition",
            "commit",
            "emoji",
            "submit",
            "change",
            "focus",
            "blur",
            "resize",
            "newline",
            "focus-move",
        ],
        events
            .into_iter()
            .map(legacy_event_name)
            .collect::<Vec<_>>(),
    );
    assert_eq!(
        "conflict",
        legacy_validation_error_name(TextAreaValidationError::ConflictingKeyBindings)
    );
}

#[path = "text_area_compatibility_contract/legacy_name.rs"]
mod legacy_name;
use legacy_name::{legacy_action_name, legacy_event_name, legacy_validation_error_name};
