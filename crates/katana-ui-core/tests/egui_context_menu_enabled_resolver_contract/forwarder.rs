use super::*;

impl KucRootEventBatchDispatcher for Forwarder {
    type Error = String;

    fn dispatch_text_events(&mut self, _: Vec<TextSurfaceEvent>) -> Result<(), String> {
        Ok(())
    }
    fn dispatch_toolbar_events(&mut self, _: Vec<CommandChromeToolbarEvent>) -> Result<(), String> {
        Ok(())
    }
    fn dispatch_floating_events(
        &mut self,
        _: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), String> {
        Ok(())
    }
    fn dispatch_search_events(&mut self, _: Vec<CommandChromeSearchEvent>) -> Result<(), String> {
        Ok(())
    }
    fn dispatch_context_menu_events(
        &mut self,
        events: Vec<ContextMenuEvent>,
    ) -> Result<(), String> {
        self.context_events += events.len();
        self.activations
            .extend(events.into_iter().filter_map(|event| {
                if let ContextMenuEvent::ItemSelected { command, .. } = event {
                    Some(command)
                } else {
                    None
                }
            }));
        Ok(())
    }
}

impl KucRootEventBatchForwarder for Forwarder {
    type Error = String;

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), String> {
        transport
            .dispatch_once(self)
            .map(|_| ())
            .map_err(|error| format!("{error:?}"))
    }
}

#[test]
fn disabled_parent_area_rejects_split_pointer_and_reenabled_accepts() {
    let context = egui::Context::default();
    let router_events = Rc::new(RefCell::new(0));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(
            1,
            |_, enabled| Ok(enabled),
            Rc::clone(&router_events),
        ))
        .expect("root");
    let pointer = egui::pos2(24.0, 24.0);
    let (opened, _) = frame_with_parent_enabled(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(pointer),
            egui::Event::PointerButton {
                pos: pointer,
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: pointer,
                button: egui::PointerButton::Secondary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        true,
    )
    .expect("open context menu");
    let mut click = opened
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "context.toggle",
            KucInteractionActionClass::ContextMenuItem,
        ))
        .expect("context item");
    let mut click_input = egui::RawInput::default();
    click
        .apply_to_raw_input_once(&mut click_input)
        .expect("click input");
    let mut down_events = Vec::new();
    let mut up_events = Vec::new();
    let mut after_down = false;
    for event in click_input.events {
        let pressed = matches!(&event, egui::Event::PointerButton { pressed: true, .. });
        if after_down {
            up_events.push(event);
        } else {
            down_events.push(event);
            after_down |= pressed;
        }
    }
    assert!(after_down, "locator must include a pointer-down event");
    frame_with_parent_enabled(&context, &mut root, down_events, true).expect("pointer down");
    let baseline_router_events = *router_events.borrow();
    let (blocked, _) =
        frame_with_parent_enabled(&context, &mut root, up_events, false).expect("disabled up");
    let mut blocked_forwarder = Forwarder::default();
    blocked
        .forward_events_once(&mut blocked_forwarder)
        .expect("blocked forward");
    assert!(blocked_forwarder.activations.is_empty());
    assert_eq!(*router_events.borrow(), baseline_router_events);

    let (reenabled, _) =
        frame_with_parent_enabled(&context, &mut root, Vec::new(), true).expect("reenable");
    let mut retry = reenabled
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "context.toggle",
            KucInteractionActionClass::ContextMenuItem,
        ))
        .expect("retry context item");
    let mut retry_input = egui::RawInput::default();
    retry
        .apply_to_raw_input_once(&mut retry_input)
        .expect("retry input");
    let (accepted, _) = frame_with_parent_enabled(&context, &mut root, retry_input.events, true)
        .expect("reenabled click");
    let mut accepted_forwarder = Forwarder::default();
    accepted
        .forward_events_once(&mut accepted_forwarder)
        .expect("accepted forward");
    assert_eq!(accepted_forwarder.activations, vec!["context.toggle"]);
}
