use super::text_surface_app::TextSurfaceStorybookApp;
#[cfg(test)]
use super::text_surface_artifact_writer::{
    ARTIFACT_GIF_FILE, ARTIFACT_MANIFEST_FILE, write_scripted_artifact,
};
#[cfg(test)]
use super::text_surface_fixture::STORY_LINE_COUNT;
use super::text_surface_fixture::{SURFACE_HEIGHT, SURFACE_WIDTH};
#[cfg(test)]
use super::text_surface_script::{assert_sequence_contract, run_scripted_sequence};

const TEXT_SURFACE_PAGE: &str = "text-area";
const TEXT_SURFACE_WINDOW_TITLE: &str = "katana-ui-core Storybook - TextSurface";

pub(super) fn handles_page(page: &str) -> bool {
    page == TEXT_SURFACE_PAGE
}

pub(super) fn open_window(frames: usize) -> Result<(), eframe::Error> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(egui::vec2(SURFACE_WIDTH, SURFACE_HEIGHT)),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        TEXT_SURFACE_WINDOW_TITLE,
        native_options,
        Box::new(move |_| Ok(Box::new(TextSurfaceStorybookApp::new(frames)))),
    )
}

#[cfg(test)]
#[path = "text_surface_runtime/tests.rs"]
mod tests;
