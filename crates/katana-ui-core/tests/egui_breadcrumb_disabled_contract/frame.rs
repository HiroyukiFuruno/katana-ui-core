use super::*;

impl NavigationActionPort for NavigationLog {
    fn activate(&mut self, target: NavigationTarget) -> Result<(), NavigationPortError> {
        self.0.borrow_mut().push(target.as_str().to_owned());
        Ok(())
    }
}

pub(super) fn presentation() -> EguiTextCommandSurfacePresentation {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("breadcrumb-disabled").value("breadcrumb contract"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 900, 600),
    ));
    EguiTextCommandSurfacePresentation {
        text_state_id: None,
        text: TextSurfacePresentation::from_props(text.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    }
}

pub(super) fn root(log: Rc<RefCell<Vec<String>>>) -> EguiTextCommandSurfaceHostRoot {
    let entries = vec![
        NavigationEntry::new("direct", "Direct", "direct breadcrumb")
            .target(NavigationTarget::new("direct-target")),
        NavigationEntry::new("parent", "Parent", "parent breadcrumb").child(
            NavigationEntry::new("branch", "Branch", "branch breadcrumb").child(
                NavigationEntry::new("leaf", "Leaf", "leaf breadcrumb")
                    .target(NavigationTarget::new("leaf-target")),
            ),
        ),
    ];
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"breadcrumb-disabled-contract",
        presentation(),
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        |_context: KucRootEventBatchContext| Ok::<_, KucOpaqueHostEffectError>(None),
    )
    .with_breadcrumb(BreadcrumbProjectionLease::new(entries, NavigationLog(log)));
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .expect("retained root")
}

pub(super) fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    enabled: bool,
    events: Vec<egui::Event>,
) -> (
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    egui::FullOutput,
) {
    context.enable_accesskit();
    let mut record = None;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
            events,
            ..Default::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    record = Some(root.show(ui).expect("root frame"));
                });
            });
        },
    );
    full.textures_delta.clear();
    (record.expect("frame"), full)
}

pub(super) fn focus_then_discard_enter(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    id: egui::accesskit::NodeId,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame {
    for _ in 0..FOCUS_TRAVERSAL_LIMIT {
        if context.memory(|memory| {
            memory
                .focused()
                .is_some_and(|focused| focused.accesskit_id() == id)
        }) {
            break;
        }
        frame(
            context,
            root,
            true,
            vec![egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    }
    assert!(context.memory(|memory| {
        memory
            .focused()
            .is_some_and(|focused| focused.accesskit_id() == id)
    }));
    discarded_frame(
        context,
        root,
        vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    )
}

pub(super) fn discarded_frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame {
    let mut record = None;
    let mut pass = 0;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
            events,
            ..Default::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_enabled_ui(true, |ui| {
                    record = Some(root.show(ui).expect("root frame"));
                });
            });
            if pass == 0 {
                ui.ctx()
                    .request_discard("breadcrumb keyboard navigation replay");
            }
            pass += 1;
        },
    );
    full.textures_delta.clear();
    assert_eq!(pass, 2);
    record.expect("final frame")
}
