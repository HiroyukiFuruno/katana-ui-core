use super::{
    Digest, EguiTextSurfaceError, EguiTextSurfaceFrameRecord, EguiTextSurfaceOutput,
    PlatformTextRasterError, Serialize, Sha256, TextSurface, TextSurfaceArtifactFrame,
    TextSurfaceContextTargetAnchor, TextSurfaceEvent, TextSurfacePaintPlan, UiContextMenuAnchor,
    UiContextMenuRect, UiRect, UiSvgRasterError, UiTextSelectionRange,
};

impl TextSurfaceArtifactFrame {
    pub(in super::super) fn new(
        record: EguiTextSurfaceFrameRecord,
        paint_plan: TextSurfacePaintPlan,
        events: Vec<TextSurfaceEvent>,
    ) -> Result<Self, EguiTextSurfaceError> {
        Ok(Self {
            frame_record_hash: artifact_hash(&record)?,
            paint_plan_hash: artifact_hash(&paint_plan)?,
            record,
            paint_plan,
            events,
        })
    }
}

impl TextSurfaceContextTargetAnchor {
    #[must_use]
    pub fn selection(&self) -> UiTextSelectionRange {
        self.selection
    }

    #[must_use]
    pub fn viewport_bounds(&self) -> UiRect {
        self.viewport_bounds
    }

    #[must_use]
    pub(crate) fn pointer(
        x: i32,
        y: i32,
        selection: UiTextSelectionRange,
        viewport_bounds: UiRect,
    ) -> Self {
        Self {
            anchor: UiContextMenuAnchor::Pointer { x, y },
            selection,
            viewport_bounds,
        }
    }

    #[must_use]
    pub(crate) fn selection_or_caret(
        selection: UiTextSelectionRange,
        bounds: UiRect,
        viewport_bounds: UiRect,
    ) -> Self {
        Self {
            anchor: UiContextMenuAnchor::VirtualRect(UiContextMenuRect::new(
                bounds.x,
                bounds.y,
                bounds.width,
                bounds.height,
            )),
            selection,
            viewport_bounds,
        }
    }

    #[must_use]
    pub(crate) fn anchor(&self) -> &UiContextMenuAnchor {
        &self.anchor
    }
}

impl EguiTextSurfaceOutput {
    /// Returns the KUC-resolved selection or caret anchor for keyboard and AccessKit invocation.
    #[must_use]
    pub fn keyboard_context_target(&self) -> TextSurfaceContextTargetAnchor {
        let selection = &self.record.frame.selection;
        let bounds = selection.rects.first().copied().unwrap_or(selection.caret);
        TextSurfaceContextTargetAnchor::selection_or_caret(
            selection.range,
            bounds,
            self.record.frame.viewport_bounds,
        )
    }
}

pub(in super::super) fn publish_ime_output(
    ui: &egui::Ui,
    surface: &TextSurface,
    record: &EguiTextSurfaceFrameRecord,
) {
    let state = &surface.state().text_area;
    if !state.focused || state.readonly || state.disabled {
        return;
    }
    ui.output_mut(|output| {
        output.mutable_text_under_cursor = true;
        output.ime = Some(egui::output::IMEOutput {
            purpose: egui::IMEPurpose::Normal,
            rect: egui_rect(record.frame.content_bounds),
            cursor_rect: egui_rect(record.frame.selection.caret),
            should_interrupt_composition: false,
        });
    });
}

pub(in super::super) fn ui_rect(bounds: egui::Rect) -> UiRect {
    UiRect::new(
        bounds.min.x.round() as i32,
        bounds.min.y.round() as i32,
        bounds.width().round().max(0.0) as u32,
        bounds.height().round().max(0.0) as u32,
    )
}

pub(super) fn egui_rect(bounds: UiRect) -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(bounds.x as f32, bounds.y as f32),
        egui::vec2(bounds.width as f32, bounds.height as f32),
    )
}

impl From<PlatformTextRasterError> for EguiTextSurfaceError {
    fn from(value: PlatformTextRasterError) -> Self {
        Self::Raster(value)
    }
}

impl From<UiSvgRasterError> for EguiTextSurfaceError {
    fn from(value: UiSvgRasterError) -> Self {
        Self::Svg(value)
    }
}

impl std::fmt::Display for EguiTextSurfaceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FrameNotProduced => {
                formatter.write_str("egui did not produce a text surface frame")
            }
            Self::Raster(error) => write!(formatter, "text surface raster failed: {error}"),
            Self::Svg(error) => write!(formatter, "gutter svg raster failed: {error:?}"),
            Self::ArtifactSerialization(error) => {
                write!(
                    formatter,
                    "text surface artifact serialization failed: {error}"
                )
            }
        }
    }
}

impl std::error::Error for EguiTextSurfaceError {}

pub(super) fn artifact_hash(value: &impl Serialize) -> Result<String, EguiTextSurfaceError> {
    let bytes = serde_json::to_vec(value)
        .map_err(|error| EguiTextSurfaceError::ArtifactSerialization(error.to_string()))?;
    Ok(hex::encode(Sha256::digest(bytes)))
}
