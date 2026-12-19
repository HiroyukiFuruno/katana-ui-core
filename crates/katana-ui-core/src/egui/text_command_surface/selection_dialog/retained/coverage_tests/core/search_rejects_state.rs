use super::*;

pub(super) fn controls() -> KucDialogControls {
    KucDialogControls {
        cancel: "Cancel".into(),
        select: "Select".into(),
        search: "Search".into(),
        include: "Include".into(),
        exclude: "Exclude".into(),
        clear_history: "Clear".into(),
        delete_history: "Delete".into(),
        empty: "Empty".into(),
    }
}

#[test]
fn search_rejects_an_active_mode_that_disappeared_without_mutating_state() {
    let mode_target = KucDialogTarget::from_opaque_bytes(b"mode");
    let lease = SelectionDialogProjectionLease::new(
        1,
        "Search",
        controls(),
        SelectionDialogProjection::Search(SearchResultProjection {
            active_mode: mode_target.clone(),
            modes: vec![SearchResultMode {
                target: mode_target,
                label: "All".into(),
                query: String::new(),
                include: None,
                exclude: None,
                options: Vec::new(),
                history: Vec::new(),
                results: Vec::new(),
                searched: false,
            }],
        }),
    )
    .expect("valid search lease");
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(lease, &resources);
    if let SelectionDialogProjection::Search(search) = &mut state.lease.projection {
        search.active_mode = KucDialogTarget::from_opaque_bytes(b"missing");
    }
    let before = state.lease.projection.clone();
    let context = egui::Context::default();
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let mut result = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        if let SelectionDialogProjection::Search(mut search) = state.lease.projection.clone() {
            let mut operations = Vec::new();
            let mut events = Vec::new();
            result =
                Some(state.search(ui, &mut search, &style, true, &mut operations, &mut events));
        }
    });
    output.textures_delta.clear();
    assert!(matches!(result, Some(Err(message)) if message == "active dialog mode is absent"));
    assert_eq!(state.lease.projection, before);
}

#[test]
fn search_presentation_sync_updates_input_hint_and_invalid_theme_state() {
    let mode_target = KucDialogTarget::from_opaque_bytes(b"mode");
    let mode = filter_mode(&mode_target);
    let projection = || {
        SelectionDialogProjection::Search(SearchResultProjection {
            modes: vec![mode.clone()],
            active_mode: mode_target.clone(),
        })
    };
    let lease = SelectionDialogProjectionLease::new(1, "Search", controls(), projection())
        .expect("lease")
        .search_mode_presentation(
            mode_target.clone(),
            SearchModePresentation::new()
                .query_hint("query hint")
                .include_hint("include hint")
                .exclude_hint("exclude hint")
                .include_validity(SearchFilterValidity::Invalid)
                .exclude_validity(SearchFilterValidity::Valid),
        )
        .expect("presentation");
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(lease, &resources);
    let context = egui::Context::default();
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let mode_key = mode_target.interaction_key();

    render_search_inputs(&context, &style, &mut state);
    let (include_key, exclude_key) = assert_initial_inputs(&state, &mode_key);

    let updated = SelectionDialogProjectionLease::new(2, "Search", controls(), projection())
        .expect("updated lease")
        .search_mode_presentation(
            mode_target,
            SearchModePresentation::new()
                .query_hint("")
                .include_hint("include hint 2")
                .exclude_hint("")
                .include_validity(SearchFilterValidity::Valid)
                .exclude_validity(SearchFilterValidity::Invalid),
        )
        .expect("updated presentation");
    state.synchronize(updated).expect("synchronize");
    render_search_inputs(&context, &style, &mut state);
    assert_updated_inputs(&state, &mode_key, &include_key, &exclude_key);
}

#[test]
fn file_projection_validation_rejects_duplicate_targets() {
    let target = KucDialogTarget::from_opaque_bytes(b"same");
    let item = |label: &str, target: KucDialogTarget| {
        super::super::super::super::model::FileSelectionItem {
            target,
            label: label.into(),
            depth: 0,
            navigable: false,
            selectable: true,
            disabled: false,
        }
    };
    let result = SelectionDialogProjectionLease::new(
        1,
        "Files",
        controls(),
        SelectionDialogProjection::File(FileSelectionProjection {
            items: vec![item("one", target.clone()), item("two", target)],
            failure: None,
        }),
    );
    assert!(matches!(
        result,
        Err(super::super::super::super::model::SelectionDialogProjectionError::DuplicateTarget)
    ));
}

pub(super) fn render_search_inputs(
    context: &egui::Context,
    style: &TextCommandSurfaceStyle,
    state: &mut SelectionDialogRetainedState,
) {
    let mut result = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        let mut search = match state.lease.projection.clone() {
            SelectionDialogProjection::Search(search) => search,
            SelectionDialogProjection::File(_) => unreachable!(),
        };
        result = Some(state.search(
            ui,
            &mut search,
            style,
            true,
            &mut Vec::new(),
            &mut Vec::new(),
        ));
    });
    output.textures_delta.clear();
    result.expect("search rendered").expect("valid search");
}
