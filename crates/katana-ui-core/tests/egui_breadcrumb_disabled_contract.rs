#![cfg(feature = "egui")]

use std::{cell::RefCell, rc::Rc};

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    BreadcrumbProjectionLease, EguiTextCommandSurfaceHostProjectionEncoder,
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootEventTransport,
    EguiTextCommandSurfaceRootFactory, KucOpaqueHostEffectError, KucRootEventBatchContext,
    KucRootEventBatchDispatcher, KucRootEventBatchForwarder, NavigationActionPort, NavigationEntry,
    NavigationPortError, NavigationTarget, TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};

use katana_ui_core::molecule::selection::ContextMenuEvent;

use katana_ui_core::render_model::UiTextSpan;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

const VIEWPORT: egui::Vec2 = egui::vec2(900.0, 600.0);

const FOCUS_TRAVERSAL_LIMIT: usize = 40;

struct NavigationLog(Rc<RefCell<Vec<String>>>);

struct Forwarder;

#[test]
fn discarded_keyboard_breadcrumb_leaf_forwards_once() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = root(Rc::clone(&log));
    let context = egui::Context::default();
    let (_, initial) = frame(&context, &mut root, true, Vec::new());
    let (opened, opened_full) = frame(
        &context,
        &mut root,
        true,
        vec![click(node(&initial, "parent breadcrumb"))],
    );
    opened
        .forward_events_once(&mut Forwarder)
        .expect("open parent");
    let (branch, _) = frame(
        &context,
        &mut root,
        true,
        vec![click(node(&opened_full, "branch breadcrumb"))],
    );
    branch
        .forward_events_once(&mut Forwarder)
        .expect("open branch");
    let (_, leaf_full) = frame(&context, &mut root, true, Vec::new());
    let selected =
        focus_then_discard_enter(&context, &mut root, node(&leaf_full, "leaf breadcrumb"));
    selected
        .forward_events_once(&mut Forwarder)
        .expect("replayed leaf");
    assert_eq!(&*log.borrow(), &["leaf-target"]);
    assert!(selected.forward_events_once(&mut Forwarder).is_err());
}

#[path = "egui_breadcrumb_disabled_contract/frame.rs"]
mod frame;
use frame::{focus_then_discard_enter, frame, root};

#[path = "egui_breadcrumb_disabled_contract/click_forwarder_accesskit.rs"]
mod click_forwarder_accesskit;
use click_forwarder_accesskit::{click, node};
