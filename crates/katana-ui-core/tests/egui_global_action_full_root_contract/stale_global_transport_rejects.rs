use super::*;

#[test]
fn stale_global_transport_rejects_all_sibling_events_and_opaque_effect_before_dispatch() {
    use katana_ui_core::egui::text_command_surface::{
        KucOpaqueHostEffectBatch, KucOpaqueHostEffectError,
    };
    use std::cell::Cell;
    struct Audit(Rc<Cell<usize>>);
    impl KucRootEventBatchDispatcher for Audit {
        type Error = ();
        fn dispatch_global_action_events(
            &mut self,
            _: Vec<KucGlobalActionEvent>,
        ) -> Result<(), Self::Error> {
            self.0.set(self.0.get() + 1);
            Ok(())
        }
        fn dispatch_text_events(
            &mut self,
            _: Vec<katana_ui_core::text_surface::TextSurfaceEvent>,
        ) -> Result<(), Self::Error> {
            self.0.set(self.0.get() + 1);
            Ok(())
        }
        fn dispatch_toolbar_events(
            &mut self,
            _: Vec<katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent>,
        ) -> Result<(), Self::Error> {
            self.0.set(self.0.get() + 1);
            Ok(())
        }
        fn dispatch_floating_events(
            &mut self,
            _: Vec<katana_ui_core::molecule::command_chrome::FloatingCommandToolbarEvent>,
        ) -> Result<(), Self::Error> {
            self.0.set(self.0.get() + 1);
            Ok(())
        }
        fn dispatch_search_events(
            &mut self,
            _: Vec<katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent>,
        ) -> Result<(), Self::Error> {
            self.0.set(self.0.get() + 1);
            Ok(())
        }
        fn dispatch_context_menu_events(
            &mut self,
            _: Vec<katana_ui_core::molecule::selection::ContextMenuEvent>,
        ) -> Result<(), Self::Error> {
            self.0.set(self.0.get() + 1);
            Ok(())
        }
        fn dispatch_selection_dialog_events(
            &mut self,
            _: Vec<katana_ui_core::egui::text_command_surface::SelectionDialogEvent>,
        ) -> Result<(), Self::Error> {
            self.0.set(self.0.get() + 1);
            Ok(())
        }
        fn dispatch_status_bar_events(
            &mut self,
            _: Vec<katana_ui_core::molecule::StatusBarEvent>,
        ) -> Result<(), Self::Error> {
            self.0.set(self.0.get() + 1);
            Ok(())
        }
        fn dispatch_diagnostics_list_events(
            &mut self,
            _: Vec<katana_ui_core::molecule::DiagnosticsListEvent>,
        ) -> Result<(), Self::Error> {
            self.0.set(self.0.get() + 1);
            Ok(())
        }
    }
    let effect_count = Rc::new(Cell::new(0));
    let effect_for_router = Rc::clone(&effect_count);
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"atomic-global-root",
        presentation(false),
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    let action = KucGlobalAction::new(
        KucGlobalActionTarget::from_opaque_bytes(b"atomic-global"),
        "Atomic global",
        KucGlobalShortcut::new(
            egui::Key::F,
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        ),
    );
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        move |_context: KucRootEventBatchContext| {
            let count = Rc::clone(&effect_for_router);
            Ok::<_, KucOpaqueHostEffectError>(Some(KucOpaqueHostEffectBatch::from_handler(
                move || {
                    count.set(count.get() + 1);
                    Ok(())
                },
            )))
        },
    )
    .with_global_actions(KucGlobalActionsProjection::new("Atomic menu").action(action));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .expect("root");
    let context = egui::Context::default();
    context.enable_accesskit();
    let (_, initial) = frame(&context, &mut root, Vec::new());
    let point = text_input_bounds(&initial)
        .expect("document input bounds")
        .center();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let (produced, _) = frame(
        &context,
        &mut root,
        vec![
            egui::Event::Text("x".to_owned()),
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
    let receipt = root
        .forward_global_events_once(&produced, &mut forwarder)
        .expect("authorize current frame");
    assert!(
        receipt.event_cardinality() >= 2,
        "the batch must include global and document text events"
    );
    let transport = forwarder.0.take().expect("transport");
    frame(&context, &mut root, Vec::new());
    let callbacks = Rc::new(Cell::new(0));
    assert!(
        transport
            .dispatch_once(&mut Audit(Rc::clone(&callbacks)))
            .is_err()
    );
    assert_eq!(callbacks.get(), 0, "no sibling or global callback may run");
    assert_eq!(effect_count.get(), 0, "opaque host effect must not run");
}
