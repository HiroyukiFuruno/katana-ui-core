use super::command_chrome_artifact_types::{
    CommandChromeArtifactFrame, StorybookCommandChromeManifest,
    StorybookCommandChromeManifestFrame, StorybookCommandChromeTypedEvent,
};

use crate::visual::command_chrome_artifact::{
    paint_plan_has_colored_star_texture, paint_plan_has_star_variation_selector, texture_identities,
};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};

use katana_ui_core::render_model::UiRect;

struct FloatingManifestValues {
    bounds: Option<UiRect>,
    frame_record_hash: Option<String>,
    paint_plan_hash: Option<String>,
    pixel_hash: Option<String>,
    tooltip_bounds: Option<UiRect>,
}

#[path = "command_chrome_artifact_manifest/chrome_command_manifest.rs"]
mod chrome_command_manifest;

#[path = "command_chrome_artifact_manifest/manifest_close_reason.rs"]
mod manifest_close_reason;
