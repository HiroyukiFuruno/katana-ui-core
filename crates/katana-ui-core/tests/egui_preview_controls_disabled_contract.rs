#![cfg(feature = "egui")]

use std::{cell::RefCell, rc::Rc};

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootEventTransport, EguiTextCommandSurfaceRootFactory,
    KucOpaqueHostEffectError, KucRootEventBatchContext, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder, NavigationActionPort, NavigationEntry, NavigationPortError,
    NavigationTarget, PreviewControlsProjectionLease, PreviewOperation, TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};

use katana_ui_core::molecule::selection::ContextMenuEvent;

use katana_ui_core::render_model::{UiImageSurfaceProps, UiTextSpan};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

const VIEWPORT: egui::Vec2 = egui::vec2(900.0, 600.0);

const FOCUS_TRAVERSAL_LIMIT: usize = 40;

struct NavigationLog(Rc<RefCell<Vec<String>>>);

struct Forwarder;

#[test]
fn discarded_keyboard_and_accesskit_navigation_forward_each_once() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = root(Rc::clone(&log));
    let context = egui::Context::default();
    let (_, initial) = frame(&context, &mut root, true, Vec::new());
    let selected = focus_then_discard(
        &context,
        &mut root,
        node(&initial, "run preview action"),
        vec![enter(), click(node(&initial, "secondary preview action"))],
    );
    selected
        .forward_events_once(&mut Forwarder)
        .expect("mixed replay");
    assert_eq!(&*log.borrow(), &["run-target", "run-target"]);
    assert!(selected.forward_events_once(&mut Forwarder).is_err());
}

#[test]
fn discarded_keyboard_and_pointer_navigation_forward_each_once() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = root(Rc::clone(&log));
    let context = egui::Context::default();
    let (_, initial) = frame(&context, &mut root, true, Vec::new());
    let (_, focused) = frame(&context, &mut root, true, Vec::new());
    let mut events = vec![enter()];
    events.extend(primary_click(node_center(
        &focused,
        "secondary preview action",
    )));
    let selected = focus_then_discard(
        &context,
        &mut root,
        node(&initial, "run preview action"),
        events,
    );
    selected
        .forward_events_once(&mut Forwarder)
        .expect("mixed replay");
    assert_eq!(&*log.borrow(), &["run-target", "run-target"]);
    assert!(selected.forward_events_once(&mut Forwarder).is_err());
}

#[test]
fn coverage_regression_foreign_viewport_navigation_forwards_once_after_root_frame() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = root(Rc::clone(&log));
    let context = egui::Context::default();
    let (_, foreign) = foreign_frame(&context, &mut root, Vec::new());
    let (selected, _) = foreign_frame(
        &context,
        &mut root,
        vec![click(node(&foreign, "run preview action"))],
    );
    selected
        .forward_events_once(&mut Forwarder)
        .expect("foreign navigation");
    let _ = frame(&context, &mut root, true, Vec::new());
    let (normal, _) = foreign_frame(&context, &mut root, Vec::new());
    normal
        .forward_events_once(&mut Forwarder)
        .expect("foreign normal frame");
    assert_eq!(&*log.borrow(), &["run-target"]);
}

#[path = "egui_preview_controls_disabled_contract/node_enter_discard.rs"]
mod node_enter_discard;
use node_enter_discard::{enter, focus_then_discard, has_label, node, node_center};

#[path = "egui_preview_controls_disabled_contract/frame.rs"]
mod frame;
use frame::{discarded_frame, foreign_frame, frame, root};

#[path = "egui_preview_controls_disabled_contract/click_forwarder_accesskit.rs"]
mod click_forwarder_accesskit;
use click_forwarder_accesskit::{click, primary_click};
