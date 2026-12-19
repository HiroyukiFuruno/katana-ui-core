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

#[path = "action_regions/dialog_history_selection.rs"]
mod dialog_history_selection;
use dialog_history_selection::{accesskit_click, dialog_state};
