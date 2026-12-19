use katana_ui_core::adapter_contract::{AdapterExtension, WindowControlDispatchRequest};

use katana_ui_core::molecule::selection::window_control_button_group::{
    WindowControlButtonGroup, WindowControlButtonGroupAction, WindowControlButtonGroupEvent,
    WindowControlButtonGroupOptions, WindowControlKind, WindowControlSize, WindowControlVisibility,
    WindowControlsPosition,
};

use katana_ui_core::render_model::{UiDimension, UiJustifyContent, UiNode, UiNodeKind};

use katana_ui_core::window::{WindowCommand, WindowId};

#[test]
fn pressing_controls_emits_typed_intent_events() {
    let mut group = WindowControlButtonGroup::new("window-controls");
    let events = group.apply_action(WindowControlButtonGroupAction::Press(
        WindowControlKind::Close,
    ));
    let window_id = WindowId::new("main");

    assert_eq!(
        vec![WindowControlButtonGroupEvent::ControlPressed {
            which: WindowControlKind::Close
        }],
        events
    );
    assert_eq!(
        Some(WindowCommand::Close {
            window_id: window_id.clone()
        }),
        events[0].window_command(window_id)
    );
    assert_eq!(events, group.state().events());
}

#[test]
fn hover_and_fullscreen_visibility_emit_state_events() {
    let mut group =
        WindowControlButtonGroup::new("window-controls").options(WindowControlButtonGroupOptions {
            visibility: WindowControlVisibility::FullscreenHover,
            ..WindowControlButtonGroupOptions::default()
        });

    let fullscreen_events = group.apply_action(WindowControlButtonGroupAction::SetFullscreen(true));
    assert_eq!(
        vec![
            WindowControlButtonGroupEvent::FullscreenChanged { fullscreen: true },
            WindowControlButtonGroupEvent::VisibilityChanged { visible: false },
        ],
        fullscreen_events
    );

    let hover_events = group.apply_action(WindowControlButtonGroupAction::SetHover(true));
    assert_eq!(
        vec![WindowControlButtonGroupEvent::VisibilityChanged { visible: true }],
        hover_events
    );
    assert!(group.state().visible());
    assert!(
        group
            .apply_action(WindowControlButtonGroupAction::SetHover(true))
            .is_empty()
    );
}

#[test]
fn hover_visibility_modes_render_stable_style_classes() {
    for (visibility, style_class) in [
        (WindowControlVisibility::Hover, "window-controls-hover"),
        (
            WindowControlVisibility::FullscreenHover,
            "window-controls-fullscreen-hover",
        ),
    ] {
        let node = UiNode::from(WindowControlButtonGroup::new("controls").options(
            WindowControlButtonGroupOptions {
                visibility,
                ..WindowControlButtonGroupOptions::default()
            },
        ));
        assert!(
            node.props()
                .style_classes
                .contains(&style_class.to_string())
        );
    }
}

#[test]
fn size_tokens_map_to_stable_pixel_contracts() {
    let compact = render_with_size(WindowControlSize::Compact);
    let default = render_with_size(WindowControlSize::Default);
    let tall = render_with_size(WindowControlSize::Tall);

    assert_eq!(
        UiDimension::px(WindowControlSize::Compact.pixels()),
        compact.children()[0].props().common.width
    );
    assert_eq!(
        UiDimension::px(WindowControlSize::Default.pixels()),
        default.children()[0].props().common.width
    );
    assert_eq!(
        UiDimension::px(WindowControlSize::Tall.pixels()),
        tall.children()[0].props().common.width
    );
}

#[path = "window_control_button_group_contract/bar_title_adapter.rs"]
mod bar_title_adapter;
use bar_title_adapter::render_with_size;
