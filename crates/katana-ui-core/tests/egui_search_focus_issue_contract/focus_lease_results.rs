use super::*;

impl KucRootEventBatchForwarder for Forwarder {
    type Error = ();
    fn forward_root_event_batch(
        &mut self,
        _: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), ()> {
        Ok(())
    }
}

pub(super) fn lease(
    revision: u64,
    owner: Rc<RefCell<SearchOwner>>,
) -> EguiTextCommandSurfaceHostProjectionLease {
    lease_with_results(revision, owner, Some(3), Some(0))
}

pub(super) fn lease_with_results(
    revision: u64,
    owner: Rc<RefCell<SearchOwner>>,
    result_count: Option<usize>,
    active_index: Option<usize>,
) -> EguiTextCommandSurfaceHostProjectionLease {
    lease_with_navigation_scope(
        revision,
        owner,
        result_count,
        active_index,
        katana_ui_core::egui::text_command_surface::SearchNavigationFocusScope::QueryFocused,
        ReplaceMode::Hidden,
    )
}

pub(super) fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> (EguiTextCommandSurfaceHostRootFrame, egui::FullOutput) {
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            events,
            ..Default::default()
        },
        |ui| result = Some(root.show(ui).expect("show")),
    );
    output.textures_delta.clear();
    let result = result.expect("frame");
    result.forward_events_once(&mut Forwarder).expect("forward");
    assert!(result.forward_events_once(&mut Forwarder).is_err());
    (result, output)
}

pub(super) fn assert_query_focus(output: &egui::FullOutput) {
    assert_text_input_focus(output, "Find");
}

pub(super) fn assert_text_input_focus(output: &egui::FullOutput, label: &str) {
    let update = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AccessKit");
    let id = update
        .nodes
        .iter()
        .find_map(|(id, node)| {
            (node.label() == Some(label)
                && matches!(
                    node.role(),
                    egui::accesskit::Role::TextInput | egui::accesskit::Role::MultilineTextInput
                ))
            .then_some(*id)
        })
        .unwrap_or_else(|| panic!("{label} text input node"));
    assert_eq!(update.focus, id);
}

pub(super) fn key(key: egui::Key, shift: bool) -> Vec<egui::Event> {
    [true, false]
        .map(|pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers {
                shift,
                ..Default::default()
            },
        })
        .to_vec()
}

#[test]
fn full_root_arrows_keep_query_focus_and_wrap_three_results_without_focus_recovery() {
    for (direction, expected) in [
        (egui::Key::ArrowUp, [2, 1, 0]),
        (egui::Key::ArrowDown, [1, 2, 0]),
    ] {
        let context = egui::Context::default();
        context.enable_accesskit();
        let owner = Rc::new(RefCell::new(SearchOwner::default()));
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease(1, Rc::clone(&owner)))
            .expect("root");
        let (initial, _) = frame(&context, &mut root, Vec::new());
        let mut click = initial
            .interaction_locator()
            .begin_click(KucInteractionSelector::new(
                "search-fixture:query",
                KucInteractionActionClass::TextInput,
            ))
            .expect("query click");
        for _ in 0..3 {
            let mut input = egui::RawInput::default();
            click
                .apply_to_raw_input_once(&mut input)
                .expect("apply click");
            let (current, _) = frame(&context, &mut root, input.events);
            match click
                .advance(current.interaction_locator())
                .expect("advance")
            {
                Some(next) => click = next,
                None => break,
            }
        }
        let (_, focused) = frame(&context, &mut root, vec![egui::Event::Text("日|x".into())]);
        assert_query_focus(&focused);
        assert_eq!(owner.borrow().query, "日|x");
        for (index, expected) in expected.into_iter().enumerate() {
            root.synchronize_with_lease(lease(index as u64 + 2, Rc::clone(&owner)))
                .expect("sync");
            let (_, output) = frame(&context, &mut root, key(direction, false));
            assert_query_focus(&output);
            assert_eq!(owner.borrow().active, expected);
            assert_eq!(owner.borrow().navigations, index + 1);
        }
        assert_eq!(owner.borrow().document_changes, 0);
        frame(&context, &mut root, key(egui::Key::Enter, true));
        assert_eq!(owner.borrow().active, 2);
        assert_eq!(owner.borrow().navigations, 4);
    }
}

pub(super) fn focus_document(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
) -> egui::FullOutput {
    let (_, output) = frame(context, root, Vec::new());
    focus_text_input(context, root, &output, "")
}
