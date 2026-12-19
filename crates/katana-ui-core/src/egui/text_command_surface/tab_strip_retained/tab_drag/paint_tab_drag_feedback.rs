use super::{
    TAB_GAP_PX, TabStripDragFeedback, TabStripDragState, TabStripPaintOperation,
    TabStripResolvedDrop, TabStripRetainedError, TabStripRetainedState, TabStripTabPlacement,
};

impl TabStripRetainedState {
    pub(super) fn paint_tab_drag_feedback(
        &mut self,
        ui: &egui::Ui,
        drag: &TabStripDragState,
        nearest: bool,
        drop: Option<TabStripResolvedDrop>,
        strip_bounds: egui::Rect,
        operations: &mut Vec<TabStripPaintOperation>,
    ) -> Result<(), TabStripRetainedError> {
        let center_x = drag.pointer.x + drag.center_offset_x;
        self.paint_drag_feedback(
            ui,
            TabStripDragFeedback {
                label: &drag.label,
                pointer: if nearest {
                    egui::pos2(
                        center_x - drag.ghost_width / 2.0 - super::super::DRAG_GHOST_OFFSET_PX,
                        drag.pointer.y,
                    )
                } else {
                    drag.pointer
                },
                indicator: drop.map(|value| value.indicator),
                ghost_width: nearest.then_some(drag.ghost_width),
            },
            strip_bounds,
            operations,
        )
    }

    pub(super) fn end_of_strip_drop(
        &self,
        pointer: egui::Pos2,
        strip_bounds: egui::Rect,
        end_drop_available: bool,
    ) -> Option<TabStripResolvedDrop> {
        (end_drop_available
            && strip_bounds.contains(pointer)
            && self
                .drag_candidates
                .iter()
                .map(|candidate| candidate.bounds.max.x)
                .fold(strip_bounds.min.x, f32::max)
                <= pointer.x)
            .then(|| TabStripResolvedDrop {
                destination: TabStripTabPlacement::EndOfStrip,
                indicator: egui::Rect::from_min_size(
                    egui::pos2(pointer.x - 1.0, strip_bounds.min.y + TAB_GAP_PX),
                    egui::vec2(2.0, (strip_bounds.height() - TAB_GAP_PX * 2.0).max(1.0)),
                ),
            })
    }
}
