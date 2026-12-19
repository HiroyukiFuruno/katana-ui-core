use super::super::{
    TextSurfaceAutomaticGutterOverride, TextSurfaceAutomaticGutterPresentation,
    TextSurfaceAutomaticGutterRangeOverride, TextSurfaceGutterRangeStartAnchor,
    TextSurfaceGutterRowId,
};

use super::*;

#[test]
fn gutter_builders_defaults_width_and_range_boundaries_are_total() {
    let source = "日\nnext";
    let layout = gutter_total_layout(source);
    let presentation = gutter_total_presentation(source);
    assert_eq!(presentation.overrides.len(), 1);

    let controlled = TextSurfaceGutter::from_controlled_automatic(presentation);
    assert!(controlled.is_controlled_automatic());
    assert!(controlled.layout_derived_width(&layout) > 0);
    let rows = controlled.resolved_rows(&layout);
    assert_eq!(rows[1].marker_id.as_deref(), Some("range.marker"));

    let explicit = TextSurfaceGutter::new(GUTTER_WIDTH).row(
        TextSurfaceGutterRow::new(0, "one")
            .marker_id("explicit.marker")
            .accessibility_label("explicit label")
            .accessibility_description("explicit description")
            .visual_role("explicit"),
    );
    assert_eq!(explicit.layout_derived_width(&layout), GUTTER_WIDTH);
    assert_eq!(explicit.resolved_rows(&layout).len(), 1);
}

fn gutter_total_presentation(source: &str) -> TextSurfaceAutomaticGutterPresentation {
    let row_id = TextSurfaceGutterRowId::for_logical_row(1);
    assert_eq!(row_id.as_str(), "kuc-gutter-row-1");
    let row_override = TextSurfaceAutomaticGutterOverride::default()
        .marker_id("row.marker")
        .accessibility_label("row label")
        .accessibility_description("row description")
        .visual_role("attention");
    assert_eq!(row_override.marker_id.as_deref(), Some("row.marker"));
    assert_eq!(
        row_override.accessibility_description.as_deref(),
        Some("row description")
    );
    let following = TextSurfaceAutomaticGutterRangeOverride {
        byte_start: "日".len(),
        byte_end: "日\n".len(),
        start_anchor: TextSurfaceGutterRangeStartAnchor::FollowingLine,
        marker_id: "range.marker".into(),
        priority: 1,
        accessibility_label: "range label".into(),
        accessibility_description: None,
        visual_role: "range".into(),
        icon: None,
    };
    let invalid_reversed = TextSurfaceAutomaticGutterRangeOverride {
        byte_start: source.len(),
        byte_end: 0,
        ..following.clone()
    };
    let invalid_end = TextSurfaceAutomaticGutterRangeOverride {
        byte_start: 0,
        byte_end: source.len() + 1,
        ..following.clone()
    };
    let invalid_boundary = TextSurfaceAutomaticGutterRangeOverride {
        byte_start: 1,
        byte_end: "日".len(),
        ..following.clone()
    };
    TextSurfaceAutomaticGutterPresentation::default()
        .override_row(row_id.clone(), TextSurfaceAutomaticGutterOverride::new())
        .override_row(row_id, row_override)
        .override_range(invalid_reversed)
        .override_range(invalid_end)
        .override_range(invalid_boundary)
        .override_range(following)
}

#[test]
fn automatic_gutter_deduplicates_soft_wrapped_visual_lines_per_logical_row() {
    let source = "ab";
    let surface = TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("soft-wrap-gutter").value(source),
            vec![UiTextSpan::plain(source)],
            TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
        )
        .gutter(TextSurfaceGutter::new(GUTTER_WIDTH).automatic_numbered()),
    );
    let layout = TextSurfaceLayout::from_grapheme_boxes(
        "soft-wrap-gutter",
        UiRect::new(TEXT_ORIGIN_X, 0, 80, 40),
        source,
        vec![
            grapheme_box(0, 0, 1, TEXT_ORIGIN_X, 0),
            grapheme_box(1, 1, source.len(), TEXT_ORIGIN_X, 20),
        ],
    );
    assert_eq!(
        layout
            .lines
            .iter()
            .map(|line| line.logical_row)
            .collect::<Vec<_>>(),
        vec![0, 0]
    );
    let frame = surface.frame(&layout);
    assert_eq!(frame.gutter.len(), 1);
    assert_eq!(frame.gutter[0].logical_row, 0);
    assert_eq!(frame.gutter[0].bounds.y, 0);
    assert_eq!(frame.accessibility.gutter_targets.len(), 1);
    assert_eq!(frame.accessibility.gutter_targets[0].bounds.y, 0);
    assert_eq!(frame.visible_logical_rows, vec![0]);
}

#[path = "tests/gutter_layout_range.rs"]
mod gutter_layout_range;
use gutter_layout_range::{grapheme_box, range_marker};

#[path = "tests/range_marker_invalid.rs"]
mod range_marker_invalid;
use range_marker_invalid::{
    assert_priority_marker_frame, gutter_total_layout, priority_range_gutter,
};
