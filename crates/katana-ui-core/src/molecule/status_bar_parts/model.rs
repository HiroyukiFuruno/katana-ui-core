use crate::render_model::UiTone;

use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusBarMode {
    #[default]
    SingleMessage,
    MultiSegment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusBarSegmentAlignment {
    Leading,
    Center,
    Trailing,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusBarDensity {
    Compact,
    #[default]
    Default,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProgressMeterShape {
    Linear,
    Ring,
    Pie,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgressMeterSpec {
    pub(super) percent: u8,
    pub(super) label: String,
    pub(super) tone: UiTone,
    pub(super) tooltip: String,
    pub(super) shape: ProgressMeterShape,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusBarPopoverSpec {
    title: String,
    body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusBarSegment {
    pub(super) id: String,
    pub(super) label: String,
    pub(super) icon: Option<String>,
    pub(super) tone: UiTone,
    pub(super) alignment: StatusBarSegmentAlignment,
    pub(super) tooltip: Option<String>,
    pub(super) interactive: bool,
    pub(super) popover: Option<StatusBarPopoverSpec>,
    pub(super) progress: Option<ProgressMeterSpec>,
    pub(super) accessibility_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusBarContractViolation {
    MultiSegmentHasSingleMessage,
    SingleMessageHasSegments,
}

#[path = "model/label.rs"]
mod label;

#[path = "model/progress_spec_alignment.rs"]
mod progress_spec_alignment;
