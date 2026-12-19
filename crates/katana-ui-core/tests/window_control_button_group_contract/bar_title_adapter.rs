use super::*;

#[test]
fn options_expose_controls_position_size_and_visibility_only() {
    let options = WindowControlButtonGroupOptions {
        controls: vec![WindowControlKind::Close, WindowControlKind::Restore],
        position: WindowControlsPosition::Leading,
        visibility: WindowControlVisibility::Always,
        size: WindowControlSize::Compact,
    };
    let group = WindowControlButtonGroup::new("window-controls").options(options);
    assert_eq!(2, group.options_ref().controls.len());
    assert!(!group.state().state_id().as_str().is_empty());
    let node = UiNode::from(group);

    assert_eq!(UiNodeKind::WindowControlButtonGroup, node.kind());
    assert_eq!("window-controls", node.props().label);
    assert_eq!(UiJustifyContent::Start, node.props().common.justify_content);
    assert_eq!(2, node.children().len());
    assert!(
        node.children()
            .iter()
            .all(|it| it.kind() == UiNodeKind::Button)
    );
}

#[test]
fn public_contract_excludes_title_bar_and_draggable_regions() {
    let public_surface =
        include_str!("../../src/molecule/selection/window_control_button_group/options.rs");

    assert!(!public_surface.contains("draggable"));
    assert!(!public_surface.contains("title"));
    assert!(!public_surface.contains("TitleBar"));
}

#[test]
fn position_changes_layout_contract_without_title_bar_ownership() {
    let trailing = UiNode::from(WindowControlButtonGroup::new("trailing").options(
        WindowControlButtonGroupOptions {
            position: WindowControlsPosition::Trailing,
            ..WindowControlButtonGroupOptions::default()
        },
    ));
    let auto = UiNode::from(WindowControlButtonGroup::new("auto").options(
        WindowControlButtonGroupOptions {
            position: WindowControlsPosition::Auto,
            ..WindowControlButtonGroupOptions::default()
        },
    ));

    assert_eq!(
        UiJustifyContent::End,
        trailing.props().common.justify_content
    );
    assert_eq!(UiJustifyContent::Start, auto.props().common.justify_content);
    assert!(
        trailing
            .children()
            .iter()
            .all(|it| it.children().is_empty())
    );
}

#[test]
fn adapter_dispatch_request_maps_all_control_events_to_window_commands() -> Result<(), String> {
    let window_id = WindowId::new("main-window");

    let cases = [
        (
            WindowControlKind::Close,
            WindowCommand::Close {
                window_id: window_id.clone(),
            },
        ),
        (
            WindowControlKind::Minimize,
            WindowCommand::Minimize {
                window_id: window_id.clone(),
            },
        ),
        (
            WindowControlKind::Maximize,
            WindowCommand::Maximize {
                window_id: window_id.clone(),
            },
        ),
        (
            WindowControlKind::Restore,
            WindowCommand::Restore {
                window_id: window_id.clone(),
            },
        ),
    ];

    for (control, command) in cases {
        let event = WindowControlButtonGroupEvent::ControlPressed { which: control };
        assert_eq!(
            Some(command.clone()),
            event.window_command(window_id.clone())
        );
        let request = WindowControlDispatchRequest::from_event(event, window_id.clone())
            .ok_or_else(|| "control press must become adapter dispatch request".to_string())?;

        assert_eq!(window_id, request.window_id);
        assert_eq!(control, request.control);
        assert_eq!(command, request.command());
    }
    Ok(())
}

#[test]
fn adapter_extension_carries_window_control_without_owning_title_bar_layout() {
    let request =
        WindowControlDispatchRequest::new(WindowId::new("main-window"), WindowControlKind::Close);
    let extension = AdapterExtension::WindowControl(request.clone());
    let adapter_contract_source = concat!(
        include_str!("../../src/adapter_contract/mod.rs"),
        include_str!("../../src/adapter_contract/adapter_contract_model/event_sink_request.rs"),
    );

    assert_eq!(AdapterExtension::WindowControl(request), extension);
    assert!(!adapter_contract_source.contains("TitleBar"));
    assert!(!adapter_contract_source.contains("DraggableRegion"));
}

#[test]
fn adapter_dispatch_ignores_state_only_window_control_events() {
    let window_id = WindowId::new("main-window");
    let visibility = WindowControlButtonGroupEvent::VisibilityChanged { visible: true };
    let fullscreen = WindowControlButtonGroupEvent::FullscreenChanged { fullscreen: true };

    assert_eq!(None, visibility.window_command(window_id.clone()));
    assert_eq!(None, fullscreen.window_command(window_id.clone()));
    assert_eq!(
        None,
        WindowControlDispatchRequest::from_event(visibility, window_id.clone())
    );
    assert_eq!(
        None,
        WindowControlDispatchRequest::from_event(fullscreen, window_id)
    );
}

pub(super) fn render_with_size(size: WindowControlSize) -> UiNode {
    UiNode::from(WindowControlButtonGroup::new("window-controls").options(
        WindowControlButtonGroupOptions {
            controls: vec![WindowControlKind::Close],
            size,
            ..WindowControlButtonGroupOptions::default()
        },
    ))
}
