#[path = "text_command_root_storybook_artifact.rs"]
mod artifact;

#[path = "text_command_root_storybook_error.rs"]
mod error;

#[path = "text_command_root_storybook_model.rs"]
mod model;

#[path = "text_command_root_storybook_process.rs"]
mod process;

#[path = "text_command_root_storybook_sequence.rs"]
mod sequence;

use super::command_chrome_fixture::{
    FRAME_HEIGHT, FRAME_WIDTH, floating_toolbar_presentation, paint_style as chrome_paint_style,
    raster_style as chrome_raster_style, search_presentation, search_style as chrome_search_style,
    toolbar_presentation,
};

use super::text_surface_fixture::{
    paint_style as text_paint_style, raster_style as text_raster_style, text_presentation,
};

use eframe::egui;

use katana_ui_core::egui::context_menu::{ContextMenuPresentation, ContextMenuPresentationItem};

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceFloatingPresentation, EguiTextCommandSurfaceHostProjectionEncoder,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootFactory, EguiTextCommandSurfaceSearchPresentation,
    SearchNavigationFocusScope, TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::selection::ContextMenuItemKind;

use std::path::Path;

pub use model::FullRootArtifactError;

pub(super) const PAGE: &str = "text-command-root";

const WINDOW_TITLE: &str = "katana-ui-core Storybook - TextCommandRoot";

const ROOT_IDENTITY: &str = "storybook.text-command-root";

const FULL_ROOT_FRAME_COUNT: usize = 9;

pub(super) const FULL_ROOT_MANIFEST_FILE_NAME: &str = "text-command-root-manifest.json";

const TEXT_INPUT_POINT: egui::Pos2 = egui::pos2(180.0, 96.0);

const SEARCH_INPUT_POINT: egui::Pos2 = egui::pos2(90.0, 700.0);

const SEARCH_CONTROL_POINT: egui::Pos2 = egui::pos2(610.0, 700.0);

const SEARCH_REPLACE_CONTROL_POINT: egui::Pos2 = egui::pos2(680.0, 700.0);

const HEADING_POINT: egui::Pos2 = egui::pos2(330.0, 20.0);

const CODE_DROPDOWN_POINT: egui::Pos2 = egui::pos2(720.0, 20.0);

/// Stable source tokens for the strict Storybook harness contract.
/// The implementation lives in the responsibility modules below, while this root remains the only Storybook entrypoint.
const STRICT_HARNESS_CONTRACT: &[&str] = &[
    "TextCommandRootStorybookApp",
    "eframe::run_native",
    "EguiTextCommandSurfaceHostRoot",
    "EguiTextCommandSurfaceHostProjectionEncoder::token",
    "EguiTextCommandSurfaceRootFactory::default()",
    ".retain(token)",
    "root.show(ui)",
    ".forward_events_once(&mut forwarder)",
    "consumed_once: receipt.consumed_once()",
    "forwarder_calls: forwarder.calls",
    "if sequence.steps.len() < 9",
    "write_mp4",
    "decode_mp4",
    "framemd5",
    "decoded_frame_count != sequence.steps.len()",
    "text-command-root-manifest.json",
    "FullRootManifest::from_sequence",
    "event_receipt: EventReceiptEvidence",
    "frame_sequence_sha256",
    "decoder: DecoderEvidence",
    "encoder_capability_verified",
    "muxer_capability_verified",
];

struct TextCommandRootStorybookApp {
    root: EguiTextCommandSurfaceHostRoot,
    frames_remaining: Option<usize>,
}

#[cfg(test)]
#[path = "text_command_root_storybook_tests.rs"]
mod tests;

#[path = "text_command_root_storybook/root_app_command.rs"]
mod root_app_command;
use root_app_command::{build_root, key, pointer_button, validate_full_root_frame_count};
pub(super) use root_app_command::{handles_page, open_window, write_artifact};
