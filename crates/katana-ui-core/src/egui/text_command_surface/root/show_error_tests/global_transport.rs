use super::*;
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceRootEventBatchDispatchError, FileSelectionProjection, KucDialogControls,
    KucGlobalAction, KucGlobalActionTarget, KucGlobalShortcut, KucRootEventBatchDispatcher,
    SelectionDialogProjection, SelectionDialogProjectionLease,
};

struct NoopDispatcher;

impl KucRootEventBatchDispatcher for NoopDispatcher {
    type Error = ();

    fn dispatch_text_events(
        &mut self,
        _events: Vec<crate::text_surface::TextSurfaceEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_toolbar_events(
        &mut self,
        _events: Vec<crate::molecule::command_chrome::CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_floating_events(
        &mut self,
        _events: Vec<crate::molecule::command_chrome::FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_search_events(
        &mut self,
        _events: Vec<crate::molecule::command_chrome::CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_context_menu_events(
        &mut self,
        _events: Vec<crate::molecule::selection::ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
}

fn root_with_global_action(target: &[u8]) -> EguiTextCommandSurfaceRoot {
    let mut root = root();
    root.global_actions = Some(KucGlobalActionsProjection::new("Actions").action(
        KucGlobalAction::new(
            KucGlobalActionTarget::from_opaque_bytes(target),
            "Action",
            KucGlobalShortcut::new(egui::Key::F, egui::Modifiers::COMMAND),
        ),
    ));
    root
}

fn show_frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    events: Vec<egui::Event>,
) -> Result<EguiTextCommandSurfaceRootOutput, EguiTextCommandSurfaceRootError> {
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(WIDTH as f32, HEIGHT as f32),
            )),
            events,
            ..Default::default()
        },
        |ui| result = Some(root.show(ui, &TextCommandSurfaceStyle::standard().expect("style"))),
    );
    output.textures_delta.clear();
    result.expect("frame")
}

fn open_file_dialog() -> SelectionDialogProjectionLease {
    SelectionDialogProjectionLease::new(
        1,
        "Files",
        KucDialogControls {
            cancel: "Cancel".into(),
            select: "Select".into(),
            search: "Search".into(),
            include: "Include".into(),
            exclude: "Exclude".into(),
            clear_history: "Clear".into(),
            delete_history: "Delete".into(),
            empty: "Empty".into(),
        },
        SelectionDialogProjection::File(FileSelectionProjection {
            items: Vec::new(),
            failure: None,
        }),
    )
    .expect("valid open dialog lease")
}

#[test]
fn stale_authorized_global_transport_rejects_before_child_dispatch() {
    let mut root = root_with_global_action(b"stale-action");
    let context = egui::Context::default();
    let frame = show_frame(&context, &mut root, global_shortcut()).expect("show");
    let generation = root.global_generation.get();
    assert!(frame.events().authorize_global(
        std::rc::Rc::downgrade(&root.global_generation),
        generation,
        std::rc::Rc::new(|| true),
    ));
    let mut forwarder = RetainGlobal(None);
    frame
        .events()
        .forward_once(&mut forwarder)
        .expect("retained");
    assert!(matches!(
        frame.events().forward_once(&mut forwarder),
        Err(super::super::super::EguiTextCommandSurfaceRootEventBatchForwardError::AlreadyConsumed)
    ));
    let transport = forwarder.0.expect("retained transport");

    let snapshot = root.selection_surface().ui_selection();
    root.restore_selection_surface(&snapshot);
    assert!(matches!(
        transport.dispatch_once(&mut NoopDispatcher),
        Err(EguiTextCommandSurfaceRootEventBatchDispatchError::StaleGlobalAction)
    ));
}

#[test]
fn open_selection_dialog_clears_an_initialized_global_renderer() {
    let mut root = root_with_global_action(b"dialog-global-action");
    let context = egui::Context::default();
    assert!(show_frame(&context, &mut root, Vec::new()).is_ok());
    assert!(root.global_renderer.is_some());
    assert!(
        root.synchronize_selection_dialog(open_file_dialog())
            .expect("dialog synchronization")
    );

    assert!(show_frame(&context, &mut root, Vec::new()).is_ok());
    assert!(root.global_renderer.is_none());
}

fn global_shortcut() -> Vec<egui::Event> {
    vec![egui::Event::Key {
        key: egui::Key::F,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    }]
}
