use super::super::super::model::{
    FileSelectionItem, KucDialogTarget, SearchModePresentation, SearchResultMode, SearchResultRow,
    SelectionDialogOperation,
};
use super::super::{SelectionDialogOutput, SelectionDialogRetainedState};
use super::{controls, file_lease, search_lease};
use crate::egui::text_command_surface::TextCommandSurfaceStyle;
use crate::text_raster::{PlatformTextRasterConfig, PlatformTextRasterResources};

const SCREEN_SIZE: egui::Vec2 = egui::vec2(800.0, 600.0);

#[test]
fn selection_dialog_navigable_only_file_row_emits_navigation_without_closing() {
    let target = KucDialogTarget::from_opaque_bytes(b"folder");
    let lease = file_lease(
        controls(),
        vec![FileSelectionItem {
            target: target.clone(),
            label: "Folder".into(),
            depth: 0,
            navigable: true,
            selectable: false,
            disabled: false,
        }],
    );
    let (context, mut state, style) = dialog_state(lease);

    let (initial, _) = frame(&context, &mut state, &style, Vec::new());
    let folder = accesskit_node(&initial, "Folder");
    let (_, dialog) = frame(&context, &mut state, &style, vec![accesskit_click(folder)]);

    assert!(matches!(
        dialog.events.as_slice(),
        [event] if matches!(&event.operation, SelectionDialogOperation::Navigated { target: actual } if actual == &target)
    ));
    assert!(state.is_open());
}

#[test]
fn selection_dialog_search_button_keeps_the_history_heading_and_emits_search() {
    let mode_target = KucDialogTarget::from_opaque_bytes(b"mode");
    let mut dialog_controls = controls();
    dialog_controls.search = "Run search".into();
    let lease = search_lease(
        dialog_controls,
        SearchResultMode {
            target: mode_target.clone(),
            label: "All".into(),
            query: String::new(),
            include: None,
            exclude: None,
            options: Vec::new(),
            history: vec![history_row()],
            results: Vec::new(),
            searched: false,
        },
    )
    .search_mode_presentation(
        mode_target.clone(),
        SearchModePresentation::new().history_heading("Recent searches"),
    )
    .expect("search presentation");
    let (context, mut state, style) = dialog_state(lease);

    let (initial, _) = frame(&context, &mut state, &style, Vec::new());
    let _heading = accesskit_node(&initial, "Recent searches");
    let search = accesskit_node(&initial, "Run search");
    let (_, dialog) = frame(&context, &mut state, &style, vec![accesskit_click(search)]);

    assert!(matches!(
        dialog.events.as_slice(),
        [event] if matches!(&event.operation, SelectionDialogOperation::SearchRequested { mode } if mode == &mode_target)
    ));
}

#[test]
fn selection_dialog_mode_click_emits_mode_changed() {
    let first = KucDialogTarget::from_opaque_bytes(b"first-mode");
    let second = KucDialogTarget::from_opaque_bytes(b"second-mode");
    let lease = search_lease(
        controls(),
        SearchResultMode {
            target: first.clone(),
            label: "All".into(),
            query: String::new(),
            include: None,
            exclude: None,
            options: Vec::new(),
            history: Vec::new(),
            results: Vec::new(),
            searched: false,
        },
    );
    let mut lease = lease;
    if let super::super::super::model::SelectionDialogProjection::Search(search) =
        &mut lease.projection
    {
        search.modes.push(SearchResultMode {
            target: second.clone(),
            label: "Files".into(),
            query: String::new(),
            include: None,
            exclude: None,
            options: Vec::new(),
            history: Vec::new(),
            results: Vec::new(),
            searched: false,
        });
    }
    let (context, mut state, style) = dialog_state(lease);
    let (initial, _) = frame(&context, &mut state, &style, Vec::new());
    let mode = accesskit_node(&initial, "Files");
    let (_, dialog) = frame(&context, &mut state, &style, vec![accesskit_click(mode)]);

    assert!(matches!(
        dialog.events.as_slice(),
        [event] if matches!(&event.operation, SelectionDialogOperation::ModeChanged { mode: actual } if actual == &second)
    ));
}

fn history_row() -> SearchResultRow {
    SearchResultRow {
        target: KucDialogTarget::from_opaque_bytes(b"history"),
        label: "Recent query".into(),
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
