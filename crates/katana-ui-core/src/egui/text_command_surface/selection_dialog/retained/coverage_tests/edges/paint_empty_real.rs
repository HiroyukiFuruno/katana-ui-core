use super::*;

#[test]
fn empty_file_failure_message_is_rejected_by_real_paint() {
    let lease = SelectionDialogProjectionLease::new(
        1,
        "Files",
        controls(),
        SelectionDialogProjection::File(FileSelectionProjection {
            items: Vec::new(),
            failure: Some(String::new()),
        }),
    )
    .expect("valid file lease");
    show_rejects(lease);
}

#[test]
fn file_failure_emits_one_failed_event_when_paint_succeeds() {
    let lease = SelectionDialogProjectionLease::new(
        1,
        "Files",
        controls(),
        SelectionDialogProjection::File(FileSelectionProjection {
            items: Vec::new(),
            failure: Some("permission denied".into()),
        }),
    )
    .expect("valid file lease");
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(lease, &resources);
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let (mut output, dialog) = context_with_input(egui::RawInput::default(), &mut state, &style);
    output.textures_delta.clear();

    assert!(matches!(
        dialog.events.as_slice(),
        [event] if matches!(&event.operation, super::super::super::super::model::SelectionDialogOperation::Failed { message } if message == "permission denied")
    ));

    let (mut output, second) = context_with_input(egui::RawInput::default(), &mut state, &style);
    output.textures_delta.clear();
    assert!(second.events.is_empty());
}

#[test]
fn empty_search_controls_and_labels_propagate_real_paint_errors() {
    let mut search_control = controls();
    search_control.search.clear();
    show_rejects(search_lease(
        search_control,
        SearchResultMode {
            target: KucDialogTarget::from_opaque_bytes(b"search"),
            label: "All".into(),
            query: String::new(),
            include: None,
            exclude: None,
            options: Vec::new(),
            history: Vec::new(),
            results: Vec::new(),
            searched: false,
        },
    ));

    let mut empty_control = controls();
    empty_control.empty.clear();
    show_rejects(search_lease(
        empty_control,
        SearchResultMode {
            target: KucDialogTarget::from_opaque_bytes(b"empty"),
            label: "All".into(),
            query: String::new(),
            include: None,
            exclude: None,
            options: Vec::new(),
            history: Vec::new(),
            results: Vec::new(),
            searched: true,
        },
    ));
}

#[test]
fn empty_search_history_and_result_labels_propagate_real_paint_errors() {
    show_rejects(search_lease(
        controls(),
        SearchResultMode {
            target: KucDialogTarget::from_opaque_bytes(b"history-label"),
            label: "All".into(),
            query: String::new(),
            include: None,
            exclude: None,
            options: Vec::new(),
            history: vec![SearchResultRow {
                target: KucDialogTarget::from_opaque_bytes(b"history-row"),
                label: String::new(),
                auxiliary_label: None,
                snippet: None,
                highlights: Vec::new(),
                disabled: false,
            }],
            results: Vec::new(),
            searched: false,
        },
    ));
    show_rejects(search_lease(
        controls(),
        mode_with_row(SearchResultRow {
            target: KucDialogTarget::from_opaque_bytes(b"result-label"),
            label: String::new(),
            auxiliary_label: None,
            snippet: None,
            highlights: Vec::new(),
            disabled: false,
        }),
    ));
}

#[test]
fn initial_show_preserves_an_existing_restore_focus_owner() {
    let lease = file_lease(controls(), Vec::new());
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(lease, &resources);
    let owner = egui::Id::unique("coverage.focus.owner");
    state.restore_focus = Some(owner);
    state.mounted = false;
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let (mut output, dialog) = context_with_input(egui::RawInput::default(), &mut state, &style);
    output.textures_delta.clear();
    assert!(dialog.events.is_empty());
    assert_eq!(state.restore_focus, Some(owner));
    assert!(state.mounted);
}

pub(super) fn context_with_input(
    input: egui::RawInput,
    state: &mut SelectionDialogRetainedState,
    style: &TextCommandSurfaceStyle,
) -> (egui::FullOutput, super::super::super::SelectionDialogOutput) {
    let context = egui::Context::default();
    let mut result = None;
    let output = context.run_ui(input, |ui| {
        result = Some(state.show(ui.ctx(), style));
    });
    let dialog = result
        .expect("dialog was shown")
        .expect("file dialog frame")
        .expect("open dialog output");
    (output, dialog)
}
