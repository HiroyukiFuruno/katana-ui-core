use super::*;

impl NavigationActionPort for NavigationLog {
    fn activate(&mut self, target: NavigationTarget) -> Result<(), NavigationPortError> {
        self.0.borrow_mut().push(target.as_str().to_owned());
        Ok(())
    }
}

pub(super) fn root(log: Rc<RefCell<Vec<String>>>) -> EguiTextCommandSurfaceHostRoot {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("preview-controls-disabled").value("preview controls contract"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 900, 600),
    ));
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: None,
        text: TextSurfacePresentation::from_props(text.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    let operations = vec![
        PreviewOperation::new("run", "Run", "run preview action")
            .action(NavigationTarget::new("run-target")),
        PreviewOperation::new("secondary", "Secondary", "secondary preview action")
            .action(NavigationTarget::new("run-target")),
        PreviewOperation::new("outline", "Outline", "show outline").outline(vec![
            NavigationEntry::new("parent", "Parent", "outline parent").child(
                NavigationEntry::new("leaf", "Leaf", "outline leaf")
                    .target(NavigationTarget::new("leaf-target")),
            ),
        ]),
    ];
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"preview-controls-disabled-contract",
        presentation,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        |_context: KucRootEventBatchContext| Ok::<_, KucOpaqueHostEffectError>(None),
    )
    .with_editor_viewport(
        katana_ui_core::egui::text_command_surface::EditorViewportProjectionLease::new(
            UiImageSurfaceProps::new("preview", 1, 1, vec![255; 4]).expect("image"),
        )
        .with_controls(PreviewControlsProjectionLease::new(
            operations,
            NavigationLog(log),
        )),
    );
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

pub(super) fn foreign_frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> (
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    egui::FullOutput,
) {
    let viewport = egui::ViewportId::from_hash_of("preview-controls-foreign-viewport");
    let mut input = egui::RawInput {
        viewport_id: viewport,
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
        events,
        ..Default::default()
    };
    input.viewports.insert(
        viewport,
        egui::ViewportInfo {
            parent: Some(egui::ViewportId::ROOT),
            ..Default::default()
        },
    );
    context.enable_accesskit();
    let mut record = None;
    let mut full = context.run_ui(input, |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_enabled_ui(true, |ui| {
                record = Some(root.show(ui).expect("foreign root frame"));
            });
        });
    });
    full.textures_delta.clear();
    (record.expect("foreign frame"), full)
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
                    .request_discard("preview keyboard navigation replay");
            }
            pass += 1;
        },
    );
    full.textures_delta.clear();
    assert_eq!(pass, 2);
    record.expect("final frame")
}
