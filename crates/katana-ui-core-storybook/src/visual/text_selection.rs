use super::layout_metrics::LayoutRect;

use katana_ui_core::render_model::UiRect;

use katana_ui_core::text_selection::{
    UiTextGlyphBox, UiTextLineBox, UiTextSelectionModel, UiTextSelectionRange,
};

use unicode_segmentation::UnicodeSegmentation;

pub use super::text_selection_types::SelectableTextRun;

pub(in crate::visual) use super::text_selection_types::TextSelection;

#[must_use]
pub(in crate::visual) fn copy_payload_for_selection(
    runs: &[SelectableTextRun],
    selection: TextSelection,
) -> String {
    runs.iter()
        .filter_map(|run| selected_text_for_run(run, selection))
        .collect::<Vec<_>>()
        .join("\n")
}

fn core_selection_for_run(
    run: &SelectableTextRun,
    selection: TextSelection,
) -> Option<UiTextSelectionRange> {
    let (anchor, focus) = ordered_selection_points(selection);
    if focus.1 < run.y() || anchor.1 > run.bottom() {
        return None;
    }
    let anchor_on_run = point_y_is_inside_run(anchor.1, run);
    let focus_on_run = point_y_is_inside_run(focus.1, run);
    let (start, end) = match (anchor_on_run, focus_on_run) {
        (true, true) => (anchor, focus),
        (true, false) => (anchor, (run.right(), anchor.1)),
        (false, true) => ((run.x(), focus.1), focus),
        (false, false) => ((run.x(), run.y()), (run.right(), run.y())),
    };
    let selection = run.model.drag_range(
        (start.0 as i32, start.1 as i32),
        (end.0 as i32, end.1 as i32),
    );
    (!selection.is_collapsed()).then_some(selection)
}

fn ordered_selection_points(selection: TextSelection) -> ((usize, usize), (usize, usize)) {
    let start = selection.start();
    let end = selection.end();
    if start.1 < end.1 || (start.1 == end.1 && start.0 <= end.0) {
        (start, end)
    } else {
        (end, start)
    }
}

fn point_y_is_inside_run(y: usize, run: &SelectableTextRun) -> bool {
    y >= run.y() && y <= run.bottom()
}

fn ui_rect_to_layout(rect: &UiRect) -> LayoutRect {
    LayoutRect::new(
        rect.x.max(0) as usize,
        rect.y.max(0) as usize,
        rect.width as usize,
        rect.height as usize,
    )
}

#[cfg(test)]
#[path = "text_selection/tests.rs"]
mod tests;

#[path = "text_selection/text_run_selected.rs"]
mod text_run_selected;
use text_run_selected::selected_text_for_run;
pub(in crate::visual) use text_run_selected::selected_text_run_rects;
