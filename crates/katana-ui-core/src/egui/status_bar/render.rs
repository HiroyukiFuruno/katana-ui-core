use super::accessibility::publish_accessibility;

use super::adapter::EguiStatusBarAdapter;

use super::paint::StatusBarPaint;

use super::types::{
    EguiStatusBarError, EguiStatusBarOutput, StatusBarLabelRasterEvidence, StatusBarPaintOperation,
    StatusBarPaintOperationKind, StatusBarPaintPlan, StatusBarPaintTexture, StatusBarRenderStyle,
};

use crate::egui::raster_extent::LogicalRasterExtent;

use crate::molecule::{ProgressMeterShape, StatusBar, StatusBarSegment, StatusBarSegmentAlignment};

use crate::render_model::{UiTextSpan, UiTextSpanStyle, UiTone};

use crate::text_raster::PlatformTextRasterRequest;

use sha2::{Digest, Sha256};

const LINE_HEIGHT_MULTIPLIER: f32 = 1.45;

pub(super) const STATUS_ALIGNMENTS: [StatusBarSegmentAlignment; 3] = [
    StatusBarSegmentAlignment::Leading,
    StatusBarSegmentAlignment::Center,
    StatusBarSegmentAlignment::Trailing,
];

pub(super) struct SegmentSnapshot {
    pub(super) id: String,
    label: String,
    accessibility: String,
    tone: UiTone,
    pub(super) interactive: bool,
    icon: Option<String>,
    pub(super) tooltip: Option<String>,
    progress: Option<ProgressSnapshot>,
}

struct ProgressSnapshot {
    shape: ProgressMeterShape,
    percent: u8,
    tone: UiTone,
}

#[path = "render/append_label_texture.rs"]
mod append_label_texture;

#[path = "render/segment_snapshot_paint.rs"]
mod segment_snapshot_paint;
