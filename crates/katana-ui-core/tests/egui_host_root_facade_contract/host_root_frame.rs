use super::*;

pub(super) fn host_frame_with_output(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
    width: f32,
) -> (
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    egui::FullOutput,
) {
    let mut frame = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(width, 720.0),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                frame = Some(root.show(ui).expect("host root show"));
            });
        },
    );
    output.textures_delta.clear();
    (frame.expect("host root frame"), output)
}

#[test]
fn host_root_fresh_lease_context_open_then_leaf_capture_preserves_context_state() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(host_context_lease(1))
        .expect("retain host root");

    root.synchronize_with_lease(host_context_lease(2))
        .expect("synchronize initial lease");
    let initial = host_frame(&context, &mut root, Vec::new());
    initial
        .forward_events_once(&mut CompileOnlyForwarder)
        .expect("forward initial frame once");
    let mut open_request = initial
        .interaction_locator()
        .request_context_open()
        .expect("initial context target");
    let mut open_input = egui::RawInput::default();
    open_request
        .apply_to_raw_input_once(&mut open_input)
        .expect("queue context opener");

    root.synchronize_with_lease(host_context_lease(3))
        .expect("synchronize opener lease");
    let opened = host_frame(&context, &mut root, open_input.events);
    opened
        .forward_events_once(&mut CompileOnlyForwarder)
        .expect("forward opener frame once");
    let mut leaf_request = opened
        .interaction_locator()
        .request(katana_ui_core::egui::text_command_surface::KucInteractionSelector::new(
            "context.save",
            katana_ui_core::egui::text_command_surface::KucInteractionActionClass::ContextMenuItem,
        ))
        .expect("context.save on opener frame");

    root.synchronize_with_lease(host_context_lease(4))
        .expect("synchronize leaf lease");
    let mut leaf_input = egui::RawInput::default();
    leaf_request
        .apply_to_raw_input_once(&mut leaf_input)
        .expect("queue context leaf");
    let captured = host_frame(&context, &mut root, leaf_input.events);
    captured
        .forward_events_once(&mut CompileOnlyForwarder)
        .expect("forward leaf frame once");
}

#[test]
fn host_root_complex_public_context_fixture_preserves_current_frame_context_leaf() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(complex_host_context_lease(1))
        .expect("retain complex host root");

    root.synchronize_with_lease(complex_host_context_lease(2))
        .expect("synchronize initial complex lease");
    let initial = host_frame(&context, &mut root, Vec::new());
    let mut open_request = initial
        .interaction_locator()
        .request_context_open()
        .expect("complex context target");
    let mut open_input = egui::RawInput::default();
    open_request
        .apply_to_raw_input_once(&mut open_input)
        .expect("queue complex context opener");

    root.synchronize_with_lease(complex_host_context_lease(3))
        .expect("synchronize complex opener lease");
    let opened = host_frame(&context, &mut root, open_input.events);
    assert!(opened
        .interaction_locator()
        .request(katana_ui_core::egui::text_command_surface::KucInteractionSelector::new(
            "context.save",
            katana_ui_core::egui::text_command_surface::KucInteractionActionClass::ContextMenuItem,
        ))
        .is_ok());
}

pub(super) fn compile_only_root_factory_signature(
    factory: &EguiTextCommandSurfaceRootFactory,
    token: EguiTextCommandSurfacePresentationToken,
) -> Result<EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceRootFactoryError> {
    factory.retain(token)
}

impl KucRootEventBatchForwarder for CompileOnlyForwarder {
    type Error = ();

    fn forward_root_event_batch(
        &mut self,
        _transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
}

#[test]
fn public_facade_compiles_with_opaque_tokens_and_one_shot_transport() {
    let _factory = EguiTextCommandSurfaceRootFactory::new();
    let _encoder = EguiTextCommandSurfaceHostProjectionEncoder::new();
    let _target = EguiTextCommandSurfaceHostTargetToken::from_opaque_bytes(b"host-target");
    let _forwarder = CompileOnlyForwarder;
    let _factory_signature = compile_only_root_factory_signature;
}

#[test]
fn host_projection_boundary_keeps_target_bytes_and_rgba_private() {
    let source = include_str!("../../src/egui/text_command_surface/host_root/types.rs");
    assert!(source.contains("pub struct EguiTextCommandSurfaceHostProjectionEncoder"));
    assert!(!source.contains("String::from_utf8"));
    assert!(
        !include_str!("../../src/egui/text_command_surface/host_root_facade.rs")
            .contains("pub fn rgba_pixels")
    );
    assert!(
        !include_str!("../../src/egui/text_command_surface/host_root_token_codec.rs")
            .contains("target.payload.to_vec()")
    );
}
