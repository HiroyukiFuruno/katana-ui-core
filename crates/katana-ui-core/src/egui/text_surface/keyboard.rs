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

#[cfg(test)]
#[path = "keyboard_boundary_tests.rs"]
mod boundary_tests;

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
#[path = "keyboard/tests.rs"]
mod tests;

#[path = "keyboard/event_action_input.rs"]
mod event_action_input;
#[cfg(test)]
use event_action_input::select_action;
pub(super) use event_action_input::{input_event, normalize_event};
