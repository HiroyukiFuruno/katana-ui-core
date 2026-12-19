use super::*;

#[test]
fn synchronize_maps_process_errors_to_the_public_error_contract() {
    let factory = SanitizedDocumentRootFactory::new();
    let mut root = factory
        .retain(input(3, b"one", "a"))
        .expect("retain succeeds");

    assert_eq!(
        root.synchronize(input(4, b"two", "b")),
        Err(SanitizedDocumentRootFactoryError::IdentityChanged)
    );
    assert_eq!(
        root.synchronize(input(2, b"one", "b")),
        Err(SanitizedDocumentRootFactoryError::StaleRevision {
            current: 3,
            received: 2,
        })
    );
    assert_eq!(
        root.synchronize(input(3, b"one", "b")),
        Err(SanitizedDocumentRootFactoryError::RevisionConflict { revision: 3 })
    );
}

#[test]
fn readonly_is_revisioned_and_exposed_to_accesskit() {
    let factory = SanitizedDocumentRootFactory::new();
    let mut root = factory
        .retain(input(1, b"readonly", "本文 ⭐️"))
        .expect("retain succeeds");
    assert_eq!(
        root.synchronize(input(1, b"readonly", "本文 ⭐️").with_readonly(true)),
        Err(SanitizedDocumentRootFactoryError::RevisionConflict { revision: 1 })
    );

    assert!(
        root.synchronize(input(2, b"readonly", "本文 ⭐️").with_readonly(true))
            .expect("new revision synchronizes")
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let (output, frame) = run_root_frame_events(&context, &mut root, Vec::new());
    assert!(
        frame
            .output
            .evidence_text
            .record
            .frame
            .accessibility
            .root
            .readonly
    );
    let node = output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.role() == egui::accesskit::Role::TextInput
                    || node.role() == egui::accesskit::Role::MultilineTextInput)
                    .then_some(node)
            })
        })
        .expect("readonly text input is exposed to AccessKit");
    assert!(node.is_read_only());
}

#[test]
fn readonly_does_not_assign_semantics_to_an_enabled_opaque_command() {
    let calls = Rc::new(RefCell::new(0));
    let projection = readonly_opaque_command_projection(&calls);
    let mut root = SanitizedDocumentRootFactory::new()
        .retain(
            input(1, b"readonly-command", "本文 ⭐️")
                .with_readonly(true)
                .with_command_projection(projection),
        )
        .expect("retain succeeds");
    let context = egui::Context::default();
    context.enable_accesskit();
    let (output, _) = run_command_root_frame(&context, &mut root, Vec::new());
    let (node, _) = command_node(&output, "opaque action");
    let (_, released) = run_command_root_frame(&context, &mut root, vec![accesskit_click(node)]);
    assert_eq!(
        released
            .command_events
            .borrow()
            .as_ref()
            .map_or(0, Vec::len),
        1
    );
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
    };
    released
        .forward_events_once(&mut forwarder)
        .expect("opaque command forwards");
    assert_eq!(*calls.borrow(), 1);
    assert_eq!(root.process.input.snapshot, "本文 ⭐️");
}

pub(super) fn readonly_opaque_command_projection(
    calls: &Rc<RefCell<usize>>,
) -> super::super::super::SanitizedCommandProjection {
    super::super::super::SanitizedCommandProjection::new([
        super::super::super::SanitizedCommandGroup::new(1, "generic").item(
            super::super::super::SanitizedCommandItem::new(
                super::super::super::SanitizedCommandTarget::from_opaque_bytes([
                    READONLY_OPAQUE_COMMAND_TARGET_BYTE,
                ])
                .with_unit_capability({
                    let calls = calls.clone();
                    move || {
                        *calls.borrow_mut() += 1;
                        Ok::<(), ()>(())
                    }
                }),
                1,
                "opaque action",
            )
            .with_icon(crate::render_model::UiIconProps::new("<svg/>")),
        ),
    ])
}

pub(super) fn assert_readonly_input_focused(focused: &super::super::SanitizedDocumentRootFrame) {
    assert!(
        focused
            .output
            .evidence_text
            .record
            .frame
            .accessibility
            .root
            .focused
    );
}
