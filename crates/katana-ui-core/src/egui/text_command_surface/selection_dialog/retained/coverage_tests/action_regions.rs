use super::super::super::model::{
    KucDialogTarget, SearchResultMode, SearchResultRow, SelectionDialogOperation,
    SelectionDialogProjection,
};
use super::super::super::search_model::SearchResultOption;
use super::super::{SelectionDialogOutput, SelectionDialogRetainedState};
use super::{controls, search_lease};
use crate::egui::text_command_surface::TextCommandSurfaceStyle;
use crate::text_raster::{PlatformTextRasterConfig, PlatformTextRasterResources};

const SCREEN_SIZE: egui::Vec2 = egui::vec2(800.0, 600.0);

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

#[test]
fn selection_dialog_filter_text_changes_emit_include_and_exclude_events() {
    assert_filter_change(
        true,
        "Include",
        "include-value",
        |operation| matches!(operation, SelectionDialogOperation::IncludeChanged { value, .. } if value == "include-value"),
    );
    assert_filter_change(
        false,
        "Exclude",
        "exclude-value",
        |operation| matches!(operation, SelectionDialogOperation::ExcludeChanged { value, .. } if value == "exclude-value"),
    );
}

#[test]
fn selection_dialog_option_toggle_emits_option_changed_after_the_real_click() {
    let option_target = KucDialogTarget::from_opaque_bytes(b"option");
    let mode = SearchResultMode {
        target: KucDialogTarget::from_opaque_bytes(b"mode"),
        label: "All".into(),
        query: String::new(),
        include: None,
        exclude: None,
        options: vec![SearchResultOption {
            target: option_target.clone(),
            label: "Case sensitive".into(),
            enabled: true,
            selected: false,
        }],
        history: Vec::new(),
        results: Vec::new(),
        searched: false,
    };
    let (context, mut state, style) = dialog_state(search_lease(controls(), mode));

    let (initial, _) = frame(&context, &mut state, &style, Vec::new());
    let option = accesskit_node(&initial, "Case sensitive");
    let (_, dialog) = frame(&context, &mut state, &style, vec![accesskit_click(option)]);

    assert!(matches!(
        dialog.events.as_slice(),
        [event] if matches!(&event.operation, SelectionDialogOperation::OptionChanged { option, selected, .. } if option == &option_target && *selected)
    ));
}

fn assert_filter_change(
    include: bool,
    label: &str,
    text: &str,
    matches_event: impl Fn(&SelectionDialogOperation) -> bool,
) {
    let mode = SearchResultMode {
        target: KucDialogTarget::from_opaque_bytes(b"mode"),
        label: "All".into(),
        query: String::new(),
        include: include.then(String::new),
        exclude: (!include).then(String::new),
        options: Vec::new(),
        history: Vec::new(),
        results: Vec::new(),
        searched: false,
    };
    let (context, mut state, style) = dialog_state(search_lease(controls(), mode));

    let (initial, _) = frame(&context, &mut state, &style, Vec::new());
    let field = accesskit_node(&initial, label);
    let _ = frame(&context, &mut state, &style, vec![accesskit_click(field)]);
    let (_, dialog) = frame(
        &context,
        &mut state,
        &style,
        vec![egui::Event::Text(text.into())],
    );

    assert!(
        dialog
            .events
            .iter()
            .any(|event| matches_event(&event.operation))
    );
}

fn mode_with_history(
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

fn row(target: KucDialogTarget, label: &str) -> SearchResultRow {
    SearchResultRow {
        target,
        label: label.into(),
        auxiliary_label: None,
        snippet: None,
        highlights: Vec::new(),
        disabled: false,
    }
}

fn dialog_state(
    lease: super::super::super::model::SelectionDialogProjectionLease,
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

fn frame(
    context: &egui::Context,
    state: &mut SelectionDialogRetainedState,
    style: &TextCommandSurfaceStyle,
    events: Vec<egui::Event>,
) -> (egui::FullOutput, SelectionDialogOutput) {
    let mut dialog = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN_SIZE)),
            events,
            ..egui::RawInput::default()
        },
        |ui| dialog = Some(state.show(ui.ctx(), style)),
    );
    output.textures_delta.clear();
    (
        output,
        dialog
            .expect("dialog frame ran")
            .expect("dialog rendering succeeds")
            .expect("dialog remains visible"),
    )
}

fn key_press(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn accesskit_node(output: &egui::FullOutput, label: &str) -> egui::accesskit::NodeId {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some(label)).then_some(*id))
        })
        .expect("dialog control has an accessibility node")
}

fn accesskit_click(node: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: node,
        data: None,
    })
}
