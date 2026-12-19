use super::*;

#[test]
fn selection_dialog_history_delete_removes_the_clicked_history_row() {
    let mode_target = KucDialogTarget::from_opaque_bytes(b"mode");
    let history_target = KucDialogTarget::from_opaque_bytes(b"history");
    let lease = search_lease(
        controls(),
        mode_with_history(mode_target.clone(), history_target.clone()),
    );
    let (context, mut state, style) = dialog_state(lease);

    let (initial, _) = frame(&context, &mut state, &style, Vec::new());
    let delete = accesskit_node(&initial, "Delete");
    let (_, dialog) = frame(&context, &mut state, &style, vec![accesskit_click(delete)]);

    assert!(matches!(
        dialog.events.as_slice(),
        [event] if matches!(&event.operation, SelectionDialogOperation::HistoryDeleted { mode, target } if mode == &mode_target && target == &history_target)
    ));
    assert!(matches!(
        &state.lease.projection,
        SelectionDialogProjection::Search(search) if search.modes[0].history.is_empty()
    ));
}

#[test]
fn selection_dialog_history_clear_removes_all_history_after_the_real_click() {
    let mode_target = KucDialogTarget::from_opaque_bytes(b"mode");
    let lease = search_lease(
        controls(),
        mode_with_history(
            mode_target.clone(),
            KucDialogTarget::from_opaque_bytes(b"history"),
        ),
    );
    let (context, mut state, style) = dialog_state(lease);

    let (initial, _) = frame(&context, &mut state, &style, Vec::new());
    let clear = accesskit_node(&initial, "Clear");
    let (_, dialog) = frame(&context, &mut state, &style, vec![accesskit_click(clear)]);

    assert!(matches!(
        dialog.events.as_slice(),
        [event] if matches!(&event.operation, SelectionDialogOperation::HistoryCleared { mode } if mode == &mode_target)
    ));
    assert!(matches!(
        &state.lease.projection,
        SelectionDialogProjection::Search(search) if search.modes[0].history.is_empty()
    ));
}

#[test]
fn selection_dialog_keyboard_navigation_scrolls_the_new_result_selection_into_view() {
    let first = KucDialogTarget::from_opaque_bytes(b"first");
    let second = KucDialogTarget::from_opaque_bytes(b"second");
    let mode = SearchResultMode {
        target: KucDialogTarget::from_opaque_bytes(b"mode"),
        label: "All".into(),
        query: String::new(),
        include: None,
        exclude: None,
        options: Vec::new(),
        history: Vec::new(),
        results: vec![
            row(first.clone(), "First result"),
            row(second.clone(), "Second result"),
        ],
        searched: true,
    };
    let (context, mut state, style) = dialog_state(search_lease(controls(), mode));
    state.selected = Some(first);

    let (_, dialog) = frame(
        &context,
        &mut state,
        &style,
        vec![key_press(egui::Key::ArrowDown)],
    );

    assert!(dialog.events.is_empty());
    assert_eq!(state.selected, Some(second));
}

pub(super) fn mode_with_history(
    mode_target: KucDialogTarget,
    history_target: KucDialogTarget,
) -> SearchResultMode {
    SearchResultMode {
        target: mode_target,
        label: "All".into(),
        query: String::new(),
        include: None,
        exclude: None,
        options: Vec::new(),
        history: vec![row(history_target, "Recent query")],
        results: Vec::new(),
        searched: false,
    }
}

pub(super) fn row(target: KucDialogTarget, label: &str) -> SearchResultRow {
    SearchResultRow {
        target,
        label: label.into(),
        auxiliary_label: None,
        snippet: None,
        highlights: Vec::new(),
        disabled: false,
    }
}

pub(super) fn dialog_state(
    lease: super::super::super::super::model::SelectionDialogProjectionLease,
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

pub(super) fn key_press(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

pub(super) fn accesskit_click(node: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: node,
        data: None,
    })
}
