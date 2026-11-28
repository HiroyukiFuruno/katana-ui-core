use super::super::selection_commit::SelectionCommit;
use super::{
    KucUiSelectionAvailability, KucUiSelectionRestoreError, KucUiSelectionRestoreRequest,
    KucUiSelectionSnapshot, OrderedHistorySelection,
};
use crate::atom::{TextArea, TextAreaAction, TextAreaCompositionPhase, TextAreaSelection};
use crate::text_surface::{
    TextSurface, TextSurfaceAction, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};
use std::sync::{Arc, atomic::Ordering};

const VIEWPORT_WIDTH: u32 = 320;
const VIEWPORT_HEIGHT: u32 = 120;

fn surface(identity: &str, readonly: bool, disabled: bool) -> TextSurface {
    TextSurface::new(TextSurfaceProps::new(
        TextArea::new("selection")
            .stable_state_id(identity)
            .value("日本⭐️")
            .readonly(readonly)
            .disabled(disabled)
            .ime_enabled(true),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
    ))
}

fn request(root: &Arc<()>, surface: &TextSurface) -> KucUiSelectionRestoreRequest {
    let state = &surface.state().text_area;
    KucUiSelectionSnapshot {
        commit: SelectionCommit::committed(),
        root: Arc::clone(root),
        document: Arc::from(state.value.as_str()),
        document_identity: state.state_id.clone(),
        state: surface.ui_selection(),
    }
    .restore_request()
}

fn assert_rejected(
    request: &KucUiSelectionRestoreRequest,
    root: &Arc<()>,
    surface: &mut TextSurface,
    visible: bool,
    expected: KucUiSelectionRestoreError,
) {
    let before = surface.ui_selection();
    let presentation = TextSurfacePresentation::from_props(surface.props());
    assert!(!OrderedHistorySelection::is_applicable(
        request,
        root,
        visible,
        surface,
        &presentation
    ));
    assert_eq!(
        OrderedHistorySelection::apply(request, root, visible, surface),
        Err(expected)
    );
    assert_eq!(surface.ui_selection(), before);
    assert!(!request.applied.load(Ordering::Acquire));
}

#[test]
fn ordered_selection_rejects_foreign_root_and_provisional_frame_without_consuming() {
    let root = Arc::new(());
    let mut surface = surface("document", false, false);
    let request = request(&root, &surface);
    assert_rejected(
        &request,
        &Arc::new(()),
        &mut surface,
        true,
        KucUiSelectionRestoreError::DifferentRoot,
    );
    request.snapshot.commit.watch(&egui::Context::default());
    assert_rejected(
        &request,
        &root,
        &mut surface,
        true,
        KucUiSelectionRestoreError::Unavailable(KucUiSelectionAvailability::Provisional),
    );
}

#[test]
fn ordered_selection_requires_both_document_value_and_identity() {
    let root = Arc::new(());
    let original = surface("document", false, false);
    let request = request(&root, &original);
    let mut other_identity = surface("another-document", false, false);
    assert_rejected(
        &request,
        &root,
        &mut other_identity,
        true,
        KucUiSelectionRestoreError::DifferentDocument,
    );
    let mut changed_value = surface("document", false, false);
    let mut presentation = TextSurfacePresentation::from_props(changed_value.props());
    presentation.value = "別の本文".into();
    changed_value.synchronize_presentation(presentation);
    assert_rejected(
        &request,
        &root,
        &mut changed_value,
        true,
        KucUiSelectionRestoreError::DifferentDocument,
    );
}

#[test]
fn ordered_selection_preserves_snapshot_when_current_surface_is_unavailable() {
    let root = Arc::new(());
    let original = surface("document", false, false);
    for (readonly, disabled, visible, availability) in [
        (false, false, false, KucUiSelectionAvailability::Hidden),
        (true, false, true, KucUiSelectionAvailability::Readonly),
        (false, true, true, KucUiSelectionAvailability::Disabled),
    ] {
        let request = request(&root, &original);
        let mut current = surface("document", readonly, disabled);
        assert_rejected(
            &request,
            &root,
            &mut current,
            visible,
            KucUiSelectionRestoreError::Unavailable(availability),
        );
    }
}

#[test]
fn ordered_selection_does_not_cancel_an_active_composition() {
    let root = Arc::new(());
    let mut current = surface("document", false, false);
    let request = request(&root, &current);
    let _ = current.apply_action(TextSurfaceAction::SetFocus(true));
    let _ = current.apply_action(TextSurfaceAction::TextArea(TextAreaAction::composition(
        TextAreaCompositionPhase::Update,
        "入力",
        3,
    )));
    let composition = current.state().text_area.composition.clone();
    assert!(composition.is_some());
    assert_rejected(
        &request,
        &root,
        &mut current,
        true,
        KucUiSelectionRestoreError::Unavailable(KucUiSelectionAvailability::Composing),
    );
    assert_eq!(current.state().text_area.composition, composition);
}

#[test]
fn ordered_selection_restores_only_once_and_then_is_not_applicable() {
    let root = Arc::new(());
    let mut current = surface("document", false, false);
    let request = request(&root, &current);
    let expected = current.ui_selection();
    let _ = current.apply_action(TextSurfaceAction::TextArea(TextAreaAction::Select(
        TextAreaSelection { start: 3, end: 3 },
    )));
    let presentation = TextSurfacePresentation::from_props(current.props());
    assert!(OrderedHistorySelection::is_applicable(
        &request,
        &root,
        true,
        &current,
        &presentation
    ));
    assert_eq!(
        OrderedHistorySelection::apply(&request, &root, true, &mut current),
        Ok(())
    );
    assert_eq!(current.ui_selection(), expected);
    assert!(!OrderedHistorySelection::is_applicable(
        &request,
        &root,
        true,
        &current,
        &presentation
    ));
    assert_eq!(
        OrderedHistorySelection::apply(&request, &root, true, &mut current),
        Err(KucUiSelectionRestoreError::DuplicateRequest),
    );
}
