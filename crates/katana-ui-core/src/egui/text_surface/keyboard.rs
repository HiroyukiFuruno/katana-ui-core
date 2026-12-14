use crate::atom::{
    TextAreaAction, TextAreaCompositionPhase, TextAreaKey, TextAreaKeyChord, TextAreaSelection,
};
use crate::text_selection::UiTextSelectionRange;
use crate::text_surface::{
    TextSurface, TextSurfaceAction, TextSurfaceClipboardOperation, TextSurfaceEvent,
    TextSurfaceHistoryOperation, TextSurfaceLayout,
};

mod control;
mod navigation;
use navigation::{target_grapheme, vertical_target_grapheme};

pub(super) fn normalize_event(event: egui::Event) -> egui::Event {
    control::normalize_event(event, cfg!(target_os = "macos"))
}

#[cfg(test)]
#[path = "keyboard_boundary_tests.rs"]
mod boundary_tests;

pub(super) fn input_event(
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

fn preferred_column_for_event(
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

fn is_vertical_key(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Key {
            key: egui::Key::ArrowUp | egui::Key::ArrowDown,
            pressed: true,
            ..
        }
    )
}

fn action_for_event(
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

fn apply_input_action(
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

fn key_action(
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

fn select_action(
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

fn navigation_target(
    surface: &TextSurface,
    layout: &TextSurfaceLayout,
    current: UiTextSelectionRange,
    selection: UiTextSelectionRange,
    key: egui::Key,
    modifiers: egui::Modifiers,
) -> usize {
    if command_navigation(modifiers) && matches!(key, egui::Key::ArrowUp | egui::Key::ArrowDown) {
        return if key == egui::Key::ArrowUp {
            0
        } else {
            layout.graphemes.len()
        };
    }
    if command_navigation(modifiers) && matches!(key, egui::Key::ArrowLeft | egui::Key::ArrowRight)
    {
        return command_horizontal_target(layout, selection, key);
    }
    if word_navigation(modifiers) && matches!(key, egui::Key::ArrowLeft | egui::Key::ArrowRight) {
        return word_target_grapheme(
            layout,
            selection.caret_position(),
            key == egui::Key::ArrowRight,
        );
    }
    if matches!(key, egui::Key::ArrowUp | egui::Key::ArrowDown) {
        return vertical_navigation_target(surface, layout, current, selection, key);
    }
    target_grapheme(layout, selection, key)
}

fn command_horizontal_target(
    layout: &TextSurfaceLayout,
    selection: UiTextSelectionRange,
    key: egui::Key,
) -> usize {
    let caret_rect = layout.caret_rect(UiTextSelectionRange::caret(selection.caret_position()));
    let x = if key == egui::Key::ArrowLeft {
        layout.content_bounds.x
    } else {
        layout
            .content_bounds
            .x
            .saturating_add(layout.content_bounds.width as i32)
    };
    /* WHY: 隣接行と共有する上端ではなく行の中央を使い、前行の末端を選ぶ境界誤判定を避ける。 */
    let y = caret_rect.y.saturating_add((caret_rect.height / 2) as i32);
    layout.hit_test(x, y).caret_position()
}

fn vertical_navigation_target(
    surface: &TextSurface,
    layout: &TextSurfaceLayout,
    current: UiTextSelectionRange,
    selection: UiTextSelectionRange,
    key: egui::Key,
) -> usize {
    let mut caret_rect = layout.caret_rect(current);
    if let Some(column) = surface.preferred_column() {
        caret_rect.x = layout.content_bounds.x.saturating_add(column);
    }
    vertical_target_grapheme(
        layout,
        selection.caret_position(),
        caret_rect,
        key == egui::Key::ArrowDown,
    )
}

fn word_navigation(modifiers: egui::Modifiers) -> bool {
    modifiers.alt || (modifiers.ctrl && !modifiers.mac_cmd)
}

fn command_navigation(modifiers: egui::Modifiers) -> bool {
    modifiers.mac_cmd || (modifiers.command && !modifiers.ctrl)
}

fn word_target_grapheme(layout: &TextSurfaceLayout, caret: usize, forward: bool) -> usize {
    let boundaries =
        unicode_segmentation::UnicodeSegmentation::split_word_bound_indices(layout.text())
            .filter_map(|(byte_offset, segment)| {
                segment
                    .chars()
                    .any(char::is_alphanumeric)
                    .then_some(byte_offset)
            })
            .chain(std::iter::once(layout.text().len()))
            .collect::<Vec<_>>();
    let byte_offset = layout
        .byte_offsets_for_grapheme_range(UiTextSelectionRange::caret(caret))
        .0;
    let target_offset = if forward {
        boundaries
            .into_iter()
            .find(|boundary| *boundary > byte_offset)
            .unwrap_or(layout.text().len())
    } else {
        boundaries
            .into_iter()
            .take_while(|boundary| *boundary < byte_offset)
            .last()
            .unwrap_or(0)
    };
    layout
        .grapheme_range_for_byte_offsets(target_offset, target_offset)
        .caret_position()
}

fn select_all_action(layout: &TextSurfaceLayout) -> TextSurfaceAction {
    let (start, end) = layout
        .byte_offsets_for_grapheme_range(UiTextSelectionRange::new(0, layout.graphemes.len()));
    TextSurfaceAction::TextArea(TextAreaAction::Select(TextAreaSelection { start, end }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atom::{TextArea, TextAreaEvent};
    use crate::render_model::{UiRect, UiTextSpan};
    use crate::text_surface::{TextSurfaceGraphemeBox, TextSurfaceProps, TextSurfaceViewport};

    fn fixture() -> (TextSurface, TextSurfaceLayout) {
        let text = "ab\ncd";
        let surface = TextSurface::new(TextSurfaceProps::new(
            TextArea::new("keyboard-fixture")
                .value(text)
                .ime_enabled(true),
            vec![UiTextSpan::plain(text)],
            TextSurfaceViewport::new(0, 0, 80, 40),
        ));
        let layout = TextSurfaceLayout::from_grapheme_boxes(
            "keyboard-layout",
            UiRect::new(0, 0, 40, 40),
            text,
            vec![
                TextSurfaceGraphemeBox {
                    grapheme_index: 0,
                    byte_start: 0,
                    byte_end: 1,
                    bounds: UiRect::new(0, 0, 10, 20),
                },
                TextSurfaceGraphemeBox {
                    grapheme_index: 1,
                    byte_start: 1,
                    byte_end: 2,
                    bounds: UiRect::new(10, 0, 10, 20),
                },
                TextSurfaceGraphemeBox {
                    grapheme_index: 2,
                    byte_start: 2,
                    byte_end: 3,
                    bounds: UiRect::new(20, 0, 10, 20),
                },
                TextSurfaceGraphemeBox {
                    grapheme_index: 3,
                    byte_start: 3,
                    byte_end: 4,
                    bounds: UiRect::new(0, 20, 10, 20),
                },
                TextSurfaceGraphemeBox {
                    grapheme_index: 4,
                    byte_start: 4,
                    byte_end: 5,
                    bounds: UiRect::new(10, 20, 10, 20),
                },
            ],
        );
        (surface, layout)
    }

    fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    #[test]
    fn input_events_cover_clipboard_ime_text_history_and_ignored_boundaries() {
        let (mut surface, layout) = fixture();
        let emitted = collected_input_events(&mut surface, &layout);
        assert_ignored_input_events(&mut surface, &layout);
        assert!(
            emitted
                .iter()
                .any(|event| matches!(event, TextSurfaceEvent::TextArea(TextAreaEvent::Change(_))))
        );
    }

    fn collected_input_events(
        surface: &mut TextSurface,
        layout: &TextSurfaceLayout,
    ) -> Vec<TextSurfaceEvent> {
        [
            egui::Event::Copy,
            egui::Event::Cut,
            egui::Event::Paste("x".to_string()),
            egui::Event::Text("x".to_string()),
            egui::Event::Ime(egui::ImeEvent::Preedit {
                text: "かな".to_string(),
                active_range_chars: None,
            }),
            egui::Event::Ime(egui::ImeEvent::Preedit {
                text: String::new(),
                active_range_chars: None,
            }),
            egui::Event::Ime(egui::ImeEvent::Commit("確定".to_string())),
            key(
                egui::Key::A,
                egui::Modifiers {
                    command: true,
                    ..egui::Modifiers::default()
                },
            ),
            key(
                egui::Key::Z,
                egui::Modifiers {
                    command: true,
                    ..egui::Modifiers::default()
                },
            ),
            key(
                egui::Key::Z,
                egui::Modifiers {
                    command: true,
                    shift: true,
                    ..egui::Modifiers::default()
                },
            ),
            key(egui::Key::Delete, egui::Modifiers::default()),
            key(egui::Key::Enter, egui::Modifiers::default()),
            key(egui::Key::Tab, egui::Modifiers::default()),
        ]
        .into_iter()
        .flat_map(|event| input_event(surface, layout, event))
        .collect()
    }

    fn assert_ignored_input_events(surface: &mut TextSurface, layout: &TextSurfaceLayout) {
        assert!(input_event(surface, layout, egui::Event::Text("\n".to_string())).is_empty());
        assert!(
            input_event(
                surface,
                layout,
                egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: false,
                    repeat: false,
                    modifiers: egui::Modifiers::default(),
                }
            )
            .is_empty()
        );
        assert!(
            input_event(
                surface,
                layout,
                key(egui::Key::Escape, egui::Modifiers::default())
            )
            .is_empty()
        );
    }

    #[test]
    fn left_arrow_collapses_reversed_selection_to_its_start() {
        let (_, layout) = fixture();
        let selection = UiTextSelectionRange::new(3, 1);
        assert_eq!(target_grapheme(&layout, selection, egui::Key::ArrowLeft), 1);
    }

    #[test]
    fn directional_targets_cover_horizontal_vertical_line_edges_and_fallback() {
        let (mut surface, layout) = fixture();
        let selection = UiTextSelectionRange::caret(1);
        for navigation_key in [
            egui::Key::ArrowLeft,
            egui::Key::ArrowRight,
            egui::Key::Home,
            egui::Key::End,
            egui::Key::ArrowUp,
            egui::Key::ArrowDown,
            egui::Key::Escape,
        ] {
            let target = target_grapheme(&layout, selection, navigation_key);
            assert!(target <= layout.graphemes.len());
            if navigation_key != egui::Key::Escape {
                let _ = input_event(
                    &mut surface,
                    &layout,
                    key(navigation_key, egui::Modifiers::default()),
                );
            }
        }
        let _ = input_event(
            &mut surface,
            &layout,
            key(
                egui::Key::ArrowLeft,
                egui::Modifiers {
                    shift: true,
                    ..egui::Modifiers::default()
                },
            ),
        );

        let empty = TextSurfaceLayout::from_grapheme_boxes(
            "empty-keyboard-layout",
            UiRect::new(0, 0, 1, 1),
            "",
            Vec::new(),
        );
        assert_eq!(
            0,
            vertical_target_grapheme(&empty, 0, UiRect::new(0, 0, 1, 1), true)
        );
    }

    #[test]
    fn modified_arrows_preserve_selection_anchor_at_word_line_and_document_boundaries() {
        let (surface, layout) = fixture();
        let words = TextSurfaceLayout::from_grapheme_boxes(
            "word-boundaries",
            UiRect::new(0, 0, 160, 20),
            "alpha beta gamma",
            (0..16)
                .map(|index| TextSurfaceGraphemeBox {
                    grapheme_index: index,
                    byte_start: index,
                    byte_end: index + 1,
                    bounds: UiRect::new(index as i32 * 10, 0, 10, 20),
                })
                .collect(),
        );
        assert_eq!(word_target_grapheme(&words, 8, false), 6);
        assert_eq!(word_target_grapheme(&words, 8, true), 11);
        assert_command_left(&surface, &layout);
        assert_document_end(&surface, &layout);
    }

    fn assert_command_left(surface: &TextSurface, layout: &TextSurfaceLayout) {
        let command_left = select_action(
            surface,
            layout,
            egui::Key::ArrowLeft,
            egui::Modifiers {
                command: true,
                shift: true,
                ..egui::Modifiers::NONE
            },
        );
        assert_eq!(
            command_left,
            TextSurfaceAction::TextArea(TextAreaAction::Select(TextAreaSelection {
                start: 5,
                end: 3
            }))
        );
    }

    fn assert_document_end(surface: &TextSurface, layout: &TextSurfaceLayout) {
        let document_end = select_action(
            surface,
            layout,
            egui::Key::ArrowDown,
            egui::Modifiers {
                command: true,
                ..egui::Modifiers::NONE
            },
        );
        assert!(matches!(
            document_end,
            TextSurfaceAction::TextArea(TextAreaAction::Select(TextAreaSelection {
                start: 5,
                end: 5
            }))
        ));
    }
}
