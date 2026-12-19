use super::{
    DEFAULT_BACKGROUND_RGBA, DEFAULT_BUTTON_PADDING_PX, DEFAULT_BUTTON_RGBA,
    DEFAULT_DISABLED_BUTTON_RGBA, DEFAULT_FONT_SIZE, DEFAULT_FONT_WEIGHT, DEFAULT_INPUT_HEIGHT_PX,
    DEFAULT_INPUT_LINE_HEIGHT_PX, DEFAULT_INPUT_WIDTH_PX, DEFAULT_LIGHT_RGBA,
    DEFAULT_SELECTION_RGBA, EguiSourceAddressStripError, EguiSourceAddressStripOutput,
    EguiTextSurfaceError, FontFamily, FontToken, SourceAddressFrameEventClass,
    SourceAddressLabelRasterEvidence, SourceAddressRasterEvidenceReceipt, SourceAddressRenderStyle,
    SourceAddressSubmission, SourceAddressSubmissionForwarder, TextSurfacePaintStyle,
    TextSurfaceRasterStyle,
};

impl From<EguiTextSurfaceError> for EguiSourceAddressStripError {
    fn from(value: EguiTextSurfaceError) -> Self {
        Self::TextSurface(value)
    }
}

impl From<crate::text_raster::PlatformTextRasterError> for EguiSourceAddressStripError {
    fn from(value: crate::text_raster::PlatformTextRasterError) -> Self {
        Self::Raster(value)
    }
}

impl std::fmt::Display for EguiSourceAddressStripError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TextSurface(e) => write!(f, "source-address text surface failed: {e}"),
            Self::Raster(e) => write!(f, "source-address raster failed: {e}"),
            Self::FrameNotProduced => f.write_str("source-address did not produce an input frame"),
            Self::PaintPlanNotProduced => {
                f.write_str("source-address did not produce a paint plan")
            }
        }
    }
}

impl std::error::Error for EguiSourceAddressStripError {}

impl SourceAddressRasterEvidenceReceipt {
    #[must_use]
    pub fn input_paint_plan_hash(&self) -> &str {
        &self.input_paint_plan_hash
    }
    #[must_use]
    pub const fn input_has_text_texture(&self) -> bool {
        self.input_has_text_texture
    }
    #[must_use]
    pub fn label_rasters(&self) -> &[SourceAddressLabelRasterEvidence] {
        &self.label_rasters
    }
}

impl Default for SourceAddressRenderStyle {
    fn default() -> Self {
        let font = FontToken {
            name: "system-ui".to_string(),
            family: FontFamily::Proportional,
            size: DEFAULT_FONT_SIZE,
            weight: DEFAULT_FONT_WEIGHT,
        };
        Self {
            input_raster: TextSurfaceRasterStyle::new(
                font.clone(),
                DEFAULT_LIGHT_RGBA,
                DEFAULT_INPUT_LINE_HEIGHT_PX,
            ),
            input_paint: TextSurfacePaintStyle {
                background_rgba: DEFAULT_BACKGROUND_RGBA,
                gutter_background_rgba: DEFAULT_BACKGROUND_RGBA,
                gutter_paints: Vec::new(),
                selection_rgba: DEFAULT_SELECTION_RGBA,
                preedit_rgba: DEFAULT_LIGHT_RGBA,
                caret_rgba: DEFAULT_LIGHT_RGBA,
                annotation_paints: Vec::new(),
            },
            label_font: font,
            label_color_rgba: DEFAULT_LIGHT_RGBA,
            button_background_rgba: DEFAULT_BUTTON_RGBA,
            button_disabled_rgba: DEFAULT_DISABLED_BUTTON_RGBA,
            button_padding_px: DEFAULT_BUTTON_PADDING_PX,
            input_width_px: DEFAULT_INPUT_WIDTH_PX,
            input_height_px: DEFAULT_INPUT_HEIGHT_PX,
        }
    }
}

impl std::fmt::Debug for EguiSourceAddressStripOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EguiSourceAddressStripOutput")
            .field("event_class_count", &self.event_classes.len())
            .field("submission_count", &self.submissions.len())
            .finish()
    }
}

impl EguiSourceAddressStripOutput {
    #[must_use]
    pub fn event_classes(&self) -> &[SourceAddressFrameEventClass] {
        &self.event_classes
    }
    pub(crate) fn take_submissions(&mut self) -> Vec<SourceAddressSubmission> {
        std::mem::take(&mut self.submissions)
    }
    pub fn forward_submissions_once<F>(self, forwarder: &mut F) -> Result<(), F::Error>
    where
        F: SourceAddressSubmissionForwarder,
    {
        for submission in self.submissions {
            forwarder.forward_submission(submission)?;
        }
        Ok(())
    }
}
