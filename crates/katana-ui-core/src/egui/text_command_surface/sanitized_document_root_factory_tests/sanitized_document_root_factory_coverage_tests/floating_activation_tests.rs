#[test]
fn physical_floating_accesskit_snapshot_click_routes_one_opaque_target() {
    let calls = Rc::new(RefCell::new(0));
    let mut root = coverage_accesskit_floating_root(&calls);
    let context = egui::Context::default();
    context.enable_accesskit();
    let (output, selected) = select_floating_surface(&context, &mut root);
    let node = coverage_floating_accesskit_node(&output, &selected);

    let (_, activated) = run_root_frame_events(&context, &mut root, vec![accesskit_click(node)]);
    assert_eq!(activated.output.events().event_cardinality(), 0);
    assert_eq!(
        activated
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
    let receipt = activated
        .forward_events_once(&mut forwarder)
        .expect("AccessKit floating activation forwards");
    assert_eq!(*calls.borrow(), 1);
    assert_eq!(forwarder.calls, 1);
    assert_eq!(receipt.event_cardinality(), 1);
    assert_eq!(
        activated.forward_events_once(&mut forwarder),
        Err(SanitizedDocumentRootEventForwardError::AlreadyConsumed)
    );
    assert_eq!(forwarder.calls, 1);
    coverage_assert_floating_debug(
        &activated,
        &receipt,
        &forwarder,
        "floating-accesskit-target-secret",
    );
}

const COVERAGE_FLOATING_FOCUS_STEP_LIMIT: usize = 8;

fn coverage_assert_floating_debug(
    activated: &impl std::fmt::Debug,
    receipt: &impl std::fmt::Debug,
    forwarder: &RecordingForwarder,
    target_secret: &str,
) {
    for forbidden in [
        target_secret,
        "浮遊操作 日本語",
        "太字 日本語",
        "panel_bounds",
        "actions",
    ] {
        assert!(!format!("{activated:?}").contains(forbidden));
        assert!(!format!("{receipt:?}").contains(forbidden));
        assert!(
            !forwarder
                .transport_debug
                .as_deref()
                .expect("transport debug")
                .contains(forbidden)
        );
    }
}

fn coverage_accesskit_floating_root(calls: &Rc<RefCell<usize>>) -> super::SanitizedDocumentRoot {
    use crate::egui::text_command_surface::{
        SanitizedCommandGroup, SanitizedCommandItem, SanitizedCommandProjection,
        SanitizedCommandTarget,
    };
    let projection =
        SanitizedCommandProjection::new([SanitizedCommandGroup::new(0, "浮遊操作 日本語 ⭐️")
            .item(SanitizedCommandItem::new(
                SanitizedCommandTarget::from_opaque_bytes(
                    b"floating-accesskit-target-secret".to_vec(),
                )
                .with_unit_capability({
                    let calls = calls.clone();
                    move || {
                        *calls.borrow_mut() += 1;
                        Ok::<(), ()>(())
                    }
                }),
                0,
                "太字 日本語 ⭐️",
            ))]);
    SanitizedDocumentRootFactory::new()
        .retain(
            input(1, b"floating-accesskit-document", "本文 日本語 ⭐️👩‍💻")
                .with_floating_command_projection(projection),
        )
        .expect("retain succeeds")
}

fn coverage_floating_accesskit_node(
    output: &egui::FullOutput,
    selected: &super::SanitizedDocumentRootFrame,
) -> egui::accesskit::NodeId {
    let floating = selected
        .output
        .floating
        .as_ref()
        .and_then(|value| value.record.as_ref())
        .expect("selection opens floating");
    let action_bounds = floating
        .toolbar
        .actions
        .first()
        .expect("floating action record")
        .bounds;
    let (node, _) = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("current AccessKit snapshot")
        .nodes
        .iter()
        .find_map(|(node_id, node)| {
            let bounds = node.bounds()?;
            let matches_action = node.role() == egui::accesskit::Role::Button
                && bounds.x0 as i32 == action_bounds.x
                && bounds.y0 as i32 == action_bounds.y
                && bounds.x1 as i32 == action_bounds.x.saturating_add_unsigned(action_bounds.width)
                && bounds.y1 as i32
                    == action_bounds
                        .y
                        .saturating_add_unsigned(action_bounds.height);
            matches_action.then_some((*node_id, bounds))
        })
        .expect("floating action node from current snapshot");

    node
}

#[path = "floating_activation_tests/keyboard_floating_coverage.rs"]
mod keyboard_floating_coverage;
