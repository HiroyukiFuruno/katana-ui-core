use super::{
    CommandChromeArtifactFrame, StorybookCommandChromeManifest,
    StorybookCommandChromeManifestFrame, paint_plan_has_colored_star_texture,
};

impl CommandChromeArtifactFrame {
    pub(super) fn has_colored_star_texture(&self) -> bool {
        paint_plan_has_colored_star_texture(&self.toolbar.artifact.paint_plan)
            || self
                .floating
                .as_ref()
                .and_then(|floating| floating.artifact.as_ref())
                .is_some_and(|floating| paint_plan_has_colored_star_texture(&floating.paint_plan))
            || paint_plan_has_colored_star_texture(&self.search.artifact.paint_plan)
    }
}

impl StorybookCommandChromeManifest {
    pub(crate) fn from_frames(frames: Vec<StorybookCommandChromeManifestFrame>) -> Self {
        Self {
            schema: "kuc.command-chrome-storybook.v1",
            input_origin: "actual-egui-raw-input",
            artifact_encoder: "adapter-paint-plan-only",
            frames,
        }
    }
}

impl StorybookCommandChromeManifestFrame {
    pub(crate) fn validate_contract(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("manifest frame name must not be empty".to_string());
        }
        if self.toolbar_pixel_hash.is_empty() || self.search_pixel_hash.is_empty() {
            return Err(format!(
                "frame {} missing required pixel hashes",
                self.index
            ));
        }
        if self.composite_pixel_hash.is_empty() {
            return Err(format!("frame {} missing composite hash", self.index));
        }
        Ok(())
    }
}
