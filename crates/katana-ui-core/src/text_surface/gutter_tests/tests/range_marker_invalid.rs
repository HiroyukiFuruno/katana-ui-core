use super::*;

pub(super) fn priority_range_gutter() -> TextSurfaceAutomaticGutterPresentation {
    let high = TextSurfaceAutomaticGutterRangeOverride {
        byte_start: "日本語\n".len(),
        byte_end: "日本語\n⭐️".len(),
        start_anchor: TextSurfaceGutterRangeStartAnchor::ContainingLine,
        marker_id: "generic.high".to_string(),
        priority: 2,
        accessibility_label: "marker".to_string(),
        accessibility_description: Some("description".to_string()),
        visual_role: "attention".to_string(),
        icon: Some(UiIconProps::new(
            "<svg viewBox=\"0 0 8 8\"><path d=\"M1 1h6v6z\"/></svg>",
        )),
    };
    let low = TextSurfaceAutomaticGutterRangeOverride {
        marker_id: "generic.low".to_string(),
        priority: 1,
        ..high.clone()
    };
    let same_priority_later = TextSurfaceAutomaticGutterRangeOverride {
        marker_id: "generic.same-priority-later".to_string(),
        ..high.clone()
    };
    TextSurfaceAutomaticGutterPresentation::new()
        .override_range(low)
        .override_range(high)
        .override_range(same_priority_later)
}

pub(super) fn assert_priority_marker_frame(
    frame: &super::super::TextSurfaceFrameRecord,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(Some("generic.high"), frame.gutter[1].marker_id.as_deref());
    assert!(frame.gutter[1].icon.is_some());
    let marker_bounds = frame.gutter[1].marker_bounds.ok_or_else(|| {
        std::io::Error::other("icon-bearing range marker must have KUC-derived bounds")
    })?;
    assert_ne!(frame.gutter[1].bounds, marker_bounds);
    assert!(marker_bounds.x >= frame.gutter[1].bounds.x);
    assert!(marker_bounds.y >= frame.gutter[1].bounds.y);
    Ok(())
}

#[test]
fn automatic_range_marker_ignores_invalid_utf8_offsets_and_reresolves_after_controlled_update() {
    let source = "日本語\n⭐️\nthird";
    let marker = range_marker();
    let mut surface = surface_with_invalid_range_marker(source, &marker);

    let updated = "prefix\n日本語\n⭐️\nthird";
    let mut updated_presentation =
        super::super::super::TextSurfacePresentation::from_props(surface.props());
    updated_presentation.value = updated.to_string();
    updated_presentation.spans = vec![UiTextSpan::plain(updated)];
    updated_presentation.automatic_gutter = Some(
        TextSurfaceAutomaticGutterPresentation::new().override_range(
            TextSurfaceAutomaticGutterRangeOverride {
                byte_start: "prefix\n日本語\n".len(),
                byte_end: "prefix\n日本語\n⭐️".len(),
                ..marker
            },
        ),
    );
    assert!(surface.synchronize_presentation(updated_presentation));
    let frame = surface.frame(&updated_range_layout(updated));
    assert_invalid_marker_is_omitted(&frame);
}

pub(super) fn surface_with_invalid_range_marker(
    source: &str,
    marker: &TextSurfaceAutomaticGutterRangeOverride,
) -> TextSurface {
    let invalid = TextSurfaceAutomaticGutterRangeOverride {
        byte_start: "日".len().saturating_sub(1),
        marker_id: "invalid".to_string(),
        ..marker.clone()
    };
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("editor").value(source),
        vec![UiTextSpan::plain(source)],
        TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
    ));
    let mut presentation =
        super::super::super::TextSurfacePresentation::from_props(surface.props());
    presentation.automatic_gutter = Some(
        TextSurfaceAutomaticGutterPresentation::new()
            .override_range(invalid)
            .override_range(marker.clone()),
    );
    assert!(surface.synchronize_presentation(presentation));
    surface
}

pub(super) fn updated_range_layout(updated: &str) -> TextSurfaceLayout {
    TextSurfaceLayout::from_grapheme_boxes(
        "updated-range",
        UiRect::new(TEXT_ORIGIN_X, 0, 80, 80),
        updated,
        vec![
            grapheme_box(0, 0, "prefix".len(), TEXT_ORIGIN_X, 0),
            grapheme_box(
                1,
                "prefix\n".len(),
                "prefix\n日本語".len(),
                TEXT_ORIGIN_X,
                20,
            ),
            grapheme_box(
                2,
                "prefix\n日本語\n".len(),
                "prefix\n日本語\n⭐️".len(),
                TEXT_ORIGIN_X,
                40,
            ),
            grapheme_box(
                3,
                "prefix\n日本語\n⭐️\n".len(),
                updated.len(),
                TEXT_ORIGIN_X,
                60,
            ),
        ],
    )
}

pub(super) fn assert_invalid_marker_is_omitted(frame: &super::super::TextSurfaceFrameRecord) {
    assert!(
        frame
            .gutter
            .iter()
            .all(|row| row.marker_id.as_deref() != Some("invalid"))
    );
    assert_eq!(
        Some(2),
        frame
            .gutter
            .iter()
            .find(|row| row.marker_id.as_deref() == Some("range.marker"))
            .map(|row| row.logical_row)
    );
}

pub(super) fn gutter_total_layout(source: &str) -> TextSurfaceLayout {
    TextSurfaceLayout::from_grapheme_boxes(
        "gutter-total",
        UiRect::new(TEXT_ORIGIN_X, 0, 50, 40),
        source,
        vec![
            grapheme_box(0, 0, "日".len(), TEXT_ORIGIN_X, 0),
            grapheme_box(1, "日\n".len(), source.len(), TEXT_ORIGIN_X, 20),
        ],
    )
}
