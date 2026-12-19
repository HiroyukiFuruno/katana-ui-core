use super::*;

#[test]
fn accessibility_selection_of_a_file_emits_file_selected_and_closes() {
    let target = KucDialogTarget::from_opaque_bytes(b"file");
    let lease = file_lease(
        controls(),
        vec![FileSelectionItem {
            target: target.clone(),
            label: "Selectable file".into(),
            depth: 0,
            navigable: false,
            selectable: true,
            disabled: false,
        }],
    );
    let (context, mut state, style) = dialog_state(lease);

    let (initial, _) = frame(&context, &mut state, &style, Vec::new());
    let node = accesskit_button(&initial, "Selectable file");
    let (_, dialog) = frame(&context, &mut state, &style, vec![accesskit_click(node)]);

    assert!(matches!(
        dialog.events.as_slice(),
        [event] if matches!(&event.operation, SelectionDialogOperation::FileSelected { target: actual } if actual == &target)
    ));
    assert!(!state.is_open());
}

#[test]
fn accessibility_select_control_commits_an_existing_file_selection() {
    let target = KucDialogTarget::from_opaque_bytes(b"selected-file");
    let lease = file_lease(
        controls(),
        vec![FileSelectionItem {
            target: target.clone(),
            label: "Selected file".into(),
            depth: 0,
            navigable: false,
            selectable: true,
            disabled: false,
        }],
    );
    let (context, mut state, style) = dialog_state(lease);
    state.selected = Some(target.clone());
    let (initial, _) = frame(&context, &mut state, &style, Vec::new());
    let node = accesskit_button(&initial, "Select");
    let (_, dialog) = frame(&context, &mut state, &style, vec![accesskit_click(node)]);
    assert!(matches!(
        dialog.events.as_slice(),
        [event] if matches!(&event.operation, SelectionDialogOperation::FileSelected { target: actual } if actual == &target)
    ));
    assert!(!state.is_open());
}

#[test]
fn accessibility_selection_of_history_row_updates_query_and_emits_history_selected() {
    let mode_target = KucDialogTarget::from_opaque_bytes(b"mode");
    let history_target = KucDialogTarget::from_opaque_bytes(b"history");
    let lease = search_lease(
        controls(),
        SearchResultMode {
            target: mode_target.clone(),
            label: "All".into(),
            query: String::new(),
            include: None,
            exclude: None,
            options: Vec::new(),
            history: vec![SearchResultRow {
                target: history_target.clone(),
                label: "Recent query".into(),
                auxiliary_label: None,
                snippet: None,
                highlights: Vec::new(),
                disabled: false,
            }],
            results: Vec::new(),
            searched: false,
        },
    );
    let (context, mut state, style) = dialog_state(lease);

    let (initial, _) = frame(&context, &mut state, &style, Vec::new());
    let node = accesskit_button(&initial, "Recent query");
    let (_, dialog) = frame(&context, &mut state, &style, vec![accesskit_click(node)]);

    assert!(matches!(
        dialog.events.as_slice(),
        [event] if matches!(&event.operation, SelectionDialogOperation::HistorySelected { mode, target } if mode == &mode_target && target == &history_target)
    ));
    assert!(matches!(
        &state.lease.projection,
        SelectionDialogProjection::Search(search) if search.modes[0].query == "Recent query"
    ));
}

#[test]
fn accessibility_selection_of_result_emits_result_selected_with_supplemental_content() {
    let mode_target = KucDialogTarget::from_opaque_bytes(b"mode");
    let result_target = KucDialogTarget::from_opaque_bytes(b"result");
    let lease = search_lease(
        controls(),
        SearchResultMode {
            target: mode_target.clone(),
            label: "All".into(),
            query: String::new(),
            include: None,
            exclude: None,
            options: Vec::new(),
            history: Vec::new(),
            results: vec![SearchResultRow {
                target: result_target.clone(),
                label: "Search result".into(),
                auxiliary_label: Some("detail".into()),
                snippet: Some("matching result text".into()),
                highlights: vec![(0, 8)],
                disabled: false,
            }],
            searched: true,
        },
    );
    let (context, mut state, style) = dialog_state(lease);

    let (initial, _) = frame(&context, &mut state, &style, Vec::new());
    let node = accesskit_button(&initial, "Search result");
    let (_, dialog) = frame(&context, &mut state, &style, vec![accesskit_click(node)]);

    assert!(matches!(
        dialog.events.as_slice(),
        [event] if matches!(&event.operation, SelectionDialogOperation::ResultSelected { mode, target } if mode == &mode_target && target == &result_target)
    ));
    assert_eq!(state.selected, Some(result_target));
}
