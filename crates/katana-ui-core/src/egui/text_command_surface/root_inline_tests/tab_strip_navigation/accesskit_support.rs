use super::*;

pub(super) struct NavigationAccess {
    pub(super) previous_node: egui::accesskit::NodeId,
    pub(super) previous_bounds: egui::Rect,
    pub(super) next_node: egui::accesskit::NodeId,
}

pub(super) fn navigation_accessibility(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
) -> Result<NavigationAccess, Box<dyn std::error::Error>> {
    let (platform, initial) =
        render_with_platform_output(context, root, egui::RawInput::default())?;
    let (previous_node, previous_bounds, previous_disabled) =
        accesskit_button(&platform, "Previous tab")?;
    let (next_node, _, next_disabled) = accesskit_button(&platform, "Next tab")?;
    assert!(!previous_disabled);
    assert!(next_disabled);
    assert!(previous_bounds.width() > 0.0 && previous_bounds.height() > 0.0);
    assert_eq!(64, initial.frame().accessibility().snapshot_hash().len());
    let public_frame = format!("{:?}", initial.frame());
    for forbidden in ["Previous tab", "accesskit-navigation-correlation"] {
        assert!(!public_frame.contains(forbidden));
    }
    Ok(NavigationAccess {
        previous_node,
        previous_bounds,
        next_node,
    })
}

pub(super) fn assert_accesskit_previous_activation(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    previous_node: egui::accesskit::NodeId,
    directions: &Rc<RefCell<Vec<bool>>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let (platform, _) = render_with_platform_output(
        context,
        root,
        egui::RawInput {
            events: vec![accesskit_click(previous_node)],
            ..egui::RawInput::default()
        },
    )?;
    assert_eq!(&[true], directions.borrow().as_slice());
    assert!(platform.platform_output.accesskit_update.is_some());
    Ok(())
}

pub(super) fn same_frame_pointer_keyboard_activation(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    previous: egui::Pos2,
) -> Result<EguiTextCommandSurfaceRootOutput, Box<dyn std::error::Error>> {
    render_with_input(
        context,
        root,
        egui::RawInput {
            events: vec![pointer_button(previous, true)],
            ..egui::RawInput::default()
        },
    )?;
    Ok(render_with_input(
        context,
        root,
        egui::RawInput {
            events: vec![pointer_button(previous, false), key_press(egui::Key::Enter)],
            ..egui::RawInput::default()
        },
    )?)
}

pub(super) fn assert_disabled_accesskit_route(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    next_node: egui::accesskit::NodeId,
    directions: &Rc<RefCell<Vec<bool>>>,
) -> Result<(), Box<dyn std::error::Error>> {
    render_with_input(
        context,
        root,
        egui::RawInput {
            events: vec![accesskit_click(next_node)],
            ..egui::RawInput::default()
        },
    )?;
    assert_eq!(
        &[true, true, true, true],
        directions.borrow().as_slice(),
        "a disabled current-frame route must reject an AccessKit click"
    );
    Ok(())
}
