//! Closed frame projection for the retained root.
use super::super::types::EguiTextCommandSurfaceOutput;

use crate::egui::artifact_compositor::ArtifactCompositeFrame;

use serde::Serialize;

use sha2::{Digest, Sha256};

const ROOT_CHILD_RECORD_SLOT_COUNT: usize = 8;

const ADDITIONAL_CHILD_RECORD_SLOT_COUNT: usize = 3;

/// Root dimensions without child coordinates or geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EguiTextCommandSurfaceRootDimensions {
    width: u32,
    height: u32,
}

/// Opaque reference to the KUC-produced AccessKit projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EguiTextCommandSurfaceRootAccessKitReference {
    snapshot_hash: String,
}

/// Closed retained root frame. Child artifacts and paint plans remain KUC-private.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EguiTextCommandSurfaceRootFrame {
    identity: String,
    state_revision: u64,
    dimensions: EguiTextCommandSurfaceRootDimensions,
    rgba_hash: String,
    paint_plan_hash: String,
    record_hash: String,
    accessibility: EguiTextCommandSurfaceRootAccessKitReference,
}

#[derive(Serialize)]
struct RootRecordMaterial<'a> {
    identity: &'a str,
    state_revision: u64,
    dimensions: EguiTextCommandSurfaceRootDimensionsWire,
    rgba_hash: &'a str,
    paint_plan_hash: &'a str,
    child_record_hashes: [Option<&'a str>; ROOT_CHILD_RECORD_SLOT_COUNT],
    accessibility_hash: &'a str,
}

#[derive(Serialize)]
struct EguiTextCommandSurfaceRootDimensionsWire {
    width: u32,
    height: u32,
}

fn hash_serialized(value: &impl Serialize) -> Result<String, String> {
    serde_json::to_vec(value)
        .map(|bytes| hex::encode(Sha256::digest(bytes)))
        .map_err(|error| error.to_string())
}

#[cfg(test)]
#[path = "root_frame_tests.rs"]
mod tests;

#[path = "root_frame/command_egui_root.rs"]
mod command_egui_root;
pub(super) use command_egui_root::build_frame;
