#[path = "status_bar_parts/interaction.rs"]
mod interaction;

#[path = "status_bar_parts/model.rs"]
mod model;

#[path = "status_bar_parts/render.rs"]
mod render;

use crate::interaction::placement::{
    PlacementConsumer, PlacementEngine, PlacementRequest, PlacementResult,
};

use crate::render_model::{
    UiCommonProps, UiDismissAction, UiNode, UiNodeKind, UiStateId, UiStatusProps, UiTone, UiVariant,
};

pub use interaction::{StatusBarAction, StatusBarEvent, StatusBarState};

pub use model::{
    ProgressMeterShape, ProgressMeterSpec, StatusBarContractViolation, StatusBarDensity,
    StatusBarMode, StatusBarPopoverSpec, StatusBarSegment, StatusBarSegmentAlignment,
};

use render::segment_nodes;

use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "status_bar_tests.rs"]
mod tests;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatusBar {
    label: String,
    state_id: UiStateId,
    common: UiCommonProps,
    status: UiStatusProps,
    children: Vec<UiNode>,
    pub(super) mode: StatusBarMode,
    pub(super) density: StatusBarDensity,
    pub(super) segments: Vec<StatusBarSegment>,
    single_message: Option<String>,
    state: StatusBarState,
}

#[path = "status_bar/severity.rs"]
mod severity;

#[path = "status_bar/mode_density_message.rs"]
mod mode_density_message;
