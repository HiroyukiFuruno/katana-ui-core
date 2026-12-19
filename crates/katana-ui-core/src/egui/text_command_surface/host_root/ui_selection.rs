mod types;

pub use types::{
    KucUiSelectionAvailability, KucUiSelectionObservation, KucUiSelectionPhase,
    KucUiSelectionRestoreError, KucUiSelectionRestoreRequest, KucUiSelectionSnapshot,
};

#[path = "ui_selection/availability.rs"]
mod availability;

use availability::SelectionAvailability;

use super::host_root_process::HostRootProcess;

use super::{EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame};

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

impl HostRootProcess {
    pub(super) fn selection_observation(
        &self,
        phase: KucUiSelectionPhase,
        visible: bool,
        provisional: bool,
    ) -> KucUiSelectionObservation {
        let surface = self.root.selection_surface();
        let state = &surface.state().text_area;
        let availability = SelectionAvailability::resolve(state, visible, provisional);
        let snapshot = (availability == KucUiSelectionAvailability::FocusedEditable)
            .then(|| selection_snapshot(&self.selection_identity, surface));
        KucUiSelectionObservation {
            frame_number: self
                .selection_logical_frame
                .saturating_add(u64::from(phase == KucUiSelectionPhase::BeforeInput)),
            phase,
            availability,
            snapshot,
        }
    }

    fn restore_selection(
        &mut self,
        request: &KucUiSelectionRestoreRequest,
    ) -> Result<(), KucUiSelectionRestoreError> {
        if !Arc::ptr_eq(&request.snapshot.root, &self.selection_identity) {
            return Err(KucUiSelectionRestoreError::DifferentRoot);
        }
        if !request.snapshot.commit.is_committed() {
            return Err(KucUiSelectionRestoreError::Unavailable(
                KucUiSelectionAvailability::Provisional,
            ));
        }
        let state = &self.root.selection_surface().state().text_area;
        if request.snapshot.document.as_ref() != state.value
            || request.snapshot.document_identity != state.state_id
        {
            return Err(KucUiSelectionRestoreError::DifferentDocument);
        }
        let current = SelectionAvailability::resolve(state, self.selection_visible, false);
        if !matches!(
            current,
            KucUiSelectionAvailability::FocusedEditable | KucUiSelectionAvailability::Unfocused
        ) {
            return Err(KucUiSelectionRestoreError::Unavailable(current));
        }
        if request.applied.swap(true, Ordering::AcqRel) {
            return Err(KucUiSelectionRestoreError::DuplicateRequest);
        }
        self.root.restore_selection_surface(&request.snapshot.state);
        Ok(())
    }
}

pub(crate) struct OrderedHistorySelection;

impl EguiTextCommandSurfaceHostRoot {
    /// document projectionを変えずに、KUC所有の汎用dialogを同期する。
    pub fn synchronize_selection_dialog(
        &mut self,
        lease: super::super::SelectionDialogProjectionLease,
    ) -> Result<bool, super::super::SelectionDialogProjectionError> {
        let changed = self.process.root.synchronize_selection_dialog(lease)?;
        if changed {
            let generation = &self.process.root.global_generation;
            generation.set(generation.get().saturating_add(1));
        }
        Ok(changed)
    }

    /// 次のframeのinputを処理する前にretained stateを観測する。
    #[must_use]
    pub fn ui_selection_before_input(&self) -> KucUiSelectionObservation {
        self.process.selection_observation(
            KucUiSelectionPhase::BeforeInput,
            self.process.selection_visible,
            false,
        )
    }

    /// UI selectionだけを復元する。hostは先にdocument transactionを復元しなければならない。
    /// activeなIME compositionは保存もcancelもせず拒否する。
    pub fn restore_ui_selection_once(
        &mut self,
        request: &KucUiSelectionRestoreRequest,
    ) -> Result<(), KucUiSelectionRestoreError> {
        self.process.restore_selection(request)
    }
}

impl EguiTextCommandSurfaceHostRootFrame {
    #[must_use]
    pub const fn ui_selection_after_input(&self) -> &KucUiSelectionObservation {
        &self.selection_observation
    }
}

#[cfg(test)]
#[path = "ui_selection/ordered_history_tests.rs"]
mod ordered_history_tests;

#[path = "ui_selection/selection_kuc_ui.rs"]
mod selection_kuc_ui;
use selection_kuc_ui::selection_snapshot;
