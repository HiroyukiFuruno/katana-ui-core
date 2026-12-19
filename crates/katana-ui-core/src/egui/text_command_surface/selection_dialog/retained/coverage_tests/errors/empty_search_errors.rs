use super::*;

#[test]
fn file_helpers_propagate_empty_label_and_control_errors() {
    let target = KucDialogTarget::from_opaque_bytes(b"file");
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
    show_rejects(file_lease(controls(), vec![item("", target.clone())]));
    let mut select = controls();
    select.select.clear();
    show_rejects(file_lease(select, vec![item("file", target.clone())]));
    let mut cancel = controls();
    cancel.cancel.clear();
    show_rejects(file_lease(cancel, Vec::new()));
}

#[test]
fn search_helpers_propagate_empty_option_auxiliary_snippet_and_history_controls() {
    show_rejects(search_lease(
        controls(),
        SearchResultMode {
            target: KucDialogTarget::from_opaque_bytes(b"empty-mode"),
            label: String::new(),
            query: String::new(),
            include: None,
            exclude: None,
            options: Vec::new(),
            history: Vec::new(),
            results: Vec::new(),
            searched: false,
        },
    ));
    let row = |auxiliary_label, snippet| SearchResultRow {
        target: KucDialogTarget::from_opaque_bytes(b"row"),
        label: "result".into(),
        auxiliary_label,
        snippet,
        highlights: Vec::new(),
        disabled: false,
    };
    show_rejects(search_lease(
        controls(),
        mode_with_row(row(Some(String::new()), None)),
    ));
    show_rejects(search_lease(
        controls(),
        mode_with_row(row(None, Some(String::new()))),
    ));
}

#[test]
fn empty_search_option_label_propagates_real_paint_errors() {
    show_rejects(search_lease(
        controls(),
        SearchResultMode {
            target: KucDialogTarget::from_opaque_bytes(b"option-mode"),
            label: "All".into(),
            query: String::new(),
            include: None,
            exclude: None,
            options: vec![SearchResultOption {
                target: KucDialogTarget::from_opaque_bytes(b"option"),
                label: String::new(),
                enabled: true,
                selected: false,
            }],
            history: Vec::new(),
            results: Vec::new(),
            searched: false,
        },
    ));
}

#[test]
fn empty_search_history_controls_propagate_real_paint_errors() {
    let history = SearchResultRow {
        target: KucDialogTarget::from_opaque_bytes(b"history"),
        label: "history".into(),
        auxiliary_label: None,
        snippet: None,
        highlights: Vec::new(),
        disabled: false,
    };
    let mut delete = controls();
    delete.delete_history.clear();
    show_rejects(search_lease(
        delete,
        SearchResultMode {
            target: KucDialogTarget::from_opaque_bytes(b"history-mode"),
            label: "All".into(),
            query: String::new(),
            include: None,
            exclude: None,
            options: Vec::new(),
            history: vec![history],
            results: Vec::new(),
            searched: false,
        },
    ));
    let mut clear = controls();
    clear.clear_history.clear();
    show_rejects(search_lease(
        clear,
        SearchResultMode {
            target: KucDialogTarget::from_opaque_bytes(b"clear-mode"),
            label: "All".into(),
            query: String::new(),
            include: None,
            exclude: None,
            options: Vec::new(),
            history: vec![SearchResultRow {
                target: KucDialogTarget::from_opaque_bytes(b"clear-history"),
                label: "history".into(),
                auxiliary_label: None,
                snippet: None,
                highlights: Vec::new(),
                disabled: false,
            }],
            results: Vec::new(),
            searched: false,
        },
    ));
}

#[test]
fn search_filter_input_completes_include_branch() {
    let lease = search_lease(
        controls(),
        SearchResultMode {
            target: KucDialogTarget::from_opaque_bytes(b"filter-valid"),
            label: "All".into(),
            query: "query".into(),
            include: Some("scope".into()),
            exclude: None,
            options: Vec::new(),
            history: Vec::new(),
            results: Vec::new(),
            searched: false,
        },
    );
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(lease, &resources);
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let context = egui::Context::default();
    let mut result = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(state.show(ui.ctx(), &style));
    });
    output.textures_delta.clear();
    assert!(result.expect("dialog should be shown").is_ok());
}
