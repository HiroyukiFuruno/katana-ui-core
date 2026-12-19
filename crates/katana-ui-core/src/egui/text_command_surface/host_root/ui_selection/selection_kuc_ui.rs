use super::{
    Arc, AtomicBool, KucUiSelectionAvailability, KucUiSelectionObservation, KucUiSelectionPhase,
    KucUiSelectionRestoreError, KucUiSelectionRestoreRequest, KucUiSelectionSnapshot,
    OrderedHistorySelection, Ordering, SelectionAvailability,
};

impl PartialEq for KucUiSelectionSnapshot {
    fn eq(&self, other: &Self) -> bool {
        self.state == other.state
    }
}

impl Eq for KucUiSelectionSnapshot {}

impl std::fmt::Debug for KucUiSelectionSnapshot {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("KucUiSelectionSnapshot(..)")
    }
}

impl KucUiSelectionSnapshot {
    /// 新しいone-shot requestを作成する。同じ保存snapshotは引き続き再利用できる。
    #[must_use]
    pub fn restore_request(&self) -> KucUiSelectionRestoreRequest {
        KucUiSelectionRestoreRequest {
            snapshot: self.clone(),
            applied: AtomicBool::new(false),
        }
    }
}

impl std::fmt::Display for KucUiSelectionRestoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "UI selection restore rejected: {self:?}")
    }
}

impl std::error::Error for KucUiSelectionRestoreError {}

impl KucUiSelectionObservation {
    #[must_use]
    pub const fn frame_number(&self) -> u64 {
        self.frame_number
    }

    #[must_use]
    pub const fn phase(&self) -> KucUiSelectionPhase {
        self.phase
    }

    #[must_use]
    pub fn availability(&self) -> KucUiSelectionAvailability {
        if self
            .snapshot
            .as_ref()
            .is_some_and(|snapshot| !snapshot.commit.is_committed())
        {
            KucUiSelectionAvailability::Provisional
        } else {
            self.availability
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> Option<&KucUiSelectionSnapshot> {
        self.snapshot
            .as_ref()
            .filter(|snapshot| snapshot.commit.is_committed())
    }

    pub(in super::super) fn finalize_after_pass(&mut self, context: &egui::Context) {
        self.frame_number = context.cumulative_frame_nr().saturating_add(1);
        if let Some(snapshot) = &self.snapshot {
            snapshot.commit.watch(context);
        }
    }
}

pub(super) fn selection_snapshot(
    root: &Arc<()>,
    surface: &crate::text_surface::TextSurface,
) -> KucUiSelectionSnapshot {
    let state = &surface.state().text_area;
    KucUiSelectionSnapshot {
        commit: super::super::selection_commit::SelectionCommit::committed(),
        root: Arc::clone(root),
        document: Arc::from(state.value.as_str()),
        document_identity: state.state_id.clone(),
        state: surface.ui_selection(),
    }
}

impl OrderedHistorySelection {
    pub(crate) fn capture(
        root: &Arc<()>,
        visible: bool,
        surface: &crate::text_surface::TextSurface,
    ) -> Option<KucUiSelectionSnapshot> {
        let availability =
            SelectionAvailability::resolve(&surface.state().text_area, visible, false);
        (availability == KucUiSelectionAvailability::FocusedEditable)
            .then(|| selection_snapshot(root, surface))
    }

    pub(crate) fn apply(
        request: &KucUiSelectionRestoreRequest,
        root: &Arc<()>,
        visible: bool,
        surface: &mut crate::text_surface::TextSurface,
    ) -> Result<(), KucUiSelectionRestoreError> {
        if !Arc::ptr_eq(&request.snapshot.root, root) {
            return Err(KucUiSelectionRestoreError::DifferentRoot);
        }
        if !request.snapshot.commit.is_committed() {
            return Err(KucUiSelectionRestoreError::Unavailable(
                KucUiSelectionAvailability::Provisional,
            ));
        }
        let state = &surface.state().text_area;
        if request.snapshot.document.as_ref() != state.value
            || request.snapshot.document_identity != state.state_id
        {
            return Err(KucUiSelectionRestoreError::DifferentDocument);
        }
        let current = SelectionAvailability::resolve(state, visible, false);
        if !matches!(
            current,
            KucUiSelectionAvailability::FocusedEditable | KucUiSelectionAvailability::Unfocused
        ) {
            return Err(KucUiSelectionRestoreError::Unavailable(current));
        }
        if request.applied.swap(true, Ordering::AcqRel) {
            return Err(KucUiSelectionRestoreError::DuplicateRequest);
        }
        surface.restore_ui_selection(&request.snapshot.state);
        Ok(())
    }

    pub(crate) fn is_applicable(
        request: &KucUiSelectionRestoreRequest,
        root: &Arc<()>,
        visible: bool,
        surface: &crate::text_surface::TextSurface,
        presentation: &crate::text_surface::TextSurfacePresentation,
    ) -> bool {
        Arc::ptr_eq(&request.snapshot.root, root)
            && request.snapshot.commit.is_committed()
            && request.snapshot.document.as_ref() == presentation.value
            && request.snapshot.document_identity == surface.state().text_area.state_id
            && matches!(
                SelectionAvailability::resolve(&surface.state().text_area, visible, false),
                KucUiSelectionAvailability::FocusedEditable | KucUiSelectionAvailability::Unfocused
            )
            && !request.applied.load(Ordering::Acquire)
    }
}
