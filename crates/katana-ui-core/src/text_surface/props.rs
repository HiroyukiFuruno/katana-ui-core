use super::accessibility::TextSurfaceAccessibilityLabels;

use super::annotation::TextSurfaceAnnotation;

use super::focus_request::TextSurfaceFocusRequest;

use super::gutter::{TextSurfaceAutomaticGutterPresentation, TextSurfaceGutter};

use super::scroll_request_types::TextSurfaceScrollRequest;

use crate::atom::{TextArea, TextAreaNewlineKey, TextAreaSubmitKey, TextAreaTabBehavior};

use crate::render_model::UiTextSpan;

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSurfacePoint {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSurfaceViewport {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scroll_x: i32,
    pub scroll_y: i32,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextSurfaceViewportSizing {
    #[default]
    Fixed,
    AdapterMeasured,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSurfaceProps {
    pub text_area: TextArea,
    pub spans: Vec<UiTextSpan>,
    pub annotations: Vec<TextSurfaceAnnotation>,
    pub gutter: Option<TextSurfaceGutter>,
    pub viewport: TextSurfaceViewport,
    pub viewport_sizing: TextSurfaceViewportSizing,
    pub accessibility_label: String,
    pub accessibility_actions: TextSurfaceAccessibilityLabels,
    pub context_target_label: Option<String>,
    pub disabled_reason: Option<String>,
    pub scroll_request: Option<TextSurfaceScrollRequest>,
    pub focus_request: Option<TextSurfaceFocusRequest>,
}

/// Controlled presentation owned by a consumer but rendered and interacted with by KUC.
///
/// All offsets are UTF-8 byte offsets. Synchronization never produces an interaction event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSurfacePresentation {
    pub value: String,
    pub selection_start: usize,
    pub selection_end: usize,
    pub spans: Vec<UiTextSpan>,
    pub annotations: Vec<TextSurfaceAnnotation>,
    pub automatic_gutter: Option<TextSurfaceAutomaticGutterPresentation>,
    pub accessibility_label: String,
    pub accessibility_actions: TextSurfaceAccessibilityLabels,
    pub context_target_label: Option<String>,
    pub disabled_reason: Option<String>,
    pub readonly: bool,
    pub disabled: bool,
    pub ime_enabled: bool,
    #[serde(default)]
    pub input_policy: TextSurfaceInputPolicyPresentation,
    pub scroll_request: Option<TextSurfaceScrollRequest>,
    pub focus_request: Option<TextSurfaceFocusRequest>,
}

/// Controlled keyboard policy for one retained text surface.
///
/// The policy is applied without replacing selection, focus, or IME composition state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSurfaceInputPolicyPresentation {
    pub submit_key: TextAreaSubmitKey,
    pub newline_key: TextAreaNewlineKey,
    pub tab_behavior: TextAreaTabBehavior,
}

#[path = "props/surface_text_presentation.rs"]
mod surface_text_presentation;
