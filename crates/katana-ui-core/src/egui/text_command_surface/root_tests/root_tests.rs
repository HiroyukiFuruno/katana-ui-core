use super::*;

use crate::atom::TextArea;

use crate::egui::artifact_compositor::ArtifactCompositeError;

use crate::egui::context_menu::{ContextMenuPresentation, ContextMenuPresentationItem};

use crate::egui::text_command_surface::EguiTextCommandSurfaceArtifactError;

use crate::egui::text_command_surface::{
    EditorViewportProjectionLease, EguiTextCommandSurfaceChild, KucGlobalAction,
    KucGlobalActionTarget, KucGlobalActionsProjection, KucGlobalShortcut,
};

use crate::molecule::command_chrome::{
    CommandChromeAction, CommandChromeFamilyId, CommandChromeToolbar,
    FloatingCommandToolbarVisibility,
};

use crate::molecule::command_chrome::{
    CommandChromeSearchStrip, CommandChromeText, SearchControlStrings, SearchResultSummaryTemplate,
};

use crate::molecule::structured::SearchControlStrip;

use crate::render_model::UiImageSurfaceProps;

use crate::text_surface::{TextSurface, TextSurfaceProps, TextSurfaceViewport};

#[test]
fn overlay_and_auxiliary_artifact_errors_have_child_specific_messages() {
    let cases = [
        (
            EguiTextCommandSurfaceArtifactError::MissingFloating,
            "floating child requires a floating output",
        ),
        (
            EguiTextCommandSurfaceArtifactError::MissingFloatingPaintPlan,
            "floating child requires a floating paint plan",
        ),
        (
            EguiTextCommandSurfaceArtifactError::MissingContextMenu,
            "context-menu child requires a context-menu output",
        ),
        (
            EguiTextCommandSurfaceArtifactError::MissingContextMenuPaintPlan,
            "context-menu child requires a context-menu paint plan",
        ),
        (
            EguiTextCommandSurfaceArtifactError::MissingStatusBar,
            "status-bar child requires a status-bar paint plan",
        ),
        (
            EguiTextCommandSurfaceArtifactError::MissingDiagnosticsList,
            "diagnostics-list child requires a diagnostics-list paint plan",
        ),
        (
            EguiTextCommandSurfaceArtifactError::MissingPreview,
            "preview child requires a preview paint plan",
        ),
    ];

    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected);
    }
}

struct EguiTextSurfaceForTest;

fn selected_surface() -> crate::text_surface::TextSurface {
    let value = "選択範囲 ⭐️";
    let mut props = TextSurfaceProps::new(
        TextArea::new("selected-text").value(value),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
    );
    props.accessibility_label = "selected text".to_owned();
    let mut presentation = crate::text_surface::TextSurfacePresentation::from_props(&props);
    presentation.selection_start = 0;
    presentation.selection_end = value.len();
    let mut surface = TextSurface::new(props);
    assert!(surface.synchronize_presentation(presentation));
    surface
}

#[path = "tests/render_command.rs"]
mod render_command;
use render_command::render;

#[path = "tests/root_lease_preview.rs"]
mod root_lease_preview;
use root_lease_preview::{base_root, context_for_test, preview_lease, root_frame};

#[path = "tests/root_error_stable.rs"]
mod root_error_stable;

const VIEWPORT_WIDTH: u32 = 640;
const VIEWPORT_HEIGHT: u32 = 360;
