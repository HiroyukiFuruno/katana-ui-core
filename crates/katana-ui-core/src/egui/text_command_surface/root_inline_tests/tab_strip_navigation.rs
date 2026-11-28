#[test]
fn tab_strip_navigation_forwards_enabled_previous_and_rejects_disabled_next()
-> Result<(), Box<dyn std::error::Error>> {
    let directions = Rc::new(RefCell::new(Vec::new()));
    let mut root = navigation_root(
        "tab-strip-navigation-root",
        "navigation-correlation",
        Rc::clone(&directions),
    )?;

    let context = context_for_test();
    let _ = render(&context, &mut root)?;
    let previous = egui::pos2(NAVIGATION_PREVIOUS_X, TAB_STRIP_POINTER_Y);
    let next = egui::pos2(NAVIGATION_NEXT_X, TAB_STRIP_POINTER_Y);
    let _ = click_primary_action(&context, &mut root, previous)?;
    assert_eq!(&[true], directions.borrow().as_slice());

    let _ = click_primary_action(&context, &mut root, next)?;
    assert_eq!(&[true], directions.borrow().as_slice());

    Ok(())
}

#[test]
fn tab_strip_accesskit_keyboard_and_same_frame_activation_forward_only_current_routes()
-> Result<(), Box<dyn std::error::Error>> {
    let directions = Rc::new(RefCell::new(Vec::new()));
    let mut root = navigation_root(
        "tab-strip-accesskit-root",
        "accesskit-navigation-correlation",
        Rc::clone(&directions),
    )?;

    let context = context_for_test();
    context.enable_accesskit();
    let access = navigation_accessibility(&context, &mut root)?;
    assert_accesskit_previous_activation(&context, &mut root, access.previous_node, &directions)?;
    let _ = click_primary_action(&context, &mut root, access.previous_bounds.center())?;
    let _ = render_with_input(
        &context,
        &mut root,
        egui::RawInput {
            events: vec![key_press(egui::Key::Enter)],
            ..egui::RawInput::default()
        },
    )?;
    assert_eq!(&[true, true, true], directions.borrow().as_slice());

    same_frame_pointer_keyboard_activation(&context, &mut root, access.previous_bounds.center())?;
    assert_eq!(
        &[true, true, true, true],
        directions.borrow().as_slice(),
        "pointer and keyboard activation in one frame must forward one proposal"
    );

    assert_disabled_accesskit_route(&context, &mut root, access.next_node, &directions)?;

    Ok(())
}

fn navigation_root(
    identity: &str,
    correlation: &str,
    directions: Rc<RefCell<Vec<bool>>>,
) -> Result<EguiTextCommandSurfaceRoot, Box<dyn std::error::Error>> {
    use crate::egui::text_command_surface::{
        TabStripControlPresentation, TabStripCorrelation, TabStripNavigationPresentation,
        TabStripProjection, TabStripProjectionLease, TabStripSurfaceCapabilities, TabStripText,
    };

    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(correlation.as_bytes()),
    )
    .capabilities(TabStripSurfaceCapabilities::new().previous_available(true))
    .navigation(TabStripNavigationPresentation::new(
        TabStripControlPresentation::new(
            TabStripText::new("Previous"),
            TabStripText::new("Previous tab"),
        ),
        TabStripControlPresentation::new(TabStripText::new("Next"), TabStripText::new("Next tab")),
    ));
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        identity,
        EguiTextCommandSurface::new(EguiTextSurfaceForTest::surface()),
    )?;
    root.attach_tab_strip(
        TabStripProjectionLease::new(projection)
            .with_proposal_port(NavigationTabStripPort(directions)),
    )?;
    Ok(root)
}

#[test]
fn tab_strip_trailing_control_maps_close_and_pinned_to_distinct_proposals()
-> Result<(), Box<dyn std::error::Error>> {
    use super::super::tab_strip_proposal_port::TabStripProposalOperationClass;
    let forwarded = Rc::new(RefCell::new(Vec::new()));
    let mut root = trailing_controls_root(Rc::clone(&forwarded))?;

    let context = context_for_test();
    let _ = render(&context, &mut root)?;
    let close = egui::pos2(TRAILING_CLOSE_X, TAB_STRIP_POINTER_Y);
    let unpin = egui::pos2(TRAILING_UNPIN_X, TAB_STRIP_POINTER_Y);
    for position in [close, unpin] {
        let _ = click_primary_action(&context, &mut root, position)?;
    }
    assert_eq!(
        [
            TabStripProposalOperationClass::RequestClose,
            TabStripProposalOperationClass::Unpin,
        ],
        forwarded.borrow().as_slice(),
    );

    Ok(())
}

fn trailing_controls_root(
    forwarded: Rc<
        RefCell<Vec<super::super::tab_strip_proposal_port::TabStripProposalOperationClass>>,
    >,
) -> Result<EguiTextCommandSurfaceRoot, Box<dyn std::error::Error>> {
    use crate::egui::text_command_surface::{
        TabStripControlPresentation, TabStripCorrelation, TabStripProjection,
        TabStripProjectionLease, TabStripTabCapabilities, TabStripTabDescriptor, TabStripTabTarget,
        TabStripText,
    };

    let normal = TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"closable"),
        TabStripText::new("A"),
    )
    .capabilities(TabStripTabCapabilities::new().closeable(true))
    .trailing_control(TabStripControlPresentation::new(
        TabStripText::new("Close"),
        TabStripText::new("Close tab"),
    ));
    let pinned = TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"pinned"),
        TabStripText::new("B"),
    )
    .capabilities(TabStripTabCapabilities::new().pinned(true))
    .trailing_control(TabStripControlPresentation::new(
        TabStripText::new("Unpin"),
        TabStripText::new("Unpin tab"),
    ));
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"trailing-correlation"),
    )
    .tab(normal)
    .tab(pinned);
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "tab-strip-trailing-root",
        EguiTextCommandSurface::new(EguiTextSurfaceForTest::surface()),
    )?;
    root.attach_tab_strip(
        TabStripProjectionLease::new(projection)
            .with_proposal_port(TrailingTabStripPort(forwarded)),
    )?;
    Ok(root)
}
#[path = "tab_strip_navigation/accesskit_support.rs"]
mod accesskit_support;
use accesskit_support::{
    assert_accesskit_previous_activation, assert_disabled_accesskit_route,
    navigation_accessibility, same_frame_pointer_keyboard_activation,
};
