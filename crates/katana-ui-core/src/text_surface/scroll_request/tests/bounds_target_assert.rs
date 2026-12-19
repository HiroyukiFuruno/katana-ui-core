use super::*;

#[test]
fn target_bounds_covers_all_target_kinds_and_rejections() {
    let layout = target_bounds_layout();
    assert_target_bounds_for_valid_targets(&layout);
    assert_target_bounds_rejections(&layout);
}

pub(super) fn target_bounds_layout() -> TextSurfaceLayout {
    TextSurfaceLayout::from_grapheme_boxes(
        "scroll-request-layout",
        UiRect::new(0, 0, 60, 40),
        "ab\nc",
        vec![
            TextSurfaceGraphemeBox {
                grapheme_index: 0,
                byte_start: 0,
                byte_end: 1,
                bounds: UiRect::new(0, 0, 10, 20),
            },
            TextSurfaceGraphemeBox {
                grapheme_index: 1,
                byte_start: 1,
                byte_end: 2,
                bounds: UiRect::new(10, 0, 10, 20),
            },
            TextSurfaceGraphemeBox {
                grapheme_index: 2,
                byte_start: 2,
                byte_end: 3,
                bounds: UiRect::new(20, 0, 1, 20),
            },
            TextSurfaceGraphemeBox {
                grapheme_index: 3,
                byte_start: 3,
                byte_end: 4,
                bounds: UiRect::new(0, 20, 10, 20),
            },
        ],
    )
}

pub(super) fn assert_target_bounds_for_valid_targets(layout: &TextSurfaceLayout) {
    assert_eq!(
        Some(UiRect::new(0, 20, 10, 20)),
        target_bounds(
            layout,
            &TextSurfaceScrollTarget::LogicalRow { logical_row: 1 }
        )
        .ok()
        .flatten()
    );
    assert_eq!(
        Some(UiRect::new(0, 0, 10, 20)),
        target_bounds(
            layout,
            &TextSurfaceScrollTarget::ByteOffset { byte_offset: 0 }
        )
        .ok()
        .flatten()
    );
    assert_eq!(
        Some(UiRect::new(0, 0, 20, 20)),
        target_bounds(
            layout,
            &TextSurfaceScrollTarget::ByteRange {
                byte_start: 0,
                byte_end: 2,
            },
        )
        .ok()
        .flatten()
    );
    assert_eq!(
        None,
        target_bounds(
            layout,
            &TextSurfaceScrollTarget::RelativePixels {
                delta_x: TextSurfaceLogicalPixels::new(2.0),
                delta_y: TextSurfaceLogicalPixels::new(-1.0),
            },
        )
        .ok()
        .flatten()
    );
}

pub(super) fn assert_target_bounds_rejections(layout: &TextSurfaceLayout) {
    assert_eq!(
        Err(TextSurfaceScrollRequestRejection::LogicalRowNotFound),
        target_bounds(
            layout,
            &TextSurfaceScrollTarget::LogicalRow { logical_row: 9 }
        ),
    );
    assert_eq!(
        Err(TextSurfaceScrollRequestRejection::InvalidByteRange),
        target_bounds(
            layout,
            &TextSurfaceScrollTarget::ByteRange {
                byte_start: 2,
                byte_end: 1,
            }
        ),
    );
    assert_eq!(
        Err(TextSurfaceScrollRequestRejection::InvalidUtf8Boundary),
        target_bounds(
            layout,
            &TextSurfaceScrollTarget::ByteRange {
                byte_start: 1,
                byte_end: 9,
            }
        ),
    );
    assert_eq!(
        Err(TextSurfaceScrollRequestRejection::NonFiniteRelativePixels),
        target_bounds(
            layout,
            &TextSurfaceScrollTarget::RelativePixels {
                delta_x: TextSurfaceLogicalPixels::new(f32::INFINITY),
                delta_y: TextSurfaceLogicalPixels::new(1.0),
            },
        ),
    );
}

#[test]
fn aligned_scroll_offset_branches_by_alignment_and_clamps_into_bounds() {
    assert_relative_scroll_offset_is_clamped();
    assert_target_scroll_alignments();
    assert_nearest_scroll_branches();
    assert_empty_and_invalid_scale_requests();
}

pub(super) fn assert_relative_scroll_offset_is_clamped() {
    let request_start = TextSurfaceScrollRequest::new(
        TextSurfaceScrollRequestToken::new("start"),
        TextSurfaceScrollTarget::RelativePixels {
            delta_x: TextSurfaceLogicalPixels::new(3.0),
            delta_y: TextSurfaceLogicalPixels::new(4.0),
        },
        TextSurfaceScrollAlignment::Center,
    );
    let bounds = TextSurfaceScrollBounds::from_extents(20, 20, 8, 8);
    let (start_x, start_y) = aligned_scroll_offset(
        6,
        10,
        None,
        UiRect::new(0, 0, 8, 8),
        &request_start,
        bounds,
        2.0,
    );
    assert_eq!(9, start_x);
    assert_eq!(12, start_y);
}
