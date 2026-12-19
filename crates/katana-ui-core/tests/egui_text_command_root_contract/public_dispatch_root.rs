use super::*;

impl KucRootEventBatchForwarder for PublicDispatchConsumer {
    type Error = ();

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        self.transport = Some(transport);
        Ok(())
    }
}

impl KucRootEventBatchDispatcher for PublicDispatcher {
    type Error = ();

    fn dispatch_text_events(
        &mut self,
        _events: Vec<katana_ui_core::text_surface::TextSurfaceEvent>,
    ) -> Result<(), Self::Error> {
        self.calls += 1;
        Ok(())
    }

    fn dispatch_toolbar_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        self.calls += 1;
        Ok(())
    }

    fn dispatch_floating_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::command_chrome::FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        self.calls += 1;
        Ok(())
    }

    fn dispatch_search_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        self.calls += 1;
        Ok(())
    }

    fn dispatch_context_menu_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::selection::ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        self.calls += 1;
        Ok(())
    }

    fn dispatch_status_bar_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::StatusBarEvent>,
    ) -> Result<(), Self::Error> {
        self.calls += 1;
        Ok(())
    }

    fn dispatch_diagnostics_list_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::DiagnosticsListEvent>,
    ) -> Result<(), Self::Error> {
        self.calls += 1;
        Ok(())
    }
}

pub(super) fn dispatch_receipt_from_public_api(
    output: &EguiTextCommandSurfaceRootOutput,
) -> (EguiTextCommandSurfaceRootEventDispatchReceipt, usize) {
    let mut consumer = PublicDispatchConsumer { transport: None };
    output
        .events()
        .forward_once(&mut consumer)
        .expect("public root event forwarding succeeds");
    let mut dispatcher = PublicDispatcher { calls: 0 };
    let receipt = consumer
        .transport
        .expect("forwarder retained the opaque transport")
        .dispatch_once(&mut dispatcher)
        .expect("public dispatch succeeds");
    (receipt, dispatcher.calls)
}

pub(super) fn root() -> EguiTextCommandSurfaceRoot {
    let surface = EguiTextCommandSurface::new(fixtures::text_surface_fixture())
        .with_toolbar(fixtures::toolbar_fixture())
        .with_search_strip(fixtures::search_fixture(false));
    EguiTextCommandSurfaceRoot::with_identity("contract.text-command-root", surface)
        .expect("root construction")
}

pub(super) fn root_with_identity(identity: &str) -> EguiTextCommandSurfaceRoot {
    let surface = EguiTextCommandSurface::new(fixtures::text_surface_fixture())
        .with_toolbar(fixtures::toolbar_fixture())
        .with_search_strip(fixtures::search_fixture(false));
    EguiTextCommandSurfaceRoot::with_identity(identity, surface).expect("root construction")
}

#[test]
fn central_panel_pointer_state_opens_context_menu_from_fresh_root_frame() {
    let context = egui::Context::default();
    let menu = ContextMenuPresentation {
        visible: true,
        items: vec![ContextMenuPresentationItem::action(
            "context-format",
            "整形 ⭐️",
        )],
    };
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "contract.central-panel-context-root",
        EguiTextCommandSurface::new(selected_text_surface()).with_context_menu(menu),
    )
    .expect("root construction");
    let (_, initial) = render_actual_in_central_panel(&context, &mut root, Vec::new());
    let mut request = initial
        .interaction_locator()
        .request_context_open()
        .expect("current TextSurface response provides context opener");
    let mut input = egui::RawInput::default();
    request
        .apply_to_raw_input_once(&mut input)
        .expect("context opener request");
    let (_, opened) = render_actual_in_central_panel(&context, &mut root, input.events);
    assert!(
        opened
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "context-format",
                KucInteractionActionClass::ContextMenuItem,
            ))
            .is_ok()
    );
}

#[test]
fn external_consumer_can_retain_public_dispatch_receipt() {
    let output = render(&mut root());
    let (receipt, dispatch_calls) = dispatch_receipt_from_public_api(&output);

    assert_eq!(dispatch_calls, 7);
    assert_eq!(receipt.text_count(), 0);
    assert_eq!(receipt.toolbar_count(), 0);
    assert_eq!(receipt.floating_count(), 0);
    assert_eq!(receipt.search_count(), 0);
    assert_eq!(receipt.context_menu_count(), 0);
    assert_eq!(receipt.status_bar_count(), 0);
    assert_eq!(receipt.diagnostics_list_count(), 0);
    assert_eq!(receipt.selection_dialog_count(), 0);
    assert_eq!(receipt.class_dispatches().len(), 8);
}
