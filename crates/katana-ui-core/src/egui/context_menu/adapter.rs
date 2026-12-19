use super::accessibility::publish_menu;

use super::artifact::artifact_frame;

use super::interaction::{is_outside_click, keyboard_actions};

use super::paint::{measure_and_build_plan, paint_plan, translate_plan};

use super::presentation::{core_items, visible_items};

use super::surface::{MenuAreaOutput, egui_rect, menu_bounds, menu_items};

use super::types::{
    ContextMenuAdapterError, ContextMenuPaintStyle, ContextMenuPresentation,
    ContextMenuRasterStyle, EguiContextMenuAdapter, EguiContextMenuFrameRecord,
    EguiContextMenuOutput,
};

use crate::egui::text_surface::SharedTextMetrics;

use crate::egui::text_surface::TextSurfaceContextTargetAnchor;

use crate::egui::texture_cache::{DEFAULT_TEXTURE_CACHE_CAPACITY, RgbaTextureCache};

use crate::molecule::selection::{
    ContextMenu, ContextMenuAction, ContextMenuCloseReason, ContextMenuEvent,
    ContextMenuTypeAheadBuffer,
};

use crate::svg_raster::{UiSvgRasterConfig, UiSvgRasterizer};

use crate::text_raster::{
    PlatformTextRasterConfig, PlatformTextRasterResources, PlatformTextRasterizer,
};

use std::cell::RefCell;

use std::rc::Rc;

use std::sync::Arc;

const TYPE_AHEAD_TIMEOUT_MS: u64 = 1_000;

#[path = "adapter/apply_keyboard_actions.rs"]
mod apply_keyboard_actions;

#[path = "adapter/catalog_metrics_open.rs"]
mod catalog_metrics_open;
