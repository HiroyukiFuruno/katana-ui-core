use super::*;

use crate::egui::text_command_surface::{
    KucOrderedHistoryDelivery, KucOrderedHistoryPort, KucOrderedHistoryPortError,
    KucOrderedHistoryRequest, KucOrderedHistoryResponse,
};

use crate::text_surface::{
    TextSurfaceFocusRequest, TextSurfaceFocusRequestToken, TextSurfaceHistoryOperation,
};

use std::cell::RefCell;

use std::rc::Rc;

const VIEWPORT_SIZE: egui::Vec2 = egui::vec2(320.0, 180.0);

struct HistoryPort {
    response: Option<KucOrderedHistoryResponse>,
    requests: Rc<RefCell<Vec<(TextSurfaceHistoryOperation, KucOrderedHistoryDelivery)>>>,
    stale: bool,
}

fn token(
    revision: u64,
    presentation: EguiTextCommandSurfacePresentation,
) -> EguiTextCommandSurfacePresentationToken {
    EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"ordered-history",
        presentation,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token")
}

fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
    discard_first_pass: bool,
) -> egui::FullOutput {
    let mut passes = 0;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT_SIZE)),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            root.show(ui).expect("root frame");
            if discard_first_pass && passes == 0 {
                ui.ctx().request_discard("ordered history retry");
            }
            passes += 1;
        },
    );
    output.textures_delta.clear();
    if discard_first_pass {
        assert_eq!(passes, 2, "egui must retry a discarded input pass");
    }
    output
}

fn focused_root(
    value: &str,
) -> (
    EguiTextCommandSurfaceHostRoot,
    KucUiSelectionSnapshot,
    egui::Context,
) {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut presentation = history_presentation(value, 0);
    presentation.text.focus_request = Some(TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new("ordered-history-initial-focus"),
        true,
    ));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain(token(1, presentation))
        .expect("root");
    frame(&context, &mut root, Vec::new(), false);
    frame(&context, &mut root, Vec::new(), false);
    let snapshot = root
        .ui_selection_before_input()
        .snapshot()
        .expect("focused snapshot")
        .clone();
    (root, snapshot, context)
}

#[test]
fn consumed_ordered_history_response_is_ignored_without_blocking_later_text() {
    let (mut root, snapshot, context) = focused_root("restored");
    let requests = Rc::new(RefCell::new(Vec::new()));
    let mut response = KucOrderedHistoryResponse::new(
        history_presentation("restored", 0).text,
        snapshot.restore_request(),
    );
    assert!(response.take_once().is_ok());
    attach_history(&mut root, response, Rc::clone(&requests), false);

    let full = frame(
        &context,
        &mut root,
        vec![history_key(false), egui::Event::Text("!".into())],
        false,
    );

    assert_document_value(&full, "before!");
    assert_eq!(requests.borrow().len(), 1);
}

#[test]
fn discarded_history_pass_resolves_once_and_does_not_apply_twice() {
    let (mut root, snapshot, context) = focused_root("restored");
    let requests = Rc::new(RefCell::new(Vec::new()));
    attach_history(
        &mut root,
        KucOrderedHistoryResponse::new(
            history_presentation("restored", 0).text,
            snapshot.restore_request(),
        ),
        Rc::clone(&requests),
        false,
    );
    let full = frame(
        &context,
        &mut root,
        vec![history_key(false), egui::Event::Text("!".into())],
        true,
    );

    assert_eq!(requests.borrow().len(), 1);
    assert_document_value(&full, "!restored");
}

fn assert_document_value(full: &egui::FullOutput, expected: &str) {
    let tree = full
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("public AX tree");
    assert!(
        tree.nodes.iter().any(|(_, node)| matches!(
            node.role(),
            egui::accesskit::Role::TextInput | egui::accesskit::Role::MultilineTextInput
        ) && node.value() == Some(expected)),
        "expected document value {expected:?}"
    );
}

#[path = "ordered_history_contract/history_ordered_presentation.rs"]
mod history_ordered_presentation;
use history_ordered_presentation::{attach_history, history_key, history_presentation};
