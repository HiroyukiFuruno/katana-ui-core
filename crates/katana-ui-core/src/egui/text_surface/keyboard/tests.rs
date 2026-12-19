use super::*;

use crate::atom::{TextArea, TextAreaEvent};

use crate::render_model::{UiRect, UiTextSpan};

use crate::text_surface::{TextSurfaceGraphemeBox, TextSurfaceProps, TextSurfaceViewport};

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

#[path = "tests/events_input_ignored.rs"]
mod events_input_ignored;
use events_input_ignored::{fixture, key};
