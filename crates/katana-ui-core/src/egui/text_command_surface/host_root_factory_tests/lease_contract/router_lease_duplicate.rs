use super::*;

#[test]
fn retain_with_lease_rejects_a_versioned_duplicate_family() {
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(duplicate_family_lease())
        .expect("retain with versioned duplicate family token");
    assert_duplicate_family_rejected_during_render(&mut root);
}

pub(super) fn duplicate_family_lease() -> EguiTextCommandSurfaceHostProjectionLease {
    let family = crate::molecule::command_chrome::CommandChromeFamilyId::new("duplicate-family");
    let toolbar = CommandChromeToolbarPresentation {
        actions: vec![CommandChromeAction::new("primary", "Primary")],
        groups: Vec::new(),
        display_mode: Default::default(),
        density: Default::default(),
        overflow_strategy: Default::default(),
    };
    let mut duplicate_family_presentation = presentation();
    duplicate_family_presentation.toolbar = Some(toolbar.clone());
    duplicate_family_presentation.floating = Some(
        crate::egui::text_command_surface::EguiTextCommandSurfaceFloatingPresentation {
            toolbar,
            visibility: FloatingCommandToolbarVisibility::Visible,
        },
    );
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token_with_command_families(
        1,
        b"duplicate-family-lease-target",
        duplicate_family_presentation,
        TextCommandSurfaceStyle::standard().expect("standard style"),
        EguiTextCommandSurfaceCommandFamilyProjection::new(Some(family.clone()), Some(family)),
    )
    .expect("versioned token");

    EguiTextCommandSurfaceHostProjectionLease::new(token, |_context| Ok(None))
}

pub(super) fn assert_duplicate_family_rejected_during_render(
    root: &mut EguiTextCommandSurfaceHostRoot,
) {
    let mut result = None;
    let context = egui::Context::default();
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(DUPLICATE_FAMILY_WIDTH, DUPLICATE_FAMILY_HEIGHT),
            )),
            ..RawInput::default()
        },
        |ui| result = Some(root.show(ui)),
    );
    output.textures_delta.clear();
    match result.expect("render result") {
        Err(EguiTextCommandSurfaceRootFactoryError::Root(message)) => {
            assert!(
                message.contains("command family is mounted"),
                "unexpected root error: {message}"
            );
        }
        Err(error) => panic!("unexpected render error: {error}"),
        Ok(_) => panic!("duplicate family must fail closed during rendering"),
    }
}

#[test]
fn synchronize_with_lease_attaches_source_address_tab_strip_and_aux_lease_slots() {
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let mut root = retained_router_slot_root(style.clone());

    assert!(root.synchronize_with_lease(router_slot_lease()).is_ok());
}

pub(super) fn retained_router_slot_root(
    style: TextCommandSurfaceStyle,
) -> EguiTextCommandSurfaceHostRoot {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"router-slot-target",
        presentation(),
        style,
    )
    .expect("router lease token");
    EguiTextCommandSurfaceRootFactory::new()
        .retain(token)
        .expect("retain initial")
}

pub(super) fn router_slot_lease() -> EguiTextCommandSurfaceHostProjectionLease {
    let source_address = router_source_address();
    let tab_strip = router_tab_strip();
    let status = router_status_diagnostics();
    let editor_viewport = router_editor_viewport();
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(
        EguiTextCommandSurfaceHostProjectionEncoder::token(
            2,
            b"router-slot-target",
            presentation(),
            TextCommandSurfaceStyle::standard().expect("standard style"),
        )
        .expect("updated lease token"),
        |_context| Ok(None),
    );
    lease
        .with_source_address(source_address)
        .with_tab_strip(tab_strip)
        .with_status_diagnostics(status)
        .with_editor_viewport(editor_viewport)
}

pub(super) fn router_source_address() -> SourceAddressProjectionLease {
    SourceAddressProjectionLease::new(SourceAddressStrip::new(SourceAddressPresentation::new(
        "source-address",
        "show source address",
        "アクセシビリティ",
    )))
}

pub(super) fn router_tab_strip() -> TabStripProjectionLease {
    TabStripProjectionLease::new(
        TabStripProjection::new(
            2,
            TabStripCorrelation::from_opaque_bytes("tab-strip-correlation"),
        )
        .navigation(
            TabStripNavigationPresentation::new(
                TabStripControlPresentation::new(
                    TabStripText::new("prev"),
                    TabStripText::new("prev-a11y"),
                ),
                TabStripControlPresentation::new(
                    TabStripText::new("next"),
                    TabStripText::new("next-a11y"),
                ),
            )
            .overflow(TabStripControlPresentation::new(
                TabStripText::new("more"),
                TabStripText::new("more-a11y"),
            )),
        )
        .scroll_presentation(TabStripScrollPresentation::default().request_active_reveal(true)),
    )
}

pub(super) fn router_status_diagnostics() -> StatusDiagnosticsProjectionLease {
    StatusDiagnosticsProjectionLease::new()
        .with_status_bar(
            StatusBar::new("status").segment(StatusBarSegment::new("status-segment", "status")),
        )
        .with_diagnostics_list(DiagnosticsList::new("diagnostics"))
}

pub(super) fn router_editor_viewport() -> EditorViewportProjectionLease {
    EditorViewportProjectionLease::new(
        crate::render_model::UiImageSurfaceProps::new("preview", 1, 1, vec![255, 0, 0, 255])
            .expect("editor preview"),
    )
    .with_split_ratio_percent(PREVIEW_SPLIT_RATIO_PERCENT)
    .expect("split ratio")
}
