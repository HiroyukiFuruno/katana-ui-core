use super::support::{TabStripGroupPopupPrefix, ui_rect};
use super::{
    OVERLAY_BACKGROUND_RGBA, OVERLAY_PADDING_PX, OVERLAY_ROW_HEIGHT_PX, OVERLAY_SWATCH_INSET_PX,
    OVERLAY_SWATCH_SIZE_PX, OVERLAY_WIDTH_PX, TabStripGroupDescriptor, TabStripPaintOperation,
    TabStripPaintOperationKind, TabStripRenameDraft, TabStripRetainedError, TabStripRetainedState,
};

impl TabStripRetainedState {
    pub(super) fn render_group_popup_prefix(
        &mut self,
        ui: &mut egui::Ui,
        path: &str,
        anchor: egui::Pos2,
        group: &TabStripGroupDescriptor,
        rename: Option<Box<TabStripRenameDraft>>,
    ) -> Result<TabStripGroupPopupPrefix, TabStripRetainedError> {
        let rename_height = rename
            .as_ref()
            .map_or(0.0, |_| OVERLAY_ROW_HEIGHT_PX + OVERLAY_PADDING_PX);
        let swatch_height = if group.swatches.is_empty() {
            0.0
        } else {
            OVERLAY_SWATCH_SIZE_PX + OVERLAY_PADDING_PX * 2.0
        };
        let height = rename_height + swatch_height;
        if height == 0.0 {
            return Ok(TabStripGroupPopupPrefix {
                content_anchor: anchor,
                bounds: egui::Rect::from_min_size(anchor, egui::Vec2::ZERO),
                operations: Vec::new(),
                closed: false,
                rename,
            });
        }
        let area_id = self
            .routes
            .interaction_id(ui.scope_id(), path)
            .with("tab-strip-group-popup-prefix");
        let parent_enabled = ui.is_enabled();
        crate::egui::measured_area::initialize(
            ui.ctx(),
            area_id,
            egui::Rect::from_min_size(anchor, egui::vec2(OVERLAY_WIDTH_PX, height)),
        );
        let shown = egui::Area::new(area_id)
            .order(egui::Order::Foreground)
            .constrain(false)
            .fixed_pos(anchor)
            .enabled(parent_enabled)
            .show(ui.ctx(), |popup_ui| {
                self.render_group_popup_area(popup_ui, path, anchor, group, rename, height, area_id)
            });
        shown.inner
    }
    fn can_batch_rename(&self, on_change: bool, has_names: bool) -> bool {
        on_change
            && has_names
            && self
                .port
                .as_ref()
                .is_some_and(super::TabStripProposalPortHandle::accepts_proposal_batches)
    }

    fn render_group_popup_area(
        &mut self,
        popup_ui: &mut egui::Ui,
        path: &str,
        anchor: egui::Pos2,
        group: &TabStripGroupDescriptor,
        mut rename: Option<Box<TabStripRenameDraft>>,
        height: f32,
        area_id: egui::Id,
    ) -> Result<TabStripGroupPopupPrefix, TabStripRetainedError> {
        let (bounds, mut operations) = Self::popup_prefix_background(popup_ui, height);
        let on_change = group.popup.as_ref().is_some_and(|popup| {
            popup.rename_policy == super::tab_strip_projection_lease::TabStripRenamePolicy::OnChange
        });
        let (y, closed, rename_submissions) = self.popup_rename_field(
            popup_ui,
            &mut rename,
            group,
            bounds,
            on_change,
            &mut operations,
        )?;
        let can_batch_same_pass = self.can_batch_rename(on_change, !rename_submissions.is_empty());
        let (swatch_activated, batch_swatches) = self.render_popup_swatches(
            popup_ui,
            path,
            area_id,
            group,
            bounds,
            y,
            can_batch_same_pass,
            &mut operations,
        )?;
        /* WHY: 色と改名の一括送信後は次の投影でホストの確定名を採用する。 */
        if !rename_submissions.is_empty()
            && let Some(draft) = &mut rename
        {
            draft.batch_submitted = can_batch_same_pass && !batch_swatches.is_empty();
        }
        self.schedule_popup_changes(
            popup_ui,
            path,
            group,
            on_change,
            rename_submissions,
            swatch_activated,
            batch_swatches,
            can_batch_same_pass,
        )?;
        Ok(TabStripGroupPopupPrefix {
            content_anchor: egui::pos2(anchor.x, anchor.y + height),
            bounds,
            operations,
            closed,
            rename,
        })
    }

    fn popup_prefix_background(
        popup_ui: &mut egui::Ui,
        height: f32,
    ) -> (egui::Rect, Vec<TabStripPaintOperation>) {
        let (bounds, _) = popup_ui
            .allocate_exact_size(egui::vec2(OVERLAY_WIDTH_PX, height), egui::Sense::empty());
        let operations = vec![TabStripPaintOperation {
            clip_bounds: ui_rect(bounds),
            kind: TabStripPaintOperationKind::Fill {
                bounds: ui_rect(bounds),
                color_rgba: OVERLAY_BACKGROUND_RGBA,
            },
        }];
        popup_ui.painter().rect_filled(
            bounds,
            OVERLAY_SWATCH_INSET_PX,
            egui::Color32::from_rgb(
                OVERLAY_BACKGROUND_RGBA[0],
                OVERLAY_BACKGROUND_RGBA[1],
                OVERLAY_BACKGROUND_RGBA[2],
            ),
        );
        (bounds, operations)
    }

    fn popup_rename_field(
        &mut self,
        popup_ui: &mut egui::Ui,
        rename: &mut Option<Box<TabStripRenameDraft>>,
        group: &TabStripGroupDescriptor,
        bounds: egui::Rect,
        on_change: bool,
        operations: &mut Vec<TabStripPaintOperation>,
    ) -> Result<(f32, bool, Vec<super::TabStripText>), TabStripRetainedError> {
        let mut y = bounds.min.y + OVERLAY_PADDING_PX;
        let mut closed = false;
        let mut rename_submissions = Vec::new();
        if let Some(draft) = rename.as_mut() {
            let input = egui::Rect::from_min_size(
                egui::pos2(bounds.min.x + OVERLAY_PADDING_PX, y),
                egui::vec2(
                    bounds.width() - OVERLAY_PADDING_PX * 2.0,
                    OVERLAY_ROW_HEIGHT_PX,
                ),
            );
            let (rename_closed, names) =
                self.render_popup_rename(popup_ui, draft, group, input, on_change, operations)?;
            closed |= rename_closed;
            rename_submissions.extend(names);
            y += OVERLAY_ROW_HEIGHT_PX + OVERLAY_PADDING_PX;
        }
        Ok((y, closed, rename_submissions))
    }
}

#[cfg(test)]
#[path = "group_popup_error_tests.rs"]
mod tests;
