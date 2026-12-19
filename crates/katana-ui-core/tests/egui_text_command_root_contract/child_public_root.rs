#[test]
fn root_frame_public_surface_is_closed_to_child_outputs() {
    let source = include_str!("../../src/egui/text_command_surface/root_frame.rs");
    let body = source
        .split_once("pub struct EguiTextCommandSurfaceRootFrame {")
        .and_then(|(_, value)| value.split_once("\n}"))
        .map(|(value, _)| value)
        .expect("root frame definition was not found");
    for forbidden in [
        "pub text",
        "pub artifact",
        "pub artifact_order",
        "pub paint_plan",
        "TextureId",
        "egui::Id",
    ] {
        assert!(
            !body.contains(forbidden),
            "closed root frame leaked `{forbidden}`"
        );
    }

    let public_frame_contract = source
        .split_once("pub struct EguiTextCommandSurfaceRootFrame")
        .and_then(|(_, value)| value.split_once("#[derive(Serialize)]"))
        .map(|(value, _)| value)
        .expect("root frame public contract was not found");
    let methods =
        include_str!("../../src/egui/text_command_surface/root_frame/command_egui_root.rs")
            .split_once("impl EguiTextCommandSurfaceRootFrame {")
            .and_then(|(_, value)| value.split_once("\n}"))
            .map(|(value, _)| value)
            .expect("root frame methods were not found");
    let public_frame_contract = format!("{public_frame_contract}\n{methods}");
    for forbidden in [
        "TextSurfaceEvent",
        "CommandChromeToolbarEvent",
        "FloatingCommandToolbarEvent",
        "CommandChromeSearchEvent",
        "ContextMenuEvent",
        "PaintPlan",
        "TextureId",
        "egui::Id",
        "EguiTextSurfaceOutput",
        "EguiCommandChromeOutput",
    ] {
        assert!(
            !public_frame_contract.contains(forbidden),
            "root frame public contract leaked `{forbidden}`"
        );
    }
}

#[test]
fn public_root_event_forwarding_contract_is_opaque_and_child_free() {
    let transport_source = include_str!("../../src/egui/text_command_surface/root_event.rs");
    let public_contract = transport_source
        .split_once("pub struct EguiTextCommandSurfaceRootEventTransport")
        .and_then(|(_, value)| value.split_once("/// Deterministic receipt"))
        .map(|(value, _)| value)
        .expect("public root event forwarding contract was not found");

    for forbidden in [
        "TextSurfaceEvent",
        "CommandChromeToolbarEvent",
        "FloatingCommandToolbarEvent",
        "CommandChromeSearchEvent",
        "ContextMenuEvent",
        "PaintPlan",
        "TextureId",
        "egui::Id",
        "content",
        "query",
        "range",
        "path",
        "Markdown",
    ] {
        assert!(
            !public_contract.contains(forbidden),
            "public root event forwarding contract leaked `{forbidden}`"
        );
    }
    let transport_impl =
        include_str!("../../src/egui/text_command_surface/root_event/transport.rs");
    assert!(
        transport_impl
            .contains("formatter.write_str(\"EguiTextCommandSurfaceRootEventTransport(..)\")")
    );

    let batch_source = include_str!("../../src/egui/text_command_surface/root_event.rs");
    let batch_definition = batch_source
        .split_once("pub struct EguiTextCommandSurfaceRootEventBatch")
        .map(|(_, value)| value)
        .expect("root event batch definition was not found");
    assert!(!batch_definition.contains("Clone"));
    assert!(!batch_definition.contains("Serialize"));
    let split_contract = concat!(
        include_str!("../../src/egui/text_command_surface/root_event.rs"),
        include_str!("../../src/egui/text_command_surface/root_event/api.rs"),
        include_str!("../../src/egui/text_command_surface/root_event/batch.rs"),
        include_str!("../../src/egui/text_command_surface/root_event/context.rs"),
        include_str!("../../src/egui/text_command_surface/root_event/effect.rs"),
        include_str!("../../src/egui/text_command_surface/root_event/transport.rs"),
        include_str!("../../src/egui/text_command_surface/root_event/dispatch_children.rs"),
        include_str!("../../src/egui/text_command_surface/root_event/dispatch_receipt.rs"),
        include_str!("../../src/egui/text_command_surface/root_event/receipt.rs"),
    );
    assert!(!split_contract.contains("pub fn hash"));
    assert!(!split_contract.contains("pub fn len"));
    assert!(!split_contract.contains("pub fn is_empty"));
}

#[test]
fn opaque_host_effect_batch_contract_has_no_semantic_readback_or_value_traits() {
    let source = include_str!("../../src/egui/text_command_surface/root_event/effect.rs");
    let batch_contract = source
        .split_once("pub struct KucOpaqueHostEffectBatch")
        .and_then(|(_, value)| value.split_once("/// Generic KUC router"))
        .map(|(value, _)| value);
    let Some(batch_contract) = batch_contract else {
        panic!("opaque host effect batch contract was not found");
    };

    let methods = include_str!("../../src/egui/text_command_surface/root_event/api.rs")
        .split_once("impl KucOpaqueHostEffectBatch")
        .map(|(_, methods)| methods)
        .expect("active opaque effect batch implementation");
    let batch_contract = format!("{batch_contract}\nimpl KucOpaqueHostEffectBatch{methods}");

    for forbidden in [
        "#[derive(Clone",
        "#[derive(Serialize",
        "impl Clone for KucOpaqueHostEffectBatch",
        "impl Serialize for KucOpaqueHostEffectBatch",
        "impl std::fmt::Display for KucOpaqueHostEffectBatch",
        "pub fn payload",
        "pub fn target",
        "pub fn handler",
        "pub fn readback",
        "pub fn semantic",
    ] {
        assert!(
            !batch_contract.contains(forbidden),
            "opaque host effect batch exposed forbidden public API: {forbidden}"
        );
    }

    assert!(batch_contract.contains("pub fn from_handler"));
    assert!(batch_contract.contains("FnOnce() -> Result<(), KucOpaqueHostEffectError>"));
    assert!(batch_contract.contains("KucOpaqueHostEffectBatch(..)"));
}
