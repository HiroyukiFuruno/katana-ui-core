use super::*;
use crate::egui::text_command_surface::TabStripGroupPopupPresentation;

#[test]
fn projected_inline_rename_is_not_consumed_before_editor_is_rendered() {
    let mut state = build_state();
    let group = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"rename-once"),
        TabStripText::new("before"),
    )
    .capabilities(TabStripGroupCapabilities::new().renamable(true))
    .popup(
        TabStripGroupPopupPresentation::new()
            .rename_placeholder(TabStripText::new("名前"))
            .request_inline_rename(true),
    );
    let context = egui::Context::default();
    let mut operations = Vec::new();
    let mut x = 0.0;
    let mut reveal = false;
    render_rename_group(
        &context,
        &mut state,
        &group,
        &mut x,
        &mut operations,
        &mut reveal,
    );
    assert!(matches!(
        state.overlay,
        TabStripOverlayState::GroupPopup {
            rename: Some(_),
            ..
        }
    ));
    state.overlay = TabStripOverlayState::Closed;
    operations.clear();
    x = 0.0;
    render_rename_group(
        &context,
        &mut state,
        &group,
        &mut x,
        &mut operations,
        &mut reveal,
    );
    assert!(matches!(
        state.overlay,
        TabStripOverlayState::GroupPopup {
            rename: Some(_),
            ..
        }
    ));
}

fn render_rename_group(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    group: &TabStripGroupDescriptor,
    x: &mut f32,
    operations: &mut Vec<TabStripPaintOperation>,
    reveal: &mut bool,
) {
    let mut frame = context.run_ui(egui::RawInput::default(), |ui| {
        state
            .render_group(
                ui,
                group,
                "root-group-0".to_owned(),
                x,
                ui.available_rect_before_wrap(),
                operations,
                reveal,
            )
            .expect("requested rename should render");
    });
    frame.textures_delta.clear();
}

#[test]
fn invalid_inline_rename_request_is_rejected_before_overlay_creation() {
    let mut state = build_state();
    let group = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"invalid-rename"),
        TabStripText::new("group"),
    )
    .popup(TabStripGroupPopupPresentation::new().request_inline_rename(true));
    let context = egui::Context::default();
    let mut operations = Vec::new();
    let mut x = 0.0;
    let mut reveal = false;
    let mut frame = context.run_ui(egui::RawInput::default(), |ui| {
        let error = state
            .render_group(
                ui,
                &group,
                "root-group-0".to_owned(),
                &mut x,
                ui.available_rect_before_wrap(),
                &mut operations,
                &mut reveal,
            )
            .expect_err("rename without placeholder must be rejected");
        assert!(matches!(
            error,
            TabStripRetainedError::InvalidInlineRenameRequest
        ));
    });
    frame.textures_delta.clear();
    assert!(matches!(state.overlay, TabStripOverlayState::Closed));
}
