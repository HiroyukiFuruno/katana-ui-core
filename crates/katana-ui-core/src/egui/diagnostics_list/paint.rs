//! Pure paint-plan helpers for the diagnostics surface.
use super::adapter::EguiDiagnosticsListAdapter;

use super::types::{DiagnosticsListPaintOperation, DiagnosticsListPaintOperationKind};

use super::types::{
    DiagnosticsListPaintPlan, DiagnosticsListPaintTexture, DiagnosticsListRasterEvidence,
    DiagnosticsListStyle, EguiDiagnosticsListError,
};

use crate::egui::raster_extent::LogicalRasterExtent;

use crate::egui::texture_tiles::rgba_texture_tiles;

use crate::molecule::CodeDiffLineKind;

use crate::render_model::UiRect;

use crate::render_model::{UiTextSpan, UiTextSpanStyle};

use crate::text_raster::PlatformTextRasterRequest;

use sha2::{Digest, Sha256};

pub(crate) const DIAGNOSTICS_LEFT_INSET: f32 = 8.0;

pub(crate) const DIAGNOSTICS_SMALL_INSET: f32 = 4.0;

pub(crate) const DIAGNOSTICS_DOUBLE_INSET: f32 = 4.0;

pub(crate) const DIAGNOSTICS_SCOPE_LABEL_PADDING: f32 = 20.0;

pub(crate) const DIAGNOSTICS_FILTER_PADDING: f32 = 16.0;

pub(crate) const DIAGNOSTICS_DISCLOSURE_WIDTH: f32 = 24.0;

pub(crate) const DIAGNOSTICS_DISCLOSURE_HEIGHT_INSET: f32 = 6.0;

pub(crate) const DIAGNOSTICS_DISCLOSURE_TOP_INSET: f32 = 3.0;

pub(crate) const DIAGNOSTICS_PREVIEW_LEFT_INSET: f32 = 28.0;

pub(crate) const DIAGNOSTICS_PREVIEW_RIGHT_INSET: f32 = 32.0;

pub(crate) const DIAGNOSTICS_QUICKFIX_RIGHT_INSET: f32 = 116.0;

pub(crate) const DIAGNOSTICS_QUICKFIX_WIDTH: f32 = 108.0;

pub(crate) const DIAGNOSTICS_TEXT_LINE_HEIGHT_SCALE: f32 = 1.45;

pub(crate) const DIAGNOSTICS_DEFAULT_ROW_HEIGHT: f32 = 34.0;

const COLOR_CHANNEL_COUNT: usize = 4;

const ALPHA_CHANNEL_INDEX: usize = 3;

pub(crate) struct DiagnosticsPaint;

#[path = "paint/height.rs"]
mod height;

#[path = "paint/paint_diagnostics_text.rs"]
mod paint_diagnostics_text;
pub(super) use paint_diagnostics_text::diagnostics_text_request;
