const RGBA_CHANNELS: usize = 4;

use super::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceRootFactory,
};

use crate::atom::TextArea;

use crate::egui::text_command_surface::{
    EguiTextCommandSurfacePresentation, KucGlobalAction, KucGlobalActionTarget,
    KucGlobalActionsProjection, KucGlobalShortcut, TextCommandSurfaceStyle,
};

use crate::render_model::{UiRect, UiStateId};

use crate::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

const WIDTH: u32 = 640;

const HEIGHT: u32 = 320;

struct Pixels {
    rgba: Vec<u8>,
    canvas: UiRect,
    trigger: egui::Rect,
    action: Option<egui::Rect>,
}

#[path = "global_action_pixel_tests/hidpi.rs"]
mod hidpi;

fn menu_background() -> [u8; RGBA_CHANNELS] {
    TextCommandSurfaceStyle::standard()
        .expect("style")
        .chrome_paint
        .action_rgba
}

fn retained_root() -> EguiTextCommandSurfaceHostRoot {
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1))
        .expect("root")
}

fn primary_click_events(center: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(center),
        egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn escape_events() -> Vec<egui::Event> {
    vec![egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]
}

fn assert_closed_trigger(frame: &Pixels, background: [u8; RGBA_CHANNELS]) {
    assert_eq!(
        pixel(
            frame,
            frame.trigger.min.x as i32 + 1,
            frame.trigger.min.y as i32 + 1
        ),
        background
    );
    assert!(frame.action.is_none());
}

fn assert_open_action(frame: &Pixels, background: [u8; RGBA_CHANNELS]) {
    let action = frame.action.expect("open action bounds");
    assert_eq!(
        pixel(frame, action.min.x as i32 + 1, action.min.y as i32 + 1),
        background
    );
    assert!(crop(frame, action).iter().any(|value| *value != background));
}

#[test]
fn global_menu_composite_has_measured_rows_and_removes_action_after_escape() {
    let menu_background = menu_background();
    let context = egui::Context::default();
    let mut root = retained_root();
    let closed = frame(&context, &mut root, Vec::new(), 1.0);
    assert_closed_trigger(&closed, menu_background);
    let opened = frame(
        &context,
        &mut root,
        primary_click_events(closed.trigger.center()),
        1.0,
    );
    assert_open_action(&opened, menu_background);
    let hidden = frame(&context, &mut root, escape_events(), 1.0);
    assert!(hidden.action.is_none());
}

fn global_shortcut_input() -> egui::RawInput {
    egui::RawInput {
        events: vec![egui::Event::Key {
            key: egui::Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        }],
        ..Default::default()
    }
}

#[path = "global_action_pixel_tests/empty_label_lease.rs"]
mod empty_label_lease;
use empty_label_lease::{crop, frame, lease, pixel};
