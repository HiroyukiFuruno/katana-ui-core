mod files;
mod focus;
mod initial_measurement;
mod input;
mod search;
mod search_action_history;
mod search_action_input;
mod search_action_results;
mod search_actions;
mod search_fields;
mod search_history;
mod show;

#[cfg(test)]
#[path = "retained/coverage_tests.rs"]
mod coverage_tests;

use super::super::TextCommandSurfaceStyle;
use super::model::{
    FileSelectionProjection, KucDialogTarget, SearchResultMode, SearchResultProjection,
    SelectionDialogEvent, SelectionDialogOperation, SelectionDialogProjection,
    SelectionDialogProjectionError, SelectionDialogProjectionLease,
};
use super::paint::{DialogPainter, activated, fill, rect};
use super::query_history::{SearchQueryArrowKeyPolicy, SearchQueryHistoryDirection};
use crate::atom::{TextArea, TextAreaEvent, TextAreaWrapPolicy};
use crate::egui::text_surface::{
    EguiTextSurfaceAdapter, EguiTextSurfaceInputPolicy, EguiTextSurfaceKey,
    TextSurfacePaintOperation, TextSurfacePaintPlan,
};
use crate::text_raster::PlatformTextRasterResources;
use crate::text_surface::{TextSurface, TextSurfaceEvent, TextSurfaceProps, TextSurfaceViewport};
use std::collections::HashMap;

const SCREEN_MARGIN: f32 = 40.0;
const MAXIMUM_PANEL_WIDTH: f32 = 620.0;
const RESERVED_CONTROL_HEIGHT: f32 = 160.0;

#[derive(Debug)]
pub(crate) struct SelectionDialogOutput {
    pub(crate) paint_plan: TextSurfacePaintPlan,
    pub(crate) events: Vec<SelectionDialogEvent>,
}

struct DialogInput {
    surface: TextSurface,
    adapter: EguiTextSurfaceAdapter,
}

struct HistoryTraversal {
    draft: String,
    index: usize,
}

pub(crate) struct SelectionDialogRetainedState {
    identity: crate::render_model::UiStateId,
    lease: SelectionDialogProjectionLease,
    resources: PlatformTextRasterResources,
    painter: DialogPainter,
    occurrence: u64,
    selected: Option<KucDialogTarget>,
    inputs: HashMap<String, DialogInput>,
    restore_focus: Option<egui::Id>,
    modal_layer: Option<egui::LayerId>,
    deferred_input: Vec<egui::Event>,
    mounted: bool,
    failure_reported: bool,
    history_traversal: Option<HistoryTraversal>,
}

impl SelectionDialogRetainedState {
    pub(crate) fn new(
        lease: SelectionDialogProjectionLease,
        resources: &PlatformTextRasterResources,
    ) -> Self {
        Self {
            identity: crate::render_model::UiStateId::next_for(
                crate::render_model::UiNodeKind::Modal,
            ),
            lease,
            resources: resources.clone(),
            painter: DialogPainter::new(resources),
            occurrence: 0,
            selected: None,
            inputs: HashMap::new(),
            restore_focus: None,
            modal_layer: None,
            deferred_input: Vec::new(),
            mounted: false,
            failure_reported: false,
            history_traversal: None,
        }
    }

    pub(crate) fn synchronize(
        &mut self,
        lease: SelectionDialogProjectionLease,
    ) -> Result<bool, SelectionDialogProjectionError> {
        if lease.revision <= self.lease.revision {
            return Err(SelectionDialogProjectionError::StaleRevision {
                current: self.lease.revision,
                received: lease.revision,
            });
        }
        let preserve_history = match (&self.lease.projection, &lease.projection) {
            (SelectionDialogProjection::Search(old), SelectionDialogProjection::Search(new))
                if self.lease.open && lease.open && old.active_mode == new.active_mode =>
            {
                let old_mode = old
                    .modes
                    .iter()
                    .find(|mode| mode.target == old.active_mode)
                    .ok_or(SelectionDialogProjectionError::MissingMode)?;
                let new_mode = new
                    .modes
                    .iter()
                    .find(|mode| mode.target == new.active_mode)
                    .ok_or(SelectionDialogProjectionError::MissingMode)?;
                old_mode.query == new_mode.query
                    && old_mode
                        .history
                        .iter()
                        .map(|row| (&row.target, &row.label, row.disabled))
                        .eq(new_mode
                            .history
                            .iter()
                            .map(|row| (&row.target, &row.label, row.disabled)))
                    && self.lease.arrow_policy(&old.active_mode)
                        == lease.arrow_policy(&new.active_mode)
            }
            _ => false,
        };
        if !preserve_history {
            self.history_traversal = None;
        }
        self.selected = None;
        self.failure_reported = false;
        if !self.lease.open && lease.open {
            self.mounted = false;
        }
        self.lease = lease;
        Ok(true)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.lease.open
    }

    pub(crate) fn capture_restore_focus(&mut self, context: &egui::Context) {
        if self.lease.open && !self.mounted && self.restore_focus.is_none() {
            self.restore_focus = context.memory(|memory| memory.focused());
        }
    }

    fn event(
        &mut self,
        events: &mut Vec<SelectionDialogEvent>,
        operation: SelectionDialogOperation,
    ) {
        self.occurrence = self.occurrence.saturating_add(1);
        events.push(SelectionDialogEvent {
            revision: self.lease.revision,
            occurrence: self.occurrence,
            operation,
        });
    }
}
