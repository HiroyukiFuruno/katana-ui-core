use super::super::super::model::{
    FileSelectionItem, KucDialogTarget, SearchResultMode, SearchResultRow,
    SelectionDialogOperation, SelectionDialogProjection,
};
use super::{controls, file_lease, search_lease};
#[path = "selection_actions/support.rs"]
mod support;
use support::*;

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
fn disabled_and_nonselectable_file_rows_do_not_emit_selection() {
    let disabled = KucDialogTarget::from_opaque_bytes(b"disabled-file");
    let nonselectable = KucDialogTarget::from_opaque_bytes(b"nonselectable-file");
    let lease = file_lease(
        controls(),
        vec![
            FileSelectionItem {
                target: disabled.clone(),
                label: "Disabled file".into(),
                depth: 0,
                navigable: false,
                selectable: true,
                disabled: true,
            },
            FileSelectionItem {
                target: nonselectable.clone(),
                label: "Folder row".into(),
                depth: 0,
                navigable: false,
                selectable: false,
                disabled: false,
            },
        ],
    );
    let (context, mut state, style) = dialog_state(lease);
    let (initial, _) = frame(&context, &mut state, &style, Vec::new());
    let disabled_node = accesskit_button(&initial, "Disabled file");
    let (_, disabled_dialog) = frame(
        &context,
        &mut state,
        &style,
        vec![accesskit_click(disabled_node)],
    );
    assert!(disabled_dialog.events.is_empty());
    assert!(state.is_open());

    let (next, _) = frame(&context, &mut state, &style, Vec::new());
    let folder_node = accesskit_button(&next, "Folder row");
    let (_, folder_dialog) = frame(
        &context,
        &mut state,
        &style,
        vec![accesskit_click(folder_node)],
    );
    assert!(folder_dialog.events.is_empty());
    assert!(state.is_open());
}

#[test]
fn file_keyboard_navigation_wraps_from_first_to_last_row() {
    let first = KucDialogTarget::from_opaque_bytes(b"first-file");
    let last = KucDialogTarget::from_opaque_bytes(b"last-file");
    let lease = file_lease(
        controls(),
        vec![
            FileSelectionItem {
                target: first.clone(),
                label: "First".into(),
                depth: 0,
                navigable: false,
                selectable: true,
                disabled: false,
            },
            FileSelectionItem {
                target: last.clone(),
                label: "Last".into(),
                depth: 0,
                navigable: false,
                selectable: true,
                disabled: false,
            },
        ],
    );
    let (context, mut state, style) = dialog_state(lease);
    let (_, _) = frame(
        &context,
        &mut state,
        &style,
        vec![key_press(egui::Key::ArrowDown)],
    );
    assert_eq!(state.selected, Some(first));
    let (_, _) = frame(
        &context,
        &mut state,
        &style,
        vec![key_press(egui::Key::ArrowUp)],
    );
    assert_eq!(state.selected, Some(last));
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
fn history_row_with_a_snippet_keeps_the_history_row_accessible() {
    let mode_target = KucDialogTarget::from_opaque_bytes(b"snippet-mode");
    let history_target = KucDialogTarget::from_opaque_bytes(b"snippet-history");
    let lease = search_lease(
        controls(),
        SearchResultMode {
            target: mode_target,
            label: "All".into(),
            query: String::new(),
            include: None,
            exclude: None,
            options: Vec::new(),
            history: vec![SearchResultRow {
                target: history_target,
                label: "Recent snippet".into(),
                auxiliary_label: None,
                snippet: Some("snippet text".into()),
                highlights: vec![(0, 6)],
                disabled: false,
            }],
            results: Vec::new(),
            searched: false,
        },
    );
    let (context, mut state, style) = dialog_state(lease);

    let (initial, _) = frame(&context, &mut state, &style, Vec::new());
    let _history_row = accesskit_button(&initial, "Recent snippet");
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
