use super::*;

use crate::egui::text_command_surface::tab_strip_retained::{
    TabStripOverlayState, TabStripRootOutput,
};

use crate::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupCapabilities, TabStripGroupDescriptor,
    TabStripGroupPopupPresentation, TabStripGroupTarget, TabStripProjection,
    TabStripProjectionLease, TabStripRenamePolicy, TabStripSwatchDescriptor, TabStripSwatchTarget,
    TabStripText,
};

use crate::egui::text_surface::{EguiTextSurfaceAdapter, EguiTextSurfaceError};

use crate::molecule::RgbaColor;

use crate::text_raster::{PlatformTextRasterConfig, PlatformTextRasterError};

use std::sync::Arc;

const ANCHOR: egui::Pos2 = egui::pos2(10.0, 10.0);

const SCREEN_WIDTH_PX: f32 = 240.0;

const SCREEN_HEIGHT_PX: f32 = 160.0;

const SWATCH_COLOR_BLUE: u8 = 3;

const SWATCH_COLOR_ALPHA: u8 = 255;

#[test]
fn changed_popup_rename_propagates_missing_proposal_port() {
    let group = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"group"),
        TabStripText::new("group"),
    )
    .popup(
        TabStripGroupPopupPresentation::new()
            .rename_placeholder(TabStripText::new("Rename group"))
            .rename_policy(TabStripRenamePolicy::OnChange),
    );
    let mut state = state();
    let context = egui::Context::default();
    let draft = render_prefix_with_draft(
        &context,
        context_input(Vec::new()),
        &mut state,
        &group,
        Some(Box::new(TabStripRenameDraft::new("group", "Rename group"))),
    )
    .expect("initial popup render")
    .expect("rename draft remains open");

    assert!(matches!(
        render_prefix_with_draft(
            &context,
            context_input(vec![egui::Event::Text(" renamed".into())]),
            &mut state,
            &group,
            Some(draft),
        ),
        Err(TabStripRetainedError::MissingPort)
    ));
}

fn render_prefix_with_draft(
    context: &egui::Context,
    input: egui::RawInput,
    state: &mut TabStripRetainedState,
    group: &TabStripGroupDescriptor,
    draft: Option<Box<TabStripRenameDraft>>,
) -> Result<Option<Box<TabStripRenameDraft>>, TabStripRetainedError> {
    let mut result = None;
    let mut output = context.run_ui(input, |ui| {
        result = Some(
            state
                .render_group_popup_prefix(ui, "group", ANCHOR, group, draft.clone())
                .map(|prefix| prefix.rename),
        );
    });
    output.textures_delta.clear();
    result.expect("frame")
}

#[path = "group_popup_error_tests/popup_swatch_state.rs"]
mod popup_swatch_state;
use popup_swatch_state::{context_input, state};
