use super::*;

pub(super) fn lease_without_resolver(
    revision: u64,
    router_events: Rc<RefCell<usize>>,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"context-enabled-root".to_vec(),
        presentation(),
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        move |context: KucRootEventBatchContext| {
            if !context.context_menu_events().is_empty() {
                *router_events.borrow_mut() += context.context_menu_events().len();
                Ok(Some(KucOpaqueHostEffectBatch::from_handler(|| Ok(()))))
            } else {
                Ok(None)
            }
        },
    )
}

#[test]
fn resolver_failure_returns_typed_error_without_reusing_previous_success() {
    let context = egui::Context::default();
    let router_events = Rc::new(RefCell::new(0));
    let marker = KucContextMenuEnabledResolverError;
    assert_eq!(marker.to_string(), "context-menu enabled resolver failed");
    assert_eq!(format!("{marker:?}"), "KucContextMenuEnabledResolverError");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, |_, _| Ok(true), router_events))
        .expect("root");
    let (initial, _) = frame(&context, &mut root, Vec::new()).expect("initial frame");
    let mut open = initial
        .interaction_locator()
        .request_context_open()
        .expect("context target");
    let mut open_input = egui::RawInput::default();
    open.apply_to_raw_input_once(&mut open_input)
        .expect("open input");
    assert_eq!(
        open_input
            .events
            .iter()
            .filter(|event| {
                matches!(
                    event,
                    egui::Event::PointerButton {
                        button: egui::PointerButton::Secondary,
                        ..
                    }
                )
            })
            .count(),
        2
    );
    root.synchronize_with_lease(lease(2, |_, _| Ok(true), Rc::new(RefCell::new(0))))
        .expect("open lease");
    frame(&context, &mut root, open_input.events).expect("opened frame");
    let error = root
        .synchronize_with_lease(lease(3, move |_, _| Err(marker), Rc::new(RefCell::new(0))))
        .and_then(|_| frame(&context, &mut root, Vec::new()).map(|_| ()))
        .expect_err("resolver failure");
    assert!(matches!(
        error,
        EguiTextCommandSurfaceRootFactoryError::ContextMenuEnabledResolver(_)
    ));
    root.synchronize_with_lease(lease(4, |_, _| Ok(false), Rc::new(RefCell::new(0))))
        .expect("recovery lease");
    frame(&context, &mut root, Vec::new()).expect("recovery frame");
}

#[test]
fn resolver_lease_keeps_duplicate_stale_and_identity_guards() {
    let router_events = Rc::new(RefCell::new(0));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(
            2,
            |_, enabled| Ok(enabled),
            Rc::clone(&router_events),
        ))
        .expect("root");
    assert!(matches!(
        root.synchronize_with_lease(lease(
            2,
            |_, enabled| Ok(enabled),
            Rc::clone(&router_events),
        )),
        Err(EguiTextCommandSurfaceRootFactoryError::DuplicateLease { revision: 2 })
    ));
    assert!(matches!(
        root.synchronize_with_lease(lease(
            1,
            |_, enabled| Ok(enabled),
            Rc::clone(&router_events),
        )),
        Err(EguiTextCommandSurfaceRootFactoryError::DuplicateLease { revision: 1 })
    ));
    assert!(matches!(
        root.synchronize_with_lease(lease_for_target(
            3,
            b"different-context-root",
            |_, enabled| Ok(enabled),
            router_events,
        )),
        Err(EguiTextCommandSurfaceRootFactoryError::IdentityChanged)
    ));
}

#[test]
fn resolver_can_be_removed_by_a_new_plain_lease() {
    let context = egui::Context::default();
    let calls = Rc::new(RefCell::new(0usize));
    let calls_for_resolver = Rc::clone(&calls);
    let router_events = Rc::new(RefCell::new(0));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(
            1,
            move |_, enabled| {
                *calls_for_resolver.borrow_mut() += 1;
                Ok(enabled)
            },
            Rc::clone(&router_events),
        ))
        .expect("root");
    let (initial, _) = frame(&context, &mut root, Vec::new()).expect("initial frame");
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
        move |_, enabled| {
            *calls_for_open.borrow_mut() += 1;
            Ok(enabled)
        },
        Rc::clone(&router_events),
    ))
    .expect("resolver lease");
    frame(&context, &mut root, input.events).expect("resolver frame");
    let queried = *calls.borrow();
    assert!(queried > 0);
    root.synchronize_with_lease(lease_without_resolver(3, router_events))
        .expect("plain lease");
    frame(&context, &mut root, Vec::new()).expect("plain lease frame");
    assert_eq!(*calls.borrow(), queried);
}
