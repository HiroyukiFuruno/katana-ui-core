use super::*;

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

pub(super) fn history_presentation(
    value: &str,
    selection: usize,
) -> EguiTextCommandSurfacePresentation {
    let mut presentation = presentation();
    presentation.text.value = value.to_string();
    presentation.text.selection_start = selection;
    presentation.text.selection_end = selection;
    presentation
}

pub(super) fn attach_history(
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

pub(super) fn history_key(shift: bool) -> egui::Event {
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
