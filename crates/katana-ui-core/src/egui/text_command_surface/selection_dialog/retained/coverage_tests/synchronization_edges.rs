use super::super::super::model::{
    KucDialogTarget, SearchResultMode, SelectionDialogProjection, SelectionDialogProjectionError,
};
use super::super::SelectionDialogRetainedState;
use super::{controls, search_lease};
use crate::text_raster::{PlatformTextRasterConfig, PlatformTextRasterResources};

fn mode(target: &[u8]) -> SearchResultMode {
    SearchResultMode {
        target: KucDialogTarget::from_opaque_bytes(target),
        label: "All".into(),
        query: String::new(),
        include: None,
        exclude: None,
        options: Vec::new(),
        history: Vec::new(),
        results: Vec::new(),
        searched: false,
    }
}

#[test]
fn reopening_a_dialog_resets_its_mounted_frame_state() {
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state =
        SelectionDialogRetainedState::new(search_lease(controls(), mode(b"mode")), &resources);
    state.lease.open = false;
    state.mounted = true;
    let mut reopened = search_lease(controls(), mode(b"mode"));
    reopened.revision = 2;
    reopened.open = true;
    assert_eq!(state.synchronize(reopened), Ok(true));
    assert!(!state.mounted);
}

#[test]
fn synchronize_rejects_a_stale_revision_without_mutating_the_lease() {
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(
        search_lease(controls(), mode(b"stale-mode")),
        &resources,
    );
    assert!(matches!(
        state.synchronize(search_lease(controls(), mode(b"stale-mode"))),
        Err(SelectionDialogProjectionError::StaleRevision { .. })
    ));
}

#[test]
fn corrupted_current_mode_is_rejected_before_applying_a_new_lease() {
    let old = search_lease(controls(), mode(b"mode"));
    let mut next = search_lease(controls(), mode(b"mode"));
    next.revision = 2;
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(old, &resources);
    if let SelectionDialogProjection::Search(search) = &mut state.lease.projection {
        search.modes.clear();
    }

    assert_eq!(
        state.synchronize(next),
        Err(SelectionDialogProjectionError::MissingMode)
    );
    assert_eq!(state.lease.revision, 1);
}
