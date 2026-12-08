use super::canvas_clip::CanvasClip;
use super::text_selection::SelectableTextRun;

#[derive(Debug, Clone, PartialEq)]
pub struct Canvas {
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) logical_width: usize,
    pub(super) logical_height: usize,
    pub(super) logical_phase_x: usize,
    pub(super) logical_phase_y: f64,
    pub(super) fractional_y_origin: f64,
    pub(super) scale_factor: f32,
    pub(super) raster_scale_factor: f32,
    pub(super) image_surface_extent_mode: CanvasImageSurfaceExtentMode,
    pub(super) pixels: Vec<u32>,
    pub(super) clip: Option<CanvasClip>,
    pub(super) text_runs: Vec<SelectableTextRun>,
    pub(super) active_text_selection_line: Option<u64>,
    pub(super) active_text_selection_visual_line: Option<u64>,
    pub(super) active_text_selection_separator: String,
    pub(super) active_text_selection_separator_is_auto: bool,
    pub(super) pending_text_selection_separator: String,
    pub(super) pending_text_selection_separator_is_auto: bool,
    pub(super) physical_y_offset: usize,
    pub(super) grid_parent_clip_bottom: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CanvasImageSurfaceExtentMode {
    LogicalDisplay,
    RasterPresentation,
}
