use super::*;

#[test]
fn opaque_tokens_and_transport_have_no_clone_or_serialize_derives() {
    let source = include_str!("../../src/egui/text_command_surface/host_root/types.rs");
    for type_name in [
        "EguiTextCommandSurfaceHostTargetToken",
        "EguiTextCommandSurfacePresentationToken",
    ] {
        let marker = format!("pub struct {type_name}");
        let (prefix, declaration) = source
            .split_once(&marker)
            .expect("opaque token declaration was not found");
        let attributes = prefix
            .rsplit_once("\n\n")
            .map_or(prefix, |(_, value)| value);
        let declaration = declaration
            .split_once("\n}")
            .map_or(declaration, |(value, _)| value);
        assert!(!attributes.contains("Clone"), "{type_name} became Clone");
        assert!(
            !attributes.contains("Serialize") && !declaration.contains("Serialize"),
            "{type_name} became Serialize"
        );
    }

    let event_source = include_str!("../../src/egui/text_command_surface/root_event.rs");
    let (transport_prefix, transport) = event_source
        .split_once("pub struct EguiTextCommandSurfaceRootEventTransport")
        .expect("opaque event transport declaration was not found");
    let transport_attributes = transport_prefix
        .rsplit_once("\n\n")
        .map_or(transport_prefix, |(_, value)| value);
    let transport = transport
        .split_once("\n}")
        .map_or(transport, |(value, _)| value);
    assert!(!transport_attributes.contains("Clone"));
    assert!(!transport_attributes.contains("Serialize") && !transport.contains("Serialize"));
}

#[test]
fn public_facade_signatures_reject_child_and_presentation_concrete_types() {
    let factory_source =
        include_str!("../../src/egui/text_command_surface/host_root/factory_api.rs");
    let facade_source = concat!(
        include_str!("../../src/egui/text_command_surface/host_root_facade.rs"),
        include_str!("../../src/egui/text_command_surface/host_root_facade/lease_synchronize.rs"),
        include_str!("../../src/egui/text_command_surface/host_root_facade/command_egui_frame.rs"),
    );
    let types_source = include_str!("../../src/egui/text_command_surface/host_root/types.rs");
    let public_sections = [
        factory_source
            .split_once("impl EguiTextCommandSurfaceRootFactory")
            .and_then(|(_, value)| {
                value.split_once("impl Default for EguiTextCommandSurfaceRootFactory")
            })
            .map(|(value, _)| value),
        facade_source
            .split_once("impl EguiTextCommandSurfaceHostRoot {")
            .and_then(|(_, value)| value.split_once("impl EguiTextCommandSurfaceHostRootFrame"))
            .map(|(value, _)| value),
        facade_source
            .split_once("impl EguiTextCommandSurfaceHostRootFrame")
            .map(|(_, value)| value),
        types_source
            .split_once("/// Errors raised")
            .and_then(|(_, value)| value.split_once("#[derive(Deserialize, Serialize)]"))
            .map(|(value, _)| value),
    ];
    let forbidden = [
        "EguiTextCommandSurfacePresentation,",
        "EguiTextCommandSurfacePresentation>",
        "EguiTextCommandSurfacePresentation)",
        "EguiTextCommandSurfaceFloatingPresentation,",
        "EguiTextCommandSurfaceFloatingPresentation>",
        "EguiTextCommandSurfaceSearchPresentation,",
        "EguiTextCommandSurfaceSearchPresentation>",
        "TextCommandSurfaceStyle",
        "TextSurfaceEvent",
        "CommandChromeToolbarEvent",
        "FloatingCommandToolbarEvent",
        "CommandChromeSearchEvent",
        "ContextMenuEvent",
        "PaintPlan",
        "TextureId",
        "egui::Id",
        "PlatformTextRasterConfig",
        "EguiTextCommandSurfaceRootError",
    ];
    for section in public_sections {
        let section = section.expect("facade public section was not found");
        for forbidden_name in forbidden {
            assert!(
                !section.contains(forbidden_name),
                "public facade section leaked `{forbidden_name}`"
            );
        }
    }
    assert!(!factory_source.contains("pub fn with_text_raster_config"));
    assert!(!facade_source.contains("pub fn with_text_raster_config"));
}

#[test]
fn compatibility_types_are_hidden() {
    let module_source = include_str!("../../src/egui/text_command_surface.rs");
    assert!(module_source.contains("#[doc(hidden)]\npub use root"));
    assert!(module_source.contains("#[doc(hidden)]\npub use types"));
    assert!(module_source.contains("EguiTextCommandSurfaceHostProjectionEncoder"));
    assert!(!module_source.contains("EguiTextCommandSurfaceRootStorybookBuilder"));
}

#[test]
fn host_lease_tab_strip_reaches_the_public_root_composite() {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"host-tab-composite-target",
        host_context_presentation(),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("host token");
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"host-tab-correlation"),
    )
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"host-tab"),
            TabStripText::new("日本語 ⭐️"),
        )
        .capabilities(TabStripTabCapabilities::new().active(true).selectable(true)),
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

    let frame = host_frame(&context, &mut root, Vec::new());

    assert!(!frame.record().rgba_hash().is_empty());
    assert!(!frame.record().paint_plan_hash().is_empty());
}

#[test]
fn unknown_family_wire_version_fails_closed() {
    let token = EguiTextCommandSurfacePresentationToken::from_opaque_bytes(
        1,
        EguiTextCommandSurfaceHostTargetToken::from_opaque_bytes(b"target".to_vec()),
        br#"{"version":99}"#.to_vec(),
    );
    let result = EguiTextCommandSurfaceRootFactory::new().retain(token);
    assert!(matches!(
        result,
        Err(EguiTextCommandSurfaceRootFactoryError::Decode(_))
            | Err(EguiTextCommandSurfaceRootFactoryError::InvalidToken(_))
    ));
}
