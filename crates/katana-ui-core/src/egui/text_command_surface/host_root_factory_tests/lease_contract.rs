use super::*;
use crate::egui::text_command_surface::EguiTextCommandSurfaceChild;

const DUPLICATE_FAMILY_WIDTH: f32 = 1280.0;
const DUPLICATE_FAMILY_HEIGHT: f32 = 720.0;
const PREVIEW_SPLIT_RATIO_PERCENT: u8 = 50;

#[test]
fn retain_with_lease_rejects_a_versioned_duplicate_family() {
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(duplicate_family_lease())
        .expect("retain with versioned duplicate family token");
    assert_duplicate_family_rejected_during_render(&mut root);
}

fn duplicate_family_lease() -> EguiTextCommandSurfaceHostProjectionLease {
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

fn assert_duplicate_family_rejected_during_render(root: &mut EguiTextCommandSurfaceHostRoot) {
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

fn retained_router_slot_root(style: TextCommandSurfaceStyle) -> EguiTextCommandSurfaceHostRoot {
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

fn router_slot_lease() -> EguiTextCommandSurfaceHostProjectionLease {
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

fn router_source_address() -> SourceAddressProjectionLease {
    SourceAddressProjectionLease::new(SourceAddressStrip::new(SourceAddressPresentation::new(
        "source-address",
        "show source address",
        "アクセシビリティ",
    )))
}

fn router_tab_strip() -> TabStripProjectionLease {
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

fn router_status_diagnostics() -> StatusDiagnosticsProjectionLease {
    StatusDiagnosticsProjectionLease::new()
        .with_status_bar(
            StatusBar::new("status").segment(StatusBarSegment::new("status-segment", "status")),
        )
        .with_diagnostics_list(DiagnosticsList::new("diagnostics"))
}

fn router_editor_viewport() -> EditorViewportProjectionLease {
    EditorViewportProjectionLease::new(
        crate::render_model::UiImageSurfaceProps::new("preview", 1, 1, vec![255, 0, 0, 255])
            .expect("editor preview"),
    )
    .with_split_ratio_percent(PREVIEW_SPLIT_RATIO_PERCENT)
    .expect("split ratio")
}

#[test]
fn synchronize_with_lease_removes_an_omitted_source_address_projection() {
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let target = b"source-address-removal-target";
    let mut root = retained_source_address_root(target, style.clone());
    let source_address = SourceAddressProjectionLease::new(SourceAddressStrip::new(
        SourceAddressPresentation::new("source-address", "show source address", "accessibility"),
    ));
    let with_source = EguiTextCommandSurfaceHostProjectionLease::new(
        EguiTextCommandSurfaceHostProjectionEncoder::token(
            2,
            target,
            presentation(),
            style.clone(),
        )
        .expect("source-address lease token"),
        |_context| Ok(None),
    )
    .with_source_address(source_address);
    root.synchronize_with_lease(with_source)
        .expect("source-address lease synchronizes");

    let context = egui::Context::default();
    assert!(
        render_children(&context, &mut root).contains(&EguiTextCommandSurfaceChild::SourceAddress)
    );

    let without_source = EguiTextCommandSurfaceHostProjectionLease::new(
        EguiTextCommandSurfaceHostProjectionEncoder::token(3, target, presentation(), style)
            .expect("source-address removal lease token"),
        |_context| Ok(None),
    );
    root.synchronize_with_lease(without_source)
        .expect("lease without source-address synchronizes");
    assert!(
        !render_children(&context, &mut root).contains(&EguiTextCommandSurfaceChild::SourceAddress),
        "a lease omitting source-address must detach the previous strip"
    );
}

fn retained_source_address_root(
    target: &[u8],
    style: TextCommandSurfaceStyle,
) -> EguiTextCommandSurfaceHostRoot {
    EguiTextCommandSurfaceRootFactory::new()
        .retain(
            EguiTextCommandSurfaceHostProjectionEncoder::token(1, target, presentation(), style)
                .expect("initial token"),
        )
        .expect("retain initial root")
}

fn render_children(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
) -> Vec<EguiTextCommandSurfaceChild> {
    let mut output = None;
    let mut platform_output = context.run_ui(RawInput::default(), |ui| {
        output = Some(root.show_output_for_test(ui))
    });
    platform_output.textures_delta.clear();
    output
        .expect("root renders")
        .expect("root output")
        .artifact_order()
        .to_vec()
}
