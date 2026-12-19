use super::*;

pub(super) fn text_input_bounds(output: &egui::FullOutput) -> Option<egui::Rect> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (matches!(
                node.role(),
                egui::accesskit::Role::TextInput | egui::accesskit::Role::MultilineTextInput
            ))
            .then(|| node.bounds())
            .flatten()
            .map(|rect| {
                egui::Rect::from_min_max(
                    egui::pos2(rect.x0 as f32, rect.y0 as f32),
                    egui::pos2(rect.x1 as f32, rect.y1 as f32),
                )
            })
        })
}

impl KucRootEventBatchDispatcher for Dispatcher {
    type Error = ();
    fn dispatch_global_action_events(
        &mut self,
        events: Vec<KucGlobalActionEvent>,
    ) -> Result<(), Self::Error> {
        self.seen
            .extend(events.into_iter().map(|event| event.target()));
        Ok(())
    }
    fn dispatch_text_events(
        &mut self,
        _events: Vec<katana_ui_core::text_surface::TextSurfaceEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_toolbar_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_floating_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::command_chrome::FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_search_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_context_menu_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::selection::ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
}

#[test]
fn real_external_text_edit_focus_moves_both_directions_in_one_frame() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease_with_focus_policy(
            1,
            false,
            true,
            Rc::new(RefCell::new(Vec::new())),
            KucGlobalActionFocusPolicy::DocumentOnly,
        ))
        .expect("retain root");
    let (_, initial, external_bounds, external_id) =
        frame_with_external_input(&context, &mut root, Vec::new());
    let document_bounds = text_input_bounds(&initial).expect("root text input bounds");
    context.memory_mut(|memory| memory.request_focus(external_id));
    assert_eq!(context.memory(|memory| memory.focused()), Some(external_id));
    let (other_to_document, _, _, _) = frame_with_external_input(
        &context,
        &mut root,
        vec![
            egui::Event::PointerButton {
                pos: document_bounds.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Key {
                key: egui::Key::F,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            },
        ],
    );
    let mut forwarder = Forwarder(None);
    root.forward_global_events_once(&other_to_document, &mut forwarder)
        .expect("authorize other to document");
    let mut dispatcher = Dispatcher { seen: Vec::new() };
    forwarder
        .0
        .take()
        .expect("transport")
        .dispatch_once(&mut dispatcher)
        .expect("dispatch");
    assert!(dispatcher.seen.is_empty());
    let (document_to_other, _, _, _) = frame_with_external_input(
        &context,
        &mut root,
        vec![
            egui::Event::PointerButton {
                pos: external_bounds.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Key {
                key: egui::Key::F,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            },
        ],
    );
    let mut second = Forwarder(None);
    root.forward_global_events_once(&document_to_other, &mut second)
        .expect("authorize document to other");
    let mut second_dispatcher = Dispatcher { seen: Vec::new() };
    second
        .0
        .take()
        .expect("transport")
        .dispatch_once(&mut second_dispatcher)
        .expect("dispatch");
    assert!(second_dispatcher.seen.is_empty());
}
