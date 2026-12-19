use super::super::super::super::types::TextCommandSurfaceStyle;

use super::super::super::model::{
    FileSelectionProjection, KucDialogTarget, SearchResultMode, SearchResultRow,
    SelectionDialogProjection, SelectionDialogProjectionLease,
};

use super::super::super::search_model::SearchResultOption;

use super::super::SelectionDialogRetainedState;

use super::{controls, file_lease, mode_with_row, search_lease, show_rejects};

use crate::text_raster::{PlatformTextRasterConfig, PlatformTextRasterResources};

#[path = "errors/title_error.rs"]
mod title_error;

#[test]
fn search_filter_input_error_propagates_after_query_input_succeeds() {
    let lease = search_lease(
        controls(),
        SearchResultMode {
            target: KucDialogTarget::from_opaque_bytes(b"filter-error"),
            label: "All".into(),
            query: "query".into(),
            /* WHY: 描画上限を十分に超える長さで、失敗伝播を検証するための確保量を抑える。 */
            include: Some("x".repeat(16_384)),
            exclude: None,
            options: Vec::new(),
            history: Vec::new(),
            results: Vec::new(),
            searched: false,
        },
    );
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(lease, &resources);
    let before = state.lease.projection.clone();
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let context = egui::Context::default();
    let mut result = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(state.show(ui.ctx(), &style));
    });
    output.textures_delta.clear();
    let error = result
        .expect("dialog should be shown")
        .expect_err("oversized include input should reject after query succeeds");
    assert!(error.starts_with("text surface raster failed: platform text raster "));
    assert!(error.ends_with(" exceeds 16777216 pixel limit"));
    assert_eq!(
        state.inputs.len(),
        2,
        "query and include inputs were mounted"
    );
    assert_eq!(state.lease.projection, before);
}

#[test]
fn oversized_query_propagates_input_error_without_losing_projection() {
    let mut mode = mode_with_row(SearchResultRow {
        target: KucDialogTarget::from_opaque_bytes(b"result"),
        label: "result".into(),
        auxiliary_label: None,
        snippet: None,
        highlights: Vec::new(),
        disabled: false,
    });
    mode.query = "x".repeat(16_384);
    let lease = search_lease(controls(), mode);
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(lease, &resources);
    let before = state.lease.projection.clone();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let context = egui::Context::default();
    let mut result = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(state.show(ui.ctx(), &style));
    });
    output.textures_delta.clear();
    let error = result
        .expect("frame")
        .expect_err("oversized query must fail");
    assert!(error.contains("pixel limit"));
    assert_eq!(state.inputs.len(), 1);
    assert_eq!(state.lease.projection, before);
    assert!(state.lease.open);
}

#[test]
fn input_propagates_raster_error_from_an_invalid_font_style() {
    let lease = search_lease(
        controls(),
        SearchResultMode {
            target: KucDialogTarget::from_opaque_bytes(b"input-mode"),
            label: "All".into(),
            query: String::new(),
            include: None,
            exclude: None,
            options: Vec::new(),
            history: Vec::new(),
            results: Vec::new(),
            searched: false,
        },
    );
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(lease, &resources);
    let mut style = TextCommandSurfaceStyle::standard().expect("standard style");
    style.text_raster.font.size = f32::NAN;
    let context = egui::Context::default();
    let mut value = "query".to_owned();
    let mut operations = Vec::new();
    let mut result = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(state.input_presented(
            ui,
            "coverage.invalid-input".into(),
            "Query",
            &mut value,
            &style,
            super::super::input::InputPresentation {
                focus: false,
                placeholder: "",
                invalid: false,
            },
            &mut operations,
        ));
    });
    output.textures_delta.clear();
    assert!(matches!(result, Some(Err(_))));
    assert_eq!(value, "query");
}

#[path = "errors/empty_search_errors.rs"]
mod empty_search_errors;
