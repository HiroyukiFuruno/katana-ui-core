use super::*;

#[test]
fn resolver_projects_enabled_state_into_ax_and_locator_without_host_geometry() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let router_events = Rc::new(RefCell::new(0));
    let enabled = Rc::new(RefCell::new(false));
    let calls = Rc::new(RefCell::new(Vec::<(String, bool)>::new()));
    let enabled_for_resolver = Rc::clone(&enabled);
    let calls_for_resolver = Rc::clone(&calls);
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(
            1,
            move |id, enabled| {
                calls_for_resolver
                    .borrow_mut()
                    .push((id.to_owned(), enabled));
                Ok(*enabled_for_resolver.borrow())
            },
            Rc::clone(&router_events),
        ))
        .expect("root");

    let (initial, _) = frame(&context, &mut root, Vec::new()).expect("closed frame");
    assert!(
        calls.borrow().is_empty(),
        "closed frame must not query enabled state"
    );
    let mut open = initial
        .interaction_locator()
        .request_context_open()
        .expect("context target");
    let mut input = egui::RawInput::default();
    open.apply_to_raw_input_once(&mut input)
        .expect("open input");

    let calls_for_open = Rc::clone(&calls);
    root.synchronize_with_lease(lease(
        2,
        move |id, enabled| {
            calls_for_open.borrow_mut().push((id.to_owned(), enabled));
            Ok(false)
        },
        Rc::clone(&router_events),
    ))
    .expect("fresh lease");
    let (opened, output) = frame(&context, &mut root, input.events).expect("opened frame");
    let queried_ids = calls
        .borrow()
        .iter()
        .map(|(id, _)| id.clone())
        .collect::<Vec<_>>();
    assert!(queried_ids.iter().any(|id| id == "context.toggle"));
    assert!(queried_ids.iter().any(|id| id == "context.parent"));
    assert!(queried_ids.iter().any(|id| id == "context.child"));
    assert!(!queried_ids.iter().any(|id| id == "context.divider"));
    for id in ["context.toggle", "context.parent", "context.child"] {
        assert_eq!(
            queried_ids
                .iter()
                .filter(|candidate| candidate == &id)
                .count(),
            1
        );
    }
    assert!(
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| {
                update
                    .nodes
                    .iter()
                    .any(|(_, node)| node.label() == Some("Toggle") && node.is_disabled())
            })
    );
    assert!(
        opened
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "context.toggle",
                KucInteractionActionClass::ContextMenuItem,
            ))
            .is_err()
    );

    *enabled.borrow_mut() = true;
    let enabled_for_resolver = Rc::clone(&enabled);
    root.synchronize_with_lease(lease(
        3,
        move |_, _| Ok(*enabled_for_resolver.borrow()),
        Rc::clone(&router_events),
    ))
    .expect("enable lease");
    let (enabled_frame, enabled_output) =
        frame(&context, &mut root, Vec::new()).expect("enabled frame");
    assert_ne!(
        opened.record().accessibility_snapshot_hash(),
        enabled_frame.record().accessibility_snapshot_hash()
    );
    assert!(
        enabled_output
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| {
                update
                    .nodes
                    .iter()
                    .any(|(_, node)| node.label() == Some("Toggle") && !node.is_disabled())
            })
    );
    let mut click = enabled_frame
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "context.toggle",
            KucInteractionActionClass::ContextMenuItem,
        ))
        .expect("enabled locator request");
    let mut click_input = egui::RawInput::default();
    click
        .apply_to_raw_input_once(&mut click_input)
        .expect("click input");

    *enabled.borrow_mut() = false;
    let enabled_for_resolver = Rc::clone(&enabled);
    root.synchronize_with_lease(lease(
        4,
        move |_, _| Ok(*enabled_for_resolver.borrow()),
        Rc::clone(&router_events),
    ))
    .expect("disable lease");
    let (disabled_frame, disabled_output) =
        frame(&context, &mut root, click_input.events).expect("disabled frame");
    assert_ne!(
        enabled_frame.record().accessibility_snapshot_hash(),
        disabled_frame.record().accessibility_snapshot_hash()
    );
    assert!(
        disabled_output
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| {
                update
                    .nodes
                    .iter()
                    .any(|(_, node)| node.label() == Some("Toggle") && node.is_disabled())
            })
    );
    let mut blocked_forwarder = Forwarder::default();
    disabled_frame
        .forward_events_once(&mut blocked_forwarder)
        .expect("disabled frame forward");
    assert!(blocked_forwarder.activations.is_empty());
}
