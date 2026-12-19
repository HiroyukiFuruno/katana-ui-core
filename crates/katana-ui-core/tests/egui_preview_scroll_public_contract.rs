#![cfg(feature = "egui")]

use katana_ui_core::egui::text_command_surface::{
    EditorViewportProjectionLease, EguiTextCommandSurfaceHostProjectionEncoder,
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfaceHostRootFrame, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootEventTransport, EguiTextCommandSurfaceRootFactory,
    KucRootEventBatchContext, KucRootEventBatchForwarder, NavigationActionPort, NavigationEntry,
    NavigationPortError, NavigationTarget, PreviewControlsProjectionLease, PreviewOperation,
    TextCommandSurfaceStyle,
};

use katana_ui_core::{
    atom::TextArea,
    render_model::{UiImageSurfaceProps, UiTextSpan},
    text_surface::{
        TextSurface, TextSurfaceEvent, TextSurfaceFocusRequest, TextSurfaceFocusRequestToken,
        TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
    },
};

use std::{cell::RefCell, rc::Rc};

struct Forwarder;

struct OutlinePort;

const ACCESSIBLE_PREVIEW_SCROLL_STEP: f32 = 100.0;

#[path = "egui_preview_scroll_public_contract/accesskit_preview_published.rs"]
mod accesskit_preview_published;

#[path = "egui_preview_scroll_public_contract/preview.rs"]
mod preview;
use preview::{frame, preview_scroll_node};

#[path = "egui_preview_scroll_public_contract/projection_wheel_document.rs"]
mod projection_wheel_document;
use projection_wheel_document::{projection, projection_with_controls, wheel};
