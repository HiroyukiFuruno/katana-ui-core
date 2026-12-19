use super::EguiDiagnosticsListAdapter;

use super::frame::DiagnosticsFrame;

use crate::egui::diagnostics_list::{EguiDiagnosticsListError, EguiDiagnosticsListOutput};

use crate::molecule::{
    CodeDiff, CodeDiffLine, CodeDiffLineKind, DiagnosticAction, DiagnosticFixPreview, DiagnosticId,
    DiagnosticItem, DiagnosticLocation, DiagnosticSeverity, DiagnosticsGroupBy, DiagnosticsList,
    DiagnosticsListAction,
};

use crate::text_raster::{
    PlatformTextRasterConfig, PlatformTextRasterError, PlatformTextRasterizer,
};

const SCREEN_SIZE: egui::Vec2 = egui::vec2(900.0, 280.0);

const ITEM_HEIGHT: f32 = 1.0;

#[test]
fn emoji_item_message_propagates_the_row_raster_error() {
    let context = egui::Context::default();
    let mut adapter = adapter_without_color_emoji("emoji-item");
    let mut diagnostics = DiagnosticsList::new("Diagnostics").item(diagnostic("item", "⭐️"));

    assert_color_emoji_unavailable(render_frame(&context, &mut adapter, &mut diagnostics));
}

#[test]
fn emoji_supplemental_label_propagates_the_control_raster_error() {
    let context = egui::Context::default();
    let mut adapter = adapter_without_color_emoji("emoji-supplemental");
    let mut diagnostics = DiagnosticsList::new("Diagnostics").item(
        diagnostic("supplemental", "plain")
            .supplemental_action(DiagnosticAction::new("detail", "⭐️")),
    );

    assert_color_emoji_unavailable(render_frame(&context, &mut adapter, &mut diagnostics));
}

#[test]
fn emoji_preview_line_propagates_the_preview_raster_error() {
    let context = egui::Context::default();
    let mut adapter = adapter_without_color_emoji("emoji-preview");
    let preview = CodeDiff::new("preview").line(CodeDiffLine {
        old_number: Some(1),
        new_number: None,
        kind: CodeDiffLineKind::Added,
        text: "⭐️".to_owned(),
    });
    let mut diagnostics = DiagnosticsList::new("Diagnostics")
        .item(diagnostic("preview", "plain").fix_preview(DiagnosticFixPreview::new(preview)));
    let _ = diagnostics.apply_action(DiagnosticsListAction::ToggleFixPreview(DiagnosticId::new(
        "preview",
    )));

    assert_color_emoji_unavailable(render_frame(&context, &mut adapter, &mut diagnostics));
}

#[test]
fn bulk_preview_includes_items_excluded_by_the_active_filter() {
    let context = egui::Context::default();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("bulk-excluded").expect("adapter initializes");
    let mut diagnostics = DiagnosticsList::new("Diagnostics")
        .item(diagnostic("fixable", "fixable").quickfix(DiagnosticAction::new("fix", "Fix")))
        .item(DiagnosticItem::new(
            "excluded",
            DiagnosticSeverity::Warning,
            "excluded",
            DiagnosticLocation::new("src/lib.rs", 2, 1),
        ));
    let _ = diagnostics.apply_action(DiagnosticsListAction::SetSeverityFilter(
        [DiagnosticSeverity::Error].into_iter().collect(),
    ));
    let _ = diagnostics.apply_action(DiagnosticsListAction::OpenBulkPreview);

    render_frame(&context, &mut adapter, &mut diagnostics).expect("bulk preview renders");
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.text.starts_with("対象外: excluded"))
    );
}

#[test]
fn emoji_bulk_row_propagates_the_raster_error() {
    let context = egui::Context::default();
    let mut adapter = adapter_without_color_emoji("emoji-bulk-row");
    let mut diagnostics = DiagnosticsList::new("Diagnostics")
        .item(diagnostic("bulk", "⭐️").quickfix(DiagnosticAction::new("fix", "Fix")));
    let _ = diagnostics.apply_action(DiagnosticsListAction::OpenBulkPreview);

    assert_color_emoji_unavailable(render_frame(&context, &mut adapter, &mut diagnostics));
}

#[test]
fn grouped_item_top_returns_the_accumulated_offset_for_a_missing_target() {
    let mut diagnostics = DiagnosticsList::new("Diagnostics")
        .item(diagnostic("first", "first").source("first"))
        .item(diagnostic("second", "second").source("second"));
    let _ = diagnostics.apply_action(DiagnosticsListAction::SetGroupBy(
        DiagnosticsGroupBy::Source,
    ));
    let snapshot = diagnostics.render_snapshot();
    let heights = vec![ITEM_HEIGHT; snapshot.visible.visible_ids.len()];
    let expected = snapshot.visible.groups.len() as f32 * ITEM_HEIGHT + heights.iter().sum::<f32>();

    assert_eq!(
        EguiDiagnosticsListAdapter::item_top(
            &snapshot,
            &heights,
            &DiagnosticId::new("missing"),
            ITEM_HEIGHT,
        ),
        expected
    );
}

#[path = "defensive_render_coverage_tests/emoji_raster_controls.rs"]
mod emoji_raster_controls;
use emoji_raster_controls::{
    adapter_without_color_emoji, assert_color_emoji_unavailable, diagnostic, render_frame,
};
