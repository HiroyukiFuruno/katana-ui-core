use super::super::{assertions, harness};

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::context_menu::{
    ContextMenuPresentation, ContextMenuPresentationItem, EguiContextMenuFrameRecord,
};

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceChild,
    EguiTextCommandSurfaceOutput,
};

use katana_ui_core::molecule::selection::{
    ContextMenuCloseReason, ContextMenuEvent, ContextMenuItemKind,
};

use katana_ui_core::render_model::{UiRect, UiTextSpan};

use katana_ui_core::text_surface::{TextSurface, TextSurfaceProps, TextSurfaceViewport};

const SCREEN: egui::Vec2 = egui::vec2(480.0, 220.0);

const ROOT_ID: &str = "context.edit";

const CODE_ID: &str = "context.code";

const DIRECT_FINAL_ID: &str = "direct.13";

const CODE_FINAL_ID: &str = "code.text";

const CODE_KEYBOARD_FINAL_ID: &str = "code.sql";

const DISABLED_ID: &str = "opaque.disabled";

const ROOT_LABEL: &str = "編集 ⭐️ 👩‍💻";

const FIXTURE_SOURCE: &str = "日本語の source ⭐️ と 👩‍💻 を含む ContextMenu overflow fixture";

const WHEEL_TO_END: f32 = 10_000.0;

#[derive(Clone, Copy)]
enum ContextMenuOpenRoute {
    Secondary,
    ShiftF10,
    AccessKit,
}

struct Fixture {
    context: egui::Context,
    adapter: EguiTextCommandSurfaceAdapter,
    surface: EguiTextCommandSurface,
}

fn context_events(
    output: &EguiTextCommandSurfaceOutput,
) -> Result<&[ContextMenuEvent], Box<dyn std::error::Error>> {
    Ok(context_output(output)?.events.as_slice())
}

fn text_point(
    output: &EguiTextCommandSurfaceOutput,
) -> Result<egui::Pos2, Box<dyn std::error::Error>> {
    let bounds = output.text.record.frame.content_bounds;
    require(
        bounds.width > 0 && bounds.height > 0,
        "text surface content bounds were empty",
    )?;
    Ok(egui::pos2(bounds.x as f32 + 1.0, bounds.y as f32 + 1.0))
}

fn text_accesskit_id(
    full: &egui::FullOutput,
) -> Result<egui::accesskit::NodeId, Box<dyn std::error::Error>> {
    let update = full
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or_else(|| error("TextSurface AccessKit update was absent"))?;
    update
        .nodes
        .iter()
        .find_map(|(id, node)| {
            (node.role() == egui::accesskit::Role::MultilineTextInput).then_some(*id)
        })
        .ok_or_else(|| error("TextSurface AccessKit input node was absent"))
}

fn routes() -> [ContextMenuOpenRoute; 3] {
    [
        ContextMenuOpenRoute::Secondary,
        ContextMenuOpenRoute::ShiftF10,
        ContextMenuOpenRoute::AccessKit,
    ]
}

fn center(bounds: UiRect) -> egui::Pos2 {
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    )
}

#[path = "context_menu_overflow/code_select_terminal.rs"]
mod code_select_terminal;
use code_select_terminal::{
    assert_accesskit, assert_visible_frame, context_output, select_code_terminal,
    select_code_terminal_by_keyboard,
};

#[path = "context_menu_overflow/assert_disabled.rs"]
mod assert_disabled;
use assert_disabled::{
    assert_disabled_leaf_and_dismissal, assert_opening_accesskit, assert_selected_once,
    assert_unicode_fixture, error, menu_record_optional, require,
    type_ahead_and_keyboard_close_submenu,
};

#[path = "context_menu_overflow/select_open.rs"]
mod select_open;
use select_open::menu_record;
pub(crate) use select_open::run;

#[path = "context_menu_overflow/item_contains.rs"]
mod item_contains;
use item_contains::{
    assert_accesskit_omits, contains_rect, item_bounds, outside_point, overflow_presentation,
};
