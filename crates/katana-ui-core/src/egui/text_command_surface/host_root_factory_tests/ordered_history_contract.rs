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

impl KucOrderedHistoryPort for HistoryPort {
    fn resolve(
        &mut self,
        request: KucOrderedHistoryRequest,
    ) -> Result<Option<KucOrderedHistoryResponse>, KucOrderedHistoryPortError> {
        self.requests
            .borrow_mut()
            .push((request.operation(), request.delivery()));
        if self.stale {
            return Err(KucOrderedHistoryPortError::StaleRequest);
        }
        Ok(self.response.take())
    }
}

fn history_presentation(value: &str, selection: usize) -> EguiTextCommandSurfacePresentation {
    let mut presentation = presentation();
    presentation.text.value = value.to_string();
    presentation.text.selection_start = selection;
    presentation.text.selection_end = selection;
    presentation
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

fn attach_history(
    root: &mut EguiTextCommandSurfaceHostRoot,
    response: KucOrderedHistoryResponse,
    requests: Rc<RefCell<Vec<(TextSurfaceHistoryOperation, KucOrderedHistoryDelivery)>>>,
    stale: bool,
) {
    root.synchronize_with_lease(
        EguiTextCommandSurfaceHostProjectionLease::new(
            token(2, history_presentation("before", "before".len())),
            |_| Ok(None),
        )
        .with_ordered_history_port(Box::new(HistoryPort {
            response: Some(response),
            requests,
            stale,
        })),
    )
    .expect("history lease");
}

fn history_key(shift: bool) -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Z,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers {
            command: true,
            shift,
            ..egui::Modifiers::NONE
        },
    }
}

#[test]
fn ordered_history_applies_undo_or_redo_before_text_in_the_same_raw_input() {
    for (operation, shift) in [
        (TextSurfaceHistoryOperation::Undo, false),
        (TextSurfaceHistoryOperation::Redo, true),
    ] {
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
            vec![history_key(shift), egui::Event::Text("!".into())],
            false,
        );

        assert_document_value(&full, "!restored");
        let requests = requests.borrow();
        assert_eq!(requests.len(), 1, "{operation:?}");
        assert_eq!(requests[0].0, operation, "{operation:?}");
    }
}

#[test]
fn stale_history_response_is_rejected_without_blocking_later_text() {
    let (mut root, snapshot, context) = focused_root("restored");
    let requests = Rc::new(RefCell::new(Vec::new()));
    attach_history(
        &mut root,
        KucOrderedHistoryResponse::new(
            history_presentation("restored", 0).text,
            snapshot.restore_request(),
        ),
        Rc::clone(&requests),
        true,
    );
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
fn ordered_history_response_rejects_reuse() {
    let (root, snapshot, _context) = focused_root("restored");
    let mut response = KucOrderedHistoryResponse::new(
        history_presentation("restored", 0).text,
        snapshot.restore_request(),
    );

    assert!(response.take_once().is_ok());
    assert!(matches!(
        response.take_once(),
        Err(KucOrderedHistoryPortError::ResponseReused)
    ));
    drop(root);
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
fn inapplicable_ordered_history_selection_is_consumed_without_syncing_presentation() {
    let (mut root, snapshot, context) = focused_root("restored");
    let requests = Rc::new(RefCell::new(Vec::new()));
    attach_history(
        &mut root,
        KucOrderedHistoryResponse::new(
            history_presentation("different-document", 0).text,
            snapshot.restore_request(),
        ),
        Rc::clone(&requests),
        false,
    );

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
