use super::layout_metrics::LayoutRect;
use katana_ui_core::render_model::UiRect;
use katana_ui_core::text_selection::UiTextSelectionRange;
use unicode_segmentation::UnicodeSegmentation;

pub use super::text_selection_types::SelectableTextRun;
pub(in crate::raster_host) use super::text_selection_types::TextSelection;

impl TextSelection {
    #[must_use]
    pub(in crate::raster_host) const fn drag(start: (usize, usize), end: (usize, usize)) -> Self {
        Self { start, end }
    }

    #[must_use]
    pub(in crate::raster_host) const fn start(self) -> (usize, usize) {
        self.start
    }

    pub(in crate::raster_host) const fn end(self) -> (usize, usize) {
        self.end
    }
}

#[must_use]
pub(in crate::raster_host) fn copy_payload_for_selection(
    runs: &[SelectableTextRun],
    selection: TextSelection,
) -> String {
    let mut payload = String::new();
    let mut previous_logical_line = None;
    let mut previous_visual_line = None;
    let mut has_selected_run = false;
    for run in runs {
        let Some(selected_text) = selected_text_for_run(run, selection) else {
            continue;
        };
        if has_selected_run {
            let separator = run.separator_before();
            if same_logical_text_line(previous_logical_line, run.logical_line()) {
                if run.visual_line.is_some()
                    && previous_visual_line != run.visual_line
                    && separator != "\n"
                {
                    payload.push_str(separator);
                }
            } else if separator.is_empty() {
                payload.push('\n');
            } else {
                payload.push_str(separator);
            }
        }
        payload.push_str(&selected_text);
        previous_logical_line = run.logical_line();
        previous_visual_line = run.visual_line;
        has_selected_run = true;
    }
    payload
}

fn same_logical_text_line(previous: Option<u64>, current: Option<u64>) -> bool {
    previous.is_some() && previous == current
}

#[must_use]
pub(in crate::raster_host) fn selected_text_run_rects(
    runs: &[SelectableTextRun],
    selection: TextSelection,
) -> Vec<LayoutRect> {
    runs.iter()
        .filter(|run| text_run_is_selected(run, selection))
        .flat_map(|run| selected_text_run_rects_for_run(run, selection))
        .collect()
}

fn text_run_is_selected(run: &SelectableTextRun, selection: TextSelection) -> bool {
    core_selection_for_run(run, selection).is_some()
}

fn selected_text_run_rects_for_run(
    run: &SelectableTextRun,
    selection: TextSelection,
) -> Vec<LayoutRect> {
    let Some(selection) = core_selection_for_run(run, selection) else {
        return Vec::new();
    };
    run.model()
        .highlight_rects(selection)
        .iter()
        .map(ui_rect_to_layout)
        .collect()
}

fn selected_text_for_run(run: &SelectableTextRun, selection: TextSelection) -> Option<String> {
    if run.text().is_empty() {
        let (anchor, focus) = ordered_selection_points(selection);
        let intersects = anchor != focus
            && focus.1 >= run.y()
            && anchor.1 <= run.bottom()
            && (anchor.1 < run.y() || anchor.0 <= run.x())
            && (focus.1 > run.bottom() || focus.0 >= run.x());
        return intersects.then(String::new);
    }
    if selected_text_run_rects_for_run(run, selection).is_empty() {
        return None;
    }
    let selected = run
        .model()
        .selected_text(core_selection_for_run(run, selection)?);
    (!selected.is_empty()).then_some(selected)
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
    let selection = if start.0 <= run.x() && end.0 >= run.right() {
        UiTextSelectionRange::new(0, run.text().graphemes(true).count())
    } else {
        run.model.drag_range(
            (start.0 as i32, start.1 as i32),
            (end.0 as i32, end.1 as i32),
        )
    };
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
