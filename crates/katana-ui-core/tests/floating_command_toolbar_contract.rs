use katana_ui_core::interaction::placement::{Placement, PlacementResult, Point, Rect, Size};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeDisplayMode, CommandChromeToolbar,
    CommandChromeToolbarAction, FloatingCommandToolbar, FloatingCommandToolbarAction,
    FloatingCommandToolbarCloseReason, FloatingCommandToolbarEvent, FloatingCommandToolbarLayout,
    FloatingCommandToolbarVisibility,
};

use katana_ui_core::render_model::{UiIconProps, UiNodeId};

#[test]
fn consumer_surface_click_closes_once_and_requests_focus_return_once() {
    let mut toolbar =
        floating_toolbar(default_layout()).focus_return_target(UiNodeId::new("surface"));
    let _ = toolbar.apply_action(FloatingCommandToolbarAction::Open);

    assert_eq!(
        vec![
            FloatingCommandToolbarEvent::Closed {
                reason: FloatingCommandToolbarCloseReason::ConsumerSurfaceClick,
            },
            FloatingCommandToolbarEvent::FocusReturnRequested {
                target: UiNodeId::new("surface"),
            },
        ],
        toolbar.apply_action(FloatingCommandToolbarAction::Dismiss {
            reason: FloatingCommandToolbarCloseReason::ConsumerSurfaceClick,
        })
    );
    assert!(!toolbar.is_open());
    assert!(
        toolbar
            .apply_action(FloatingCommandToolbarAction::Dismiss {
                reason: FloatingCommandToolbarCloseReason::ConsumerSurfaceClick,
            })
            .is_empty()
    );
}

#[test]
fn outside_click_and_escape_use_explicit_close_reasons() {
    let mut toolbar = floating_toolbar(default_layout());
    let _ = toolbar.apply_action(FloatingCommandToolbarAction::Open);

    assert_eq!(
        vec![FloatingCommandToolbarEvent::Closed {
            reason: FloatingCommandToolbarCloseReason::OutsideClick,
        }],
        toolbar.apply_action(FloatingCommandToolbarAction::Dismiss {
            reason: FloatingCommandToolbarCloseReason::OutsideClick,
        })
    );

    let _ = toolbar.apply_action(FloatingCommandToolbarAction::Open);
    assert_eq!(
        vec![FloatingCommandToolbarEvent::Closed {
            reason: FloatingCommandToolbarCloseReason::Escape,
        }],
        toolbar.apply_action(FloatingCommandToolbarAction::Dismiss {
            reason: FloatingCommandToolbarCloseReason::Escape,
        })
    );
}

#[path = "floating_command_toolbar_contract/open_initial_without.rs"]
mod open_initial_without;
use open_initial_without::{default_layout, floating_toolbar};
