use super::{
    TextAreaAction, TextAreaCompositionPhase, TextAreaKey, TextAreaKeyChord, TextAreaSelection,
    TextSurface, TextSurfaceAction, TextSurfaceClipboardOperation, TextSurfaceEvent,
    TextSurfaceHistoryOperation, TextSurfaceLayout, UiTextSelectionRange, control, is_vertical_key,
    navigation_target, select_all_action,
};

pub(in super::super) fn normalize_event(event: egui::Event) -> egui::Event {
    control::normalize_event(event, cfg!(target_os = "macos"))
}

pub(in super::super) fn input_event(
    surface: &mut TextSurface,
    layout: &TextSurfaceLayout,
    event: egui::Event,
) -> Vec<TextSurfaceEvent> {
    let preferred_column = preferred_column_for_event(surface, layout, &event);
    if preferred_column.is_some() {
        surface.set_preferred_column(preferred_column);
    }
    let Some(action) = action_for_event(surface, layout, event) else {
        return Vec::new();
    };
    apply_input_action(surface, action, preferred_column)
}

pub(super) fn preferred_column_for_event(
    surface: &TextSurface,
    layout: &TextSurfaceLayout,
    event: &egui::Event,
) -> Option<i32> {
    is_vertical_key(event).then(|| {
        surface.preferred_column().unwrap_or_else(|| {
            let selection = layout.grapheme_range_for_byte_offsets(
                surface.state().text_area.selection.start,
                surface.state().text_area.selection.end,
            );
            layout
                .caret_rect(selection)
                .x
                .saturating_sub(layout.content_bounds.x)
        })
    })
}

pub(super) fn action_for_event(
    surface: &TextSurface,
    layout: &TextSurfaceLayout,
    event: egui::Event,
) -> Option<TextSurfaceAction> {
    Some(match event {
        egui::Event::Copy => {
            TextSurfaceAction::ClipboardRequest(TextSurfaceClipboardOperation::Copy)
        }
        egui::Event::Cut => TextSurfaceAction::ClipboardRequest(TextSurfaceClipboardOperation::Cut),
        egui::Event::Paste(_) => {
            TextSurfaceAction::ClipboardRequest(TextSurfaceClipboardOperation::Paste)
        }
        egui::Event::Text(text) if text != "\n" && text != "\r" => {
            TextSurfaceAction::TextArea(TextAreaAction::Type(text))
        }
        egui::Event::Ime(egui::ImeEvent::Preedit { text, .. }) if text.is_empty() => {
            TextSurfaceAction::CancelComposition
        }
        egui::Event::Ime(egui::ImeEvent::Preedit { text, .. }) => TextSurfaceAction::TextArea(
            TextAreaAction::composition(TextAreaCompositionPhase::Update, &text, text.len()),
        ),
        egui::Event::Ime(egui::ImeEvent::Commit(text)) => {
            TextSurfaceAction::TextArea(TextAreaAction::ime_commit(text))
        }
        egui::Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } => key_action(surface, layout, key, modifiers)?,
        _ => return None,
    })
}

pub(super) fn apply_input_action(
    surface: &mut TextSurface,
    action: TextSurfaceAction,
    preferred_column: Option<i32>,
) -> Vec<TextSurfaceEvent> {
    let outcome = surface.apply_action(action);
    if outcome.handled {
        surface.set_preferred_column(preferred_column);
    }
    outcome.events
}

pub(super) fn key_action(
    surface: &TextSurface,
    layout: &TextSurfaceLayout,
    key: egui::Key,
    modifiers: egui::Modifiers,
) -> Option<TextSurfaceAction> {
    match key {
        egui::Key::ArrowLeft
        | egui::Key::ArrowRight
        | egui::Key::ArrowUp
        | egui::Key::ArrowDown
        | egui::Key::Home
        | egui::Key::End => Some(select_action(surface, layout, key, modifiers)),
        egui::Key::A if modifiers.command => Some(select_all_action(layout)),
        egui::Key::Z if modifiers.command && modifiers.shift => Some(
            TextSurfaceAction::HistoryRequest(TextSurfaceHistoryOperation::Redo),
        ),
        egui::Key::Z if modifiers.command => Some(TextSurfaceAction::HistoryRequest(
            TextSurfaceHistoryOperation::Undo,
        )),
        egui::Key::Backspace => Some(TextSurfaceAction::TextArea(TextAreaAction::DeleteBackward)),
        egui::Key::Delete => Some(TextSurfaceAction::TextArea(TextAreaAction::DeleteForward)),
        egui::Key::Enter | egui::Key::Tab => Some(TextSurfaceAction::Key(TextAreaKeyChord {
            key: if key == egui::Key::Enter {
                TextAreaKey::Enter
            } else {
                TextAreaKey::Tab
            },
            shift: modifiers.shift,
            primary_modifier: modifiers.command,
        })),
        _ => None,
    }
}

pub(super) fn select_action(
    surface: &TextSurface,
    layout: &TextSurfaceLayout,
    key: egui::Key,
    modifiers: egui::Modifiers,
) -> TextSurfaceAction {
    let extend_selection = modifiers.shift;
    let current = layout.grapheme_range_for_byte_offsets(
        surface.state().text_area.selection.start,
        surface.state().text_area.selection.end,
    );
    let navigation_selection = if extend_selection {
        UiTextSelectionRange::caret(current.caret_position())
    } else {
        current
    };
    let target = navigation_target(
        surface,
        layout,
        current,
        navigation_selection,
        key,
        modifiers,
    );
    let range = if extend_selection {
        UiTextSelectionRange::new(current.anchor, target)
    } else {
        UiTextSelectionRange::caret(target)
    };
    let (start, end) = layout.byte_offsets_for_grapheme_range(range);
    TextSurfaceAction::TextArea(TextAreaAction::Select(TextAreaSelection { start, end }))
}
