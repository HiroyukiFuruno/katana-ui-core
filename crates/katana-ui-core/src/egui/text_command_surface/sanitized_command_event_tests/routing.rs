#[test]
fn floating_toolbar_activation_routes_only_to_floating_opaque_target_once() {
    let top_calls = Rc::new(RefCell::new(0_u32));
    let floating_calls = Rc::new(RefCell::new(0_u32));
    let top_bytes = b"top-target-secret";
    let floating_bytes = b"floating-target-secret";
    let floating_action_id = format!(
        "kuc-command-{}",
        hex::encode(Sha256::digest(floating_bytes))
    );

    let top_projection = single_action_projection(
        "トップ 日本語 ⭐️",
        "トップ操作 日本語 ⭐️",
        counting_target(top_bytes, &top_calls),
    );
    let floating_projection = single_action_projection(
        "フローティング 日本語 ⭐️",
        "フローティング操作 日本語 ⭐️",
        counting_target(floating_bytes, &floating_calls),
    );

    let mut transports = route_command_events(
        Some(&top_projection),
        Some(&floating_projection),
        &[CommandChromeToolbarEvent::OverflowOpened],
        &[FloatingCommandToolbarEvent::Toolbar {
            event: CommandChromeToolbarEvent::CommandActivated {
                action_id: floating_action_id.into(),
            },
        }],
        17,
        "root-fingerprint",
    )
    .expect("floating activation routes");

    assert_eq!(transports.len(), 1);
    assert_opaque_floating_transport_debug(&transports);

    let transport = transports.first_mut().expect("one floating transport");
    assert_eq!(transport.invoke_once(), Ok(()));
    assert_eq!(*floating_calls.borrow(), 1);
    assert_eq!(*top_calls.borrow(), 0);
    assert_eq!(
        transport.invoke_once(),
        Err(SanitizedCommandCapabilityRejection::Missing)
    );
    assert_eq!(*floating_calls.borrow(), 1);
    assert_eq!(*top_calls.borrow(), 0);
}

#[test]
fn top_toolbar_activation_routes_opaque_target_and_filters_disabled_items() {
    let disabled_calls = Rc::new(RefCell::new(0_u32));
    let ready_calls = Rc::new(RefCell::new(0_u32));
    let top_projection = ready_and_disabled_projection(&ready_calls, &disabled_calls);

    let id_missing = format!("kuc-command-{}", hex::encode(Sha256::digest(b"disabled")));
    let transports = route_command_events(
        Some(&top_projection),
        None,
        &[CommandChromeToolbarEvent::CommandActivated {
            action_id: id_missing.into(),
        }],
        &[],
        2,
        "root-fingerprint",
    )
    .expect("missing due disabled state");
    assert!(transports.is_empty());

    let ready_id = format!("kuc-command-{}", hex::encode(Sha256::digest(b"ready")));
    let mut transports = route_command_events(
        Some(&top_projection),
        None,
        &[CommandChromeToolbarEvent::CommandActivated {
            action_id: ready_id.into(),
        }],
        &[],
        2,
        "root-fingerprint",
    )
    .expect("top path should be available");
    assert_eq!(transports.len(), 1);
    assert_eq!(*ready_calls.borrow(), 0);
    assert_eq!(transports[0].invoke_once(), Ok(()));
    assert_eq!(*ready_calls.borrow(), 1);
    assert_eq!(
        transports[0].invoke_once(),
        Err(SanitizedCommandCapabilityRejection::Missing)
    );
    assert_eq!(*ready_calls.borrow(), 1);
    assert_eq!(*disabled_calls.borrow(), 0);
}

#[test]
fn dropdown_routes_missing_item_as_error_and_accepts_matching_submenu_item() {
    let dropdown_calls = Rc::new(RefCell::new(0_u32));
    let projection = dropdown_projection(&dropdown_calls);
    let action_id = format!(
        concat!("kuc-command-", "{}"),
        hex::encode(Sha256::digest(b"root"))
    );
    let wrong_item_id = format!("kuc-dropdown-{}", hex::encode(Sha256::digest(b"other")));

    assert!(matches!(
        route_command_events(
            Some(&projection),
            None,
            &[CommandChromeToolbarEvent::DropdownItemActivated {
                action_id: action_id.clone().into(),
                item_id: wrong_item_id.into(),
            }],
            &[],
            2,
            "root-fingerprint",
        ),
        Err(SanitizedCommandCapabilityRejection::Missing)
    ));

    let leaf_id = format!("kuc-dropdown-{}", hex::encode(Sha256::digest(b"sub")));
    let mut transports = route_command_events(
        Some(&projection),
        None,
        &[CommandChromeToolbarEvent::DropdownItemActivated {
            action_id: action_id.into(),
            item_id: leaf_id.into(),
        }],
        &[],
        2,
        "root-fingerprint",
    )
    .expect("dropdown item exists");
    assert_eq!(transports.len(), 1);
    assert_eq!(*dropdown_calls.borrow(), 0);
    assert_eq!(transports[0].invoke_once(), Ok(()));
    assert_eq!(*dropdown_calls.borrow(), 1);
}

fn counting_target(bytes: &[u8], calls: &Rc<RefCell<u32>>) -> SanitizedCommandTarget {
    let calls = Rc::clone(calls);
    SanitizedCommandTarget::from_opaque_bytes(bytes.to_vec()).with_unit_capability(move || {
        *calls.borrow_mut() += 1;
        Ok::<(), ()>(())
    })
}
fn single_action_projection(
    group: &str,
    label: &str,
    target: SanitizedCommandTarget,
) -> SanitizedCommandProjection {
    SanitizedCommandProjection::new([
        SanitizedCommandGroup::new(0, group).item(SanitizedCommandItem::new(target, 0, label))
    ])
}
fn ready_and_disabled_projection(
    ready_calls: &Rc<RefCell<u32>>,
    disabled_calls: &Rc<RefCell<u32>>,
) -> SanitizedCommandProjection {
    SanitizedCommandProjection::new([SanitizedCommandGroup::new(1, "top")
        .item(
            SanitizedCommandItem::new(counting_target(b"disabled", disabled_calls), 0, "disabled")
                .enabled_state(false),
        )
        .item(SanitizedCommandItem::new(
            counting_target(b"ready", ready_calls),
            1,
            "ready",
        ))])
}
fn dropdown_projection(dropdown_calls: &Rc<RefCell<u32>>) -> SanitizedCommandProjection {
    let dropdown_item =
        SanitizedCommandDropdownItem::new(counting_target(b"sub", dropdown_calls), 0, "leaf");
    let action = SanitizedCommandItem::new(
        SanitizedCommandTarget::from_opaque_bytes(b"root"),
        0,
        "root",
    )
    .dropdown_item(dropdown_item);
    SanitizedCommandProjection::new([SanitizedCommandGroup::new(1, "top").item(action)])
}

fn assert_opaque_floating_transport_debug(
    transports: &[super::SanitizedCommandActivationTransport],
) {
    let transport_debug = format!("{transports:?}");
    for forbidden in [
        "top-target-secret",
        "floating-target-secret",
        "トップ操作 日本語 ⭐️",
        "フローティング操作 日本語 ⭐️",
    ] {
        assert!(
            !transport_debug.contains(forbidden),
            "transport Debug leaked `{forbidden}`: {transport_debug}"
        );
    }
}
