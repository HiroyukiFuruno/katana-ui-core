use super::{EguiTextCommandSurfaceRootEventBatchForwardError, KucOpaqueHostEffectAttachError};
use crate::egui::text_command_surface::root::root_event::EguiTextCommandSurfaceRootEventBatch;
use crate::egui::text_command_surface::root::root_event::root_event_payload::RootEventPayload;
use crate::egui::text_command_surface::{KucOpaqueHostEffectBatch, KucOpaqueHostEffectError};

fn successful_effect() -> Result<(), KucOpaqueHostEffectError> {
    Ok(())
}

#[test]
fn debug_reports_only_closed_batch_metadata() {
    let mut batch = EguiTextCommandSurfaceRootEventBatch::new(
        RootEventPayload {
            text: Vec::new(),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        "opaque-batch-fingerprint".into(),
    );
    batch.set_root_metadata("opaque-root", 7);
    let debug = format!("{batch:?}");
    assert!(debug.contains("opaque-root"));
    assert!(debug.contains("state_revision: 7"));
    assert!(debug.contains("event_cardinality: 0"));
    assert!(!debug.contains("RootEventPayload"));
}

#[test]
fn current_context_with_consumed_transport_uses_empty_class_dispatches() {
    let batch = EguiTextCommandSurfaceRootEventBatch::new(
        RootEventPayload {
            text: vec![],
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        String::new(),
    );
    batch.transport.borrow_mut().take();

    let context = batch.current_context();
    assert_eq!(context.text_events().len(), 0);
    assert_eq!(context.toolbar_events().len(), 0);
    assert_eq!(context.class_dispatches()[0].event_count, 0);
    assert_eq!(context.class_dispatches()[4].event_count, 0);
}

#[test]
fn attach_opaque_host_effect_batch_reports_already_consumed_or_attached() {
    assert!(successful_effect().is_ok());
    let batch = EguiTextCommandSurfaceRootEventBatch::new(
        RootEventPayload {
            text: Vec::new(),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        String::new(),
    );
    batch.transport.borrow_mut().take();

    let batch = EguiTextCommandSurfaceRootEventBatch::new(
        RootEventPayload {
            text: Vec::new(),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        String::new(),
    );
    let effect = KucOpaqueHostEffectBatch::from_handler(successful_effect);
    assert!(batch.attach_opaque_host_effect_batch(effect).is_ok());
    assert_eq!(
        batch.attach_opaque_host_effect_batch(KucOpaqueHostEffectBatch::from_handler(
            successful_effect,
        )),
        Err(KucOpaqueHostEffectAttachError::AlreadyAttached)
    );
}

#[test]
fn attach_opaque_host_effect_batch_fails_if_transport_was_previously_consumed() {
    let batch = EguiTextCommandSurfaceRootEventBatch::new(
        RootEventPayload {
            text: Vec::new(),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        String::new(),
    );
    let mut forwarder = TestForwarder;
    let _ = batch.forward_once(&mut forwarder);
    assert_eq!(
        batch.attach_opaque_host_effect_batch(KucOpaqueHostEffectBatch::from_handler(
            successful_effect,
        )),
        Err(KucOpaqueHostEffectAttachError::AlreadyConsumed)
    );
}

#[test]
fn set_root_metadata_updates_correlation_fingerprint() {
    let batch = EguiTextCommandSurfaceRootEventBatch::new(
        RootEventPayload {
            text: Vec::new(),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        String::from("batch"),
    );
    let before = batch.current_context().correlation_fingerprint().to_owned();
    let mut batch = batch;
    batch.set_root_metadata("root-id", 7);

    let after = batch.current_context().correlation_fingerprint().to_owned();
    assert_ne!(before, after);
    assert_eq!(batch.current_context().root_identity(), "root-id");
}

struct TestForwarder;

impl crate::egui::text_command_surface::KucRootEventBatchForwarder for TestForwarder {
    type Error = ();

    fn forward_root_event_batch(
        &mut self,
        transport: crate::egui::text_command_surface::EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        assert_eq!(
            format!("{transport:?}"),
            "EguiTextCommandSurfaceRootEventTransport(..)"
        );
        Ok(())
    }
}

#[test]
fn current_context_reflects_root_identity_and_state_revision() {
    let mut batch = EguiTextCommandSurfaceRootEventBatch::new(
        RootEventPayload {
            text: vec![],
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        String::new(),
    );
    batch.set_root_metadata("identity", 12);
    let context = batch.current_context();
    assert_eq!(context.root_identity(), "identity");
    assert_eq!(context.state_revision(), 12);
}

#[test]
fn forward_once_reports_already_consumed_after_first_send() {
    let batch = EguiTextCommandSurfaceRootEventBatch::new(
        RootEventPayload {
            text: Vec::new(),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        String::new(),
    );
    let mut forwarder = TestForwarder;
    assert!(batch.forward_once(&mut forwarder).is_ok());
    assert!(matches!(
        batch.forward_once(&mut forwarder),
        Err(EguiTextCommandSurfaceRootEventBatchForwardError::AlreadyConsumed)
    ));
}
