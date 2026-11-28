use crate::text_selection::UiTextSelectionRange;
use crate::text_surface::TextSurfaceLayout;

pub(super) fn target_grapheme(
    layout: &TextSurfaceLayout,
    selection: UiTextSelectionRange,
    key: egui::Key,
) -> usize {
    if !selection.is_collapsed() {
        match key {
            egui::Key::ArrowLeft => return selection.ordered().start,
            egui::Key::ArrowRight => return selection.ordered().end,
            _ => {}
        }
    }
    let caret = selection.caret_position();
    let current_rect = layout.caret_rect(UiTextSelectionRange::caret(caret));
    let row_y = current_rect
        .y
        .saturating_add_unsigned(current_rect.height / 2);
    match key {
        egui::Key::ArrowLeft => caret.saturating_sub(1),
        egui::Key::ArrowRight => caret.saturating_add(1).min(layout.graphemes.len()),
        egui::Key::Home => layout
            .hit_test(layout.content_bounds.x, row_y)
            .caret_position(),
        egui::Key::End => layout
            .hit_test(
                layout
                    .content_bounds
                    .x
                    .saturating_add(layout.content_bounds.width as i32),
                row_y,
            )
            .caret_position(),
        egui::Key::ArrowUp => vertical_target_grapheme(layout, caret, current_rect, false),
        egui::Key::ArrowDown => vertical_target_grapheme(layout, caret, current_rect, true),
        _ => caret,
    }
}

pub(super) fn vertical_target_grapheme(
    layout: &TextSurfaceLayout,
    caret: usize,
    current_rect: crate::render_model::UiRect,
    down: bool,
) -> usize {
    let Some(current_index) = layout.lines.iter().position(|line| {
        current_rect.y >= line.bounds.y
            && current_rect.y < line.bounds.y.saturating_add_unsigned(line.bounds.height)
    }) else {
        return caret;
    };
    let target_index = if down {
        current_index
            .saturating_add(1)
            .min(layout.lines.len().saturating_sub(1))
    } else {
        current_index.saturating_sub(1)
    };
    let target_line = &layout.lines[target_index];
    let target_y = target_line
        .bounds
        .y
        .saturating_add_unsigned(target_line.bounds.height / 2);
    layout.hit_test(current_rect.x, target_y).caret_position()
}
