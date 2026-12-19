#![cfg(feature = "egui")]

use std::{cell::RefCell, rc::Rc};

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    BreadcrumbProjectionLease, EguiTextCommandSurfaceHostProjectionEncoder,
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootEventTransport,
    EguiTextCommandSurfaceRootFactory, KucDialogControls, KucDialogTarget,
    KucOpaqueHostEffectError, KucRootEventBatchContext, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder, NavigationActionPort, NavigationEntry, NavigationPortError,
    NavigationTarget, PreviewControlsProjectionLease, PreviewOperation, SearchResultMode,
    SearchResultProjection, SelectionDialogProjection, SelectionDialogProjectionLease,
    TextCommandSurfaceStyle,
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

fn enter() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

#[path = "egui_modal_navigation_contract/forwarder.rs"]
mod forwarder;
use forwarder::{dialog, focus, frame, node};

#[path = "egui_modal_navigation_contract/navigation_modal_root.rs"]
mod navigation_modal_root;
