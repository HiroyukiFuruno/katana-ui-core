use super::super::super::super::types::TextCommandSurfaceStyle;

use super::super::super::model::{
    FileSelectionProjection, KucDialogControls, KucDialogTarget, SearchFilterValidity,
    SearchModePresentation, SearchResultMode, SearchResultProjection, SelectionDialogProjection,
    SelectionDialogProjectionLease,
};

use super::super::SelectionDialogRetainedState;

use crate::text_raster::{PlatformTextRasterConfig, PlatformTextRasterResources};

#[test]
fn corrupted_internal_mode_is_rejected_without_changing_history() {
    let row = super::super::super::model::SearchResultRow {
        target: KucDialogTarget::from_opaque_bytes(b"history"),
        label: "old".into(),
        auxiliary_label: None,
        snippet: None,
        highlights: Vec::new(),
        disabled: false,
    };
    let mode = super::mode_with_row(row);
    let old = super::search_lease(controls(), mode.clone());
    let mut next = super::search_lease(controls(), mode);
    next.revision = 2;
    if let SelectionDialogProjection::Search(search) = &mut next.projection {
        search.modes.clear();
    }
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(old, &resources);
    state.history_traversal = Some(super::super::HistoryTraversal {
        draft: "draft".into(),
        index: 0,
    });
    let selected = KucDialogTarget::from_opaque_bytes(b"selected");
    state.selected = Some(selected.clone());
    state.failure_reported = true;
    assert_eq!(
        state.synchronize(next),
        Err(super::super::super::model::SelectionDialogProjectionError::MissingMode)
    );
    assert_eq!(state.lease.revision, 1);
    assert_eq!(state.selected.as_ref(), Some(&selected));
    assert!(state.failure_reported);
    assert!(state.history_traversal.is_some());
}

fn filter_mode(mode_target: &KucDialogTarget) -> SearchResultMode {
    SearchResultMode {
        target: mode_target.clone(),
        label: "All".into(),
        query: String::new(),
        include: Some(String::new()),
        exclude: Some(String::new()),
        options: Vec::new(),
        history: Vec::new(),
        results: Vec::new(),
        searched: false,
    }
}

fn assert_initial_inputs(state: &SelectionDialogRetainedState, mode_key: &str) -> (String, String) {
    let query = &state.inputs[&format!("kuc.dialog.query.{mode_key}")].surface;
    assert_eq!(query.props().text_area.options().placeholder, "query hint");
    let include_key = format!("kuc.dialog.filter.{mode_key}.true");
    let exclude_key = format!("kuc.dialog.filter.{mode_key}.false");
    let include = &state.inputs[&include_key].surface;
    let exclude = &state.inputs[&exclude_key].surface;
    assert_eq!(
        include.props().text_area.options().placeholder,
        "include hint"
    );
    assert!(include.props().text_area.options().invalid);
    assert!(include.state().text_area.invalid);
    assert_eq!(
        exclude.props().text_area.options().placeholder,
        "exclude hint"
    );
    assert!(!exclude.props().text_area.options().invalid);

    (include_key, exclude_key)
}

fn assert_updated_inputs(
    state: &SelectionDialogRetainedState,
    mode_key: &str,
    include_key: &str,
    exclude_key: &str,
) {
    assert_eq!(
        state.inputs[&format!("kuc.dialog.query.{mode_key}")]
            .surface
            .props()
            .text_area
            .options()
            .placeholder,
        ""
    );
    assert_eq!(
        state.inputs[include_key]
            .surface
            .props()
            .text_area
            .options()
            .placeholder,
        "include hint 2"
    );
    assert!(
        !state.inputs[include_key]
            .surface
            .props()
            .text_area
            .options()
            .invalid
    );
    assert!(
        state.inputs[exclude_key]
            .surface
            .props()
            .text_area
            .options()
            .invalid
    );
}

#[path = "core/search_rejects_state.rs"]
mod search_rejects_state;
use search_rejects_state::controls;
