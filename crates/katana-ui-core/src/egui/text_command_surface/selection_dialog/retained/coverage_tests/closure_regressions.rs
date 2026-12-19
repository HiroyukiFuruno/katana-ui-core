use super::super::super::model::{
    FileSelectionItem, KucDialogTarget, SearchResultMode, SearchResultRow,
    SelectionDialogOperation, SelectionDialogProjection, SelectionDialogProjectionLease,
};

use super::super::{HistoryTraversal, SelectionDialogOutput, SelectionDialogRetainedState};

use super::{controls, file_lease, search_lease};

use crate::egui::text_command_surface::TextCommandSurfaceStyle;

use crate::text_raster::{PlatformTextRasterConfig, PlatformTextRasterResources};

const SCREEN_SIZE: egui::Vec2 = egui::vec2(800.0, 600.0);

#[test]
fn selection_dialog_closure_cancel_restores_an_existing_focus_owner() {
    let lease = file_lease(controls(), Vec::new());
    let (context, mut state, style) = dialog_state(lease);
    state.restore_focus = Some(egui::Id::unique("selection.dialog.previous-focus"));

    let (initial, _) = frame(&context, &mut state, &style, Vec::new()).expect("initial dialog");
    let cancel = accesskit_button(&initial, "Cancel");
    let (_, dialog) = frame(&context, &mut state, &style, vec![accesskit_click(cancel)])
        .expect("cancel dialog frame");

    assert!(matches!(
        dialog.events.as_slice(),
        [event] if matches!(event.operation, SelectionDialogOperation::Cancelled)
    ));
    assert!(!state.is_open());
}

fn file_item(target: KucDialogTarget, label: &str) -> FileSelectionItem {
    FileSelectionItem {
        target,
        label: label.into(),
        depth: 0,
        navigable: false,
        selectable: true,
        disabled: false,
    }
}

fn frame(
    context: &egui::Context,
    state: &mut SelectionDialogRetainedState,
    style: &TextCommandSurfaceStyle,
    events: Vec<egui::Event>,
) -> Result<(egui::FullOutput, SelectionDialogOutput), String> {
    let mut dialog = None;
    let mut output = context.run_ui(raw_input(events), |ui| {
        dialog = Some(state.show(ui.ctx(), style));
    });
    output.textures_delta.clear();
    dialog.expect("dialog frame ran").map(|dialog| {
        (
            output,
            dialog.expect("dialog remains visible for this frame"),
        )
    })
}

fn render(
    context: &egui::Context,
    state: &mut SelectionDialogRetainedState,
    style: &TextCommandSurfaceStyle,
    events: Vec<egui::Event>,
) -> Result<Option<SelectionDialogOutput>, String> {
    let mut result = None;
    let mut output = context.run_ui(raw_input(events), |ui| {
        result = Some(state.show(ui.ctx(), style));
    });
    output.textures_delta.clear();
    result.expect("dialog frame ran")
}

fn raw_input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN_SIZE)),
        events,
        ..egui::RawInput::default()
    }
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

#[path = "closure_regressions/dialog_closure_selection.rs"]
mod dialog_closure_selection;
use dialog_closure_selection::dialog_state;
