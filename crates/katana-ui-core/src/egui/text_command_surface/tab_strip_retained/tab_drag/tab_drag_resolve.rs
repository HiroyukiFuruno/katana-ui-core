use super::{
    DROP_LEFT_RATIO, DROP_RIGHT_RATIO, TabStripDragState, TabStripDropCandidateKind,
    TabStripPaintOperation, TabStripProposalOperation, TabStripResolvedDrop, TabStripRetainedError,
    TabStripRetainedState, TabStripTabDescriptor, TabStripTabPlacement, TabStripTabTarget,
    TabStripText,
};

impl TabStripRetainedState {
    pub(in super::super) fn start_tab_drag(
        &mut self,
        tab: &TabStripTabDescriptor,
        bounds: egui::Rect,
        ui: &egui::Ui,
    ) -> Result<(), TabStripRetainedError> {
        if self.drag.is_some() {
            return Ok(());
        }
        self.forward_proposal(
            self.routes.correlation_for_proposal(),
            TabStripProposalOperation::StartDrag(tab.target.copy_for_route()),
        )?;
        self.drag = Some(TabStripDragState {
            source: tab.target.copy_for_route(),
            origin: None,
            label: TabStripText::new(tab.label.value.as_str()),
            pointer: ui
                .input(|input| input.pointer.latest_pos())
                .unwrap_or(bounds.center()),
            center_offset_x: bounds.center().x
                - ui.input(|input| input.pointer.press_origin())
                    .unwrap_or(bounds.center())
                    .x,
            ghost_width: bounds.width(),
        });
        Ok(())
    }

    pub(in super::super) fn resolve_tab_drag(
        &mut self,
        ui: &egui::Ui,
        strip_bounds: egui::Rect,
        end_drop_available: bool,
        operations: &mut Vec<TabStripPaintOperation>,
    ) -> Result<(), TabStripRetainedError> {
        let Some(mut drag) = self.drag.take() else {
            self.drag_release_pending = false;
            return Ok(());
        };
        let pointer = ui
            .input(|input| input.pointer.latest_pos())
            .unwrap_or(drag.pointer);
        drag.pointer = pointer;
        let escape = ui.input(|input| input.key_pressed(egui::Key::Escape));
        let release = self.take_tab_drag_release(ui);
        let nearest = self.projection.drop_policy
            == super::super::tab_strip_projection_lease::TabStripDropPolicy::NearestGhostCenter;
        let center_x = pointer.x + drag.center_offset_x;
        let drop = if nearest {
            self.resolve_nearest_tab_drop(
                center_x,
                end_drop_available,
                self.tab_viewport.unwrap_or(strip_bounds),
            )
        } else {
            self.resolve_tab_drop(pointer, &drag.source, strip_bounds, end_drop_available)
        };
        if escape || release {
            return self.finish_tab_drag(drag, drop, escape);
        }
        self.paint_tab_drag_feedback(ui, &drag, nearest, drop, strip_bounds, operations)?;
        self.drag = Some(drag);
        Ok(())
    }

    pub(in super::super) fn resolve_tab_drop(
        &self,
        pointer: egui::Pos2,
        source: &TabStripTabTarget,
        strip_bounds: egui::Rect,
        end_drop_available: bool,
    ) -> Option<TabStripResolvedDrop> {
        for candidate in &self.drag_candidates {
            if !candidate.bounds.contains(pointer) {
                continue;
            }
            match &candidate.kind {
                TabStripDropCandidateKind::Tab(target) if !source.same_target(target) => {
                    let ratio = (pointer.x - candidate.bounds.min.x) / candidate.bounds.width();
                    if ratio <= DROP_LEFT_RATIO {
                        return Some(TabStripResolvedDrop {
                            destination: TabStripTabPlacement::Before(target.copy_for_route()),
                            indicator: egui::Rect::from_min_size(
                                egui::pos2(candidate.bounds.min.x - 1.0, candidate.bounds.min.y),
                                egui::vec2(2.0, candidate.bounds.height()),
                            ),
                        });
                    }
                    if ratio >= DROP_RIGHT_RATIO {
                        return Some(TabStripResolvedDrop {
                            destination: TabStripTabPlacement::After(target.copy_for_route()),
                            indicator: egui::Rect::from_min_size(
                                egui::pos2(candidate.bounds.max.x - 1.0, candidate.bounds.min.y),
                                egui::vec2(2.0, candidate.bounds.height()),
                            ),
                        });
                    }
                }
                TabStripDropCandidateKind::Group(target) => {
                    return Some(TabStripResolvedDrop {
                        destination: TabStripTabPlacement::InGroup(target.copy_for_route()),
                        indicator: candidate.bounds.shrink(2.0),
                    });
                }
                TabStripDropCandidateKind::Tab(_) => {}
            }
        }
        self.end_of_strip_drop(pointer, strip_bounds, end_drop_available)
    }

    pub(super) fn take_tab_drag_release(&mut self, ui: &egui::Ui) -> bool {
        let pointer_released = Self::primary_drag_released(ui);
        std::mem::take(&mut self.drag_release_pending) || pointer_released
    }

    pub(super) fn finish_tab_drag(
        &mut self,
        mut drag: TabStripDragState,
        drop: Option<TabStripResolvedDrop>,
        escape: bool,
    ) -> Result<(), TabStripRetainedError> {
        let operation = if !escape {
            drop.map_or(TabStripProposalOperation::CancelDrag, |value| {
                TabStripProposalOperation::FinishDrag {
                    committed: true,
                    destination: Some(value.destination),
                }
            })
        } else {
            TabStripProposalOperation::CancelDrag
        };
        if let Err(error) = self.forward_drag_terminal(&mut drag, operation) {
            self.drag = Some(drag);
            return Err(error);
        }
        Ok(())
    }
}
