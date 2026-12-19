use super::*;

#[test]
fn selection_dialog_closure_synchronize_preserves_nonempty_matching_history() {
    let mode_target = KucDialogTarget::from_opaque_bytes(b"mode");
    let mode = search_mode(
        mode_target.clone(),
        vec![history_row(b"history", "matching history")],
        Vec::new(),
    );
    let old = search_lease(controls(), mode.clone());
    let mut next = search_lease(controls(), mode);
    next.revision = 2;
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(old, &resources);
    state.history_traversal = Some(HistoryTraversal {
        draft: "draft before history navigation".into(),
        index: 0,
    });

    assert_eq!(state.synchronize(next), Ok(true));
    assert!(matches!(
        state.history_traversal,
        Some(HistoryTraversal { ref draft, index: 0 }) if draft == "draft before history navigation"
    ));
}

#[test]
fn selection_dialog_closure_arrow_navigation_replaces_a_known_file_selection() {
    let first = KucDialogTarget::from_opaque_bytes(b"first");
    let second = KucDialogTarget::from_opaque_bytes(b"second");
    let lease = file_lease(
        controls(),
        vec![
            file_item(first.clone(), "First"),
            file_item(second.clone(), "Second"),
        ],
    );
    let (context, mut state, style) = dialog_state(lease);
    state.selected = Some(first);

    let (_, dialog) = frame(
        &context,
        &mut state,
        &style,
        vec![key_press(egui::Key::ArrowDown)],
    )
    .expect("open dialog frame");

    assert!(dialog.events.is_empty());
    assert_eq!(state.selected, Some(second));
}

#[test]
fn selection_dialog_closure_missing_active_mode_rejects_the_real_dialog_frame() {
    let mode_target = KucDialogTarget::from_opaque_bytes(b"mode");
    let lease = search_lease(controls(), search_mode(mode_target, Vec::new(), Vec::new()));
    let (context, mut state, style) = dialog_state(lease);
    if let SelectionDialogProjection::Search(search) = &mut state.lease.projection {
        search.active_mode = KucDialogTarget::from_opaque_bytes(b"absent");
    }

    let result = render(&context, &mut state, &style, Vec::new());

    assert!(matches!(result, Err(message) if message == "active dialog mode is absent"));
}

#[test]
fn selection_dialog_closure_enter_selects_the_current_enabled_result() {
    let mode_target = KucDialogTarget::from_opaque_bytes(b"mode");
    let result_target = KucDialogTarget::from_opaque_bytes(b"result");
    let lease = search_lease(
        controls(),
        search_mode(
            mode_target.clone(),
            Vec::new(),
            vec![SearchResultRow {
                target: result_target.clone(),
                label: "Enabled result".into(),
                auxiliary_label: None,
                snippet: None,
                highlights: Vec::new(),
                disabled: false,
            }],
        ),
    );
    let (context, mut state, style) = dialog_state(lease);
    state.selected = Some(result_target.clone());
    let _ = frame(&context, &mut state, &style, Vec::new()).expect("initial dialog frame");

    let (_, dialog) = frame(
        &context,
        &mut state,
        &style,
        vec![key_press(egui::Key::Enter)],
    )
    .expect("enter dialog frame");

    assert!(matches!(
        dialog.events.as_slice(),
        [event] if matches!(&event.operation, SelectionDialogOperation::ResultSelected { mode, target } if mode == &mode_target && target == &result_target)
    ));
}

pub(super) fn search_mode(
    target: KucDialogTarget,
    history: Vec<SearchResultRow>,
    results: Vec<SearchResultRow>,
) -> SearchResultMode {
    SearchResultMode {
        target,
        label: "All".into(),
        query: String::new(),
        include: None,
        exclude: None,
        options: Vec::new(),
        history,
        results,
        searched: false,
    }
}

pub(super) fn history_row(target: &[u8], label: &str) -> SearchResultRow {
    SearchResultRow {
        target: KucDialogTarget::from_opaque_bytes(target),
        label: label.into(),
        auxiliary_label: None,
        snippet: None,
        highlights: Vec::new(),
        disabled: false,
    }
}

pub(super) fn dialog_state(
    lease: SelectionDialogProjectionLease,
) -> (
    egui::Context,
    SelectionDialogRetainedState,
    TextCommandSurfaceStyle,
) {
    let context = egui::Context::default();
    context.enable_accesskit();
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    (
        context,
        SelectionDialogRetainedState::new(lease, &resources),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
}
