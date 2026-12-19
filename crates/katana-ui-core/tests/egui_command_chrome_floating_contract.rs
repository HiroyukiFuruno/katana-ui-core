#![cfg(feature = "egui")]

use katana_ui_core::egui::command_chrome::{
    CommandChromePaintOperationKind, CommandChromePaintStyle, CommandChromePaintTexture,
    CommandChromeRasterStyle, EguiCommandChromeAdapter, EguiCommandChromeDrawLayer,
    EguiCommandChromeFloatingArtifactFrame, EguiCommandChromeFloatingOutput,
};

use katana_ui_core::interaction::placement::{Rect, Size};

use katana_ui_core::molecule::RgbaColor;

use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeDisplayMode, CommandChromeDropdown,
    CommandChromeDropdownCloseReason, CommandChromeDropdownItem, CommandChromeDropdownTrigger,
    CommandChromeToolbar, CommandChromeToolbarEvent, FloatingCommandToolbar,
    FloatingCommandToolbarAction, FloatingCommandToolbarCloseReason, FloatingCommandToolbarEvent,
    FloatingCommandToolbarLayout, FloatingCommandToolbarPresentation,
    FloatingCommandToolbarVisibility,
};

use katana_ui_core::render_model::{UiIconProps, UiNodeId};

use katana_ui_core::theme::{FontFamily, FontToken};

const SCREEN_WIDTH: f32 = 640.0;

const SCREEN_HEIGHT: f32 = 160.0;

#[test]
fn actual_egui_floating_toolbar_keeps_disabled_actions_inert_and_esc_closes() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut floating = floating(true);
    let _ = floating.apply_action(FloatingCommandToolbarAction::Open);
    let mut initial = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        Vec::new(),
        &mut initial,
    );
    let initial = expect_output(initial);
    let action_point = center(
        initial
            .record
            .as_ref()
            .expect("the open toolbar had no frame record")
            .toolbar
            .actions[0]
            .bounds,
    );

    let mut press = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        vec![pointer_button(action_point, true)],
        &mut press,
    );
    let mut release = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        vec![pointer_button(action_point, false)],
        &mut release,
    );
    assert!(expect_output(release).events.is_empty());

    let mut escape = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        vec![key_event(egui::Key::Escape)],
        &mut escape,
    );
    let escape = expect_output(escape);
    assert!(escape.record.is_none());
    assert!(escape.artifact.is_none());
    assert!(
        escape
            .events
            .contains(&FloatingCommandToolbarEvent::Closed {
                reason: FloatingCommandToolbarCloseReason::Escape,
            })
    );
    assert!(
        escape
            .events
            .contains(&FloatingCommandToolbarEvent::FocusReturnRequested {
                target: UiNodeId::new("editor-surface"),
            })
    );
}

fn plan_texture(
    artifact: &EguiCommandChromeFloatingArtifactFrame,
    layer: EguiCommandChromeDrawLayer,
) -> Option<(
    katana_ui_core::render_model::UiRect,
    &CommandChromePaintTexture,
)> {
    artifact.paint_plan.operations.iter().find_map(|operation| {
        (operation.layer == layer)
            .then_some(&operation.kind)
            .and_then(|kind| match kind {
                CommandChromePaintOperationKind::Texture {
                    bounds: operation_bounds,
                    texture,
                } => Some((*operation_bounds, texture)),
                CommandChromePaintOperationKind::Fill { .. }
                | CommandChromePaintOperationKind::RoundedFill { .. } => None,
            })
    })
}

fn key_event(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::default(),
    }
}

#[path = "egui_command_chrome_floating_contract/actual_egui_floating_dropdown.rs"]
mod actual_egui_floating_dropdown;

#[path = "egui_command_chrome_floating_contract/actual_egui_floating.rs"]
mod actual_egui_floating;
use actual_egui_floating::pointer_button;

#[path = "egui_command_chrome_floating_contract/actual_egui_floating_toolbar.rs"]
mod actual_egui_floating_toolbar;
use actual_egui_floating_toolbar::center;

#[path = "egui_command_chrome_floating_contract/controlled_floating_presentation_uses.rs"]
mod controlled_floating_presentation_uses;

#[path = "egui_command_chrome_floating_contract/bounds_fill_plan.rs"]
mod bounds_fill_plan;
use bounds_fill_plan::{plan_fill_bounds, plan_has_fill, run_frame, run_frame_preserving_textures};

#[path = "egui_command_chrome_floating_contract/floating_icon_artifact.rs"]
mod floating_icon_artifact;
use floating_icon_artifact::{expect_output, floating, floating_menu, icon, raster_style};
