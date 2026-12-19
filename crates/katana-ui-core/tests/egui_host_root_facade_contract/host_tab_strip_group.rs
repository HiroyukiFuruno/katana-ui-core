use super::*;

#[test]
fn host_tab_strip_group_rename_retains_focus_through_pointer_and_egui_blur() {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"host-tab-rename-target",
        host_context_presentation(),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("host token");
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"host-tab-rename-correlation"),
    )
    .group(
        TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(b"host-tab-rename-group"),
            TabStripText::new("Group"),
        )
        .capabilities(
            TabStripGroupCapabilities::new()
                .menu_available(true)
                .renamable(true),
        )
        .popup(
            TabStripGroupPopupPresentation::new()
                .rename_placeholder(TabStripText::new("Group name"))
                .entry(TabStripMenuEntry::action(
                    TabStripText::new("Ungroup"),
                    TabStripText::new("Ungroup tabs"),
                    TabStripMenuOperation::Ungroup,
                )),
        ),
    );
    let lease =
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
            token,
            |_context| Ok(None),
        )
        .with_tab_strip(TabStripProjectionLease::new(projection));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .expect("tab-strip lease retain");
    let context = egui::Context::default();

    let closed = host_frame(&context, &mut root, Vec::new());
    let closed_hash = closed.record().paint_plan_hash().to_owned();
    let opened = host_frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(egui::pos2(20.0, 18.0)),
            egui::Event::PointerButton {
                pos: egui::pos2(20.0, 18.0),
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: egui::pos2(20.0, 18.0),
                button: egui::PointerButton::Secondary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert_ne!(opened.record().paint_plan_hash(), closed_hash);

    let pressed = host_frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(egui::pos2(20.0, 50.0)),
            egui::Event::PointerButton {
                pos: egui::pos2(20.0, 50.0),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: egui::pos2(20.0, 50.0),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert!(!pressed.record().paint_plan_hash().is_empty());

    let mut reclaimed = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            ui.memory_mut(|memory| memory.request_focus(egui::Id::unique("external-focus-owner")));
            reclaimed = Some(root.show(ui).expect("host root show after focus transfer"));
        },
    );
    full_output.textures_delta.clear();
    assert!(
        !reclaimed
            .expect("reclaimed host root frame")
            .record()
            .paint_plan_hash()
            .is_empty()
    );
}

#[test]
fn family_token_debug_does_not_expose_semantic_payload() {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token_with_command_families(
        1,
        b"opaque-target".to_vec(),
        host_context_presentation(),
        TextCommandSurfaceStyle::standard().expect("standard style"),
        EguiTextCommandSurfaceCommandFamilyProjection::new(
            Some(CommandChromeFamilyId::new("primary-family")),
            Some(CommandChromeFamilyId::new("floating-family")),
        ),
    )
    .expect("family token");
    let debug = format!("{token:?}");
    assert!(!debug.contains("primary-family"));
    assert!(!debug.contains("floating-family"));
    assert!(debug.contains("payload: \"<opaque>\""));
}
