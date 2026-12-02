use super::super::super::model::{
    FileSelectionItem, KucDialogTarget, SearchResultMode, SearchResultRow,
    SelectionDialogOperation, SelectionDialogProjection,
};
use super::super::{SelectionDialogOutput, SelectionDialogRetainedState};
use super::{controls, file_lease, search_lease};
use crate::egui::text_command_surface::TextCommandSurfaceStyle;
use crate::text_raster::{PlatformTextRasterConfig, PlatformTextRasterResources};

const SCREEN_SIZE: egui::Vec2 = egui::vec2(800.0, 600.0);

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
        |ui| {
            dialog = Some(state.show(ui.ctx(), style));
        },
    );
    output.textures_delta.clear();
    (
        output,
        dialog
            .expect("dialog frame ran")
            .expect("dialog rendering succeeds")
            .expect("dialog remains visible for this frame"),
    )
}

fn accesskit_button(output: &egui::FullOutput, label: &str) -> egui::accesskit::NodeId {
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
