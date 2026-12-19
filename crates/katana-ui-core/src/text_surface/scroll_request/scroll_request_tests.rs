use super::*;

use crate::render_model::UiRect;

use crate::text_surface::scroll_request_types::{
    TextSurfaceLogicalPixels, TextSurfaceScrollAlignment, TextSurfaceScrollRequest,
    TextSurfaceScrollRequestToken,
};

use crate::text_surface::state::TextSurfaceScrollBounds;

use crate::text_surface::{
    layout_model::{TextSurfaceGraphemeBox, TextSurfaceLayout},
    scroll_request_types::TextSurfaceScrollTarget,
};

fn assert_target_scroll_alignments() {
    let request_nearest = TextSurfaceScrollRequest::new(
        TextSurfaceScrollRequestToken::new("nearest"),
        TextSurfaceScrollTarget::ByteOffset { byte_offset: 0 },
        TextSurfaceScrollAlignment::Nearest,
    );
    let (nearest_x, nearest_y) = aligned_scroll_offset(
        BEYOND_LIMIT,
        BEYOND_LIMIT,
        Some(UiRect::new(0, 2, TARGET_WIDTH, 2)),
        UiRect::new(0, 0, VIEWPORT_EXTENT, VIEWPORT_EXTENT),
        &request_nearest,
        TextSurfaceScrollBounds::from_extents(
            CONTENT_EXTENT,
            CONTENT_EXTENT,
            VIEWPORT_EXTENT,
            VIEWPORT_EXTENT,
        ),
        1.0,
    );
    assert_eq!(12, nearest_x);
    assert_eq!(12, nearest_y);

    assert_end_alignment();
    assert_center_alignment();
}

fn assert_end_alignment() {
    let (clamped_x, clamped_y) = aligned_scroll_offset(
        NEAR_LIMIT,
        NEAR_LIMIT,
        Some(UiRect::new(
            BEYOND_LIMIT,
            BEYOND_LIMIT,
            VIEWPORT_EXTENT,
            VIEWPORT_EXTENT,
        )),
        UiRect::new(0, 0, VIEWPORT_EXTENT, VIEWPORT_EXTENT),
        &TextSurfaceScrollRequest::new(
            TextSurfaceScrollRequestToken::new("end"),
            TextSurfaceScrollTarget::ByteOffset { byte_offset: 2 },
            TextSurfaceScrollAlignment::End,
        ),
        TextSurfaceScrollBounds::from_extents(
            CONTENT_EXTENT,
            CONTENT_EXTENT,
            VIEWPORT_EXTENT,
            VIEWPORT_EXTENT,
        ),
        1.0,
    );
    assert_eq!(11, clamped_x);
    assert_eq!(12, clamped_y);
}

fn assert_center_alignment() {
    let (_, centered_y) = aligned_scroll_offset(
        0,
        0,
        Some(UiRect::new(0, VIEWPORT_BOTTOM, TARGET_WIDTH, 2)),
        UiRect::new(0, 0, VIEWPORT_EXTENT, VIEWPORT_EXTENT),
        &TextSurfaceScrollRequest::new(
            TextSurfaceScrollRequestToken::new("center"),
            TextSurfaceScrollTarget::ByteOffset { byte_offset: 0 },
            TextSurfaceScrollAlignment::Center,
        ),
        TextSurfaceScrollBounds::from_extents(
            CONTENT_EXTENT,
            CONTENT_EXTENT,
            VIEWPORT_EXTENT,
            VIEWPORT_EXTENT,
        ),
        1.0,
    );
    assert_eq!(5, centered_y);
}

fn assert_nearest_scroll_branches() {
    let request_nearest = TextSurfaceScrollRequest::new(
        TextSurfaceScrollRequestToken::new("nearest"),
        TextSurfaceScrollTarget::ByteOffset { byte_offset: 0 },
        TextSurfaceScrollAlignment::Nearest,
    );
    for (target, expected_y) in [
        (UiRect::new(0, -2, TARGET_WIDTH, 2), VIEWPORT_BOTTOM),
        (UiRect::new(0, MAX_SCROLL, TARGET_WIDTH, 2), MAX_SCROLL),
        (UiRect::new(0, 2, TARGET_WIDTH, 2), INITIAL_OFFSET),
    ] {
        let (_, y) = aligned_scroll_offset(
            0,
            INITIAL_OFFSET,
            Some(target),
            UiRect::new(0, 0, VIEWPORT_EXTENT, VIEWPORT_EXTENT),
            &request_nearest,
            TextSurfaceScrollBounds::from_extents(
                CONTENT_EXTENT,
                CONTENT_EXTENT,
                VIEWPORT_EXTENT,
                VIEWPORT_EXTENT,
            ),
            1.0,
        );
        assert_eq!(expected_y, y);
    }
}

fn assert_empty_and_invalid_scale_requests() {
    let no_target = aligned_scroll_offset(
        INITIAL_X,
        INITIAL_Y,
        None,
        UiRect::new(0, 0, VIEWPORT_EXTENT, VIEWPORT_EXTENT),
        &TextSurfaceScrollRequest::new(
            TextSurfaceScrollRequestToken::new("no-target"),
            TextSurfaceScrollTarget::ByteOffset { byte_offset: 0 },
            TextSurfaceScrollAlignment::Nearest,
        ),
        TextSurfaceScrollBounds::from_extents(
            CONTENT_EXTENT,
            CONTENT_EXTENT,
            VIEWPORT_EXTENT,
            VIEWPORT_EXTENT,
        ),
        f32::NAN,
    );
    assert_eq!((3, 4), no_target);

    assert_eq!(
        (4, 5),
        aligned_scroll_offset(
            3,
            4,
            None,
            UiRect::new(0, 0, 8, 8),
            &TextSurfaceScrollRequest::new(
                TextSurfaceScrollRequestToken::new("invalid-scale"),
                TextSurfaceScrollTarget::RelativePixels {
                    delta_x: TextSurfaceLogicalPixels::new(1.0),
                    delta_y: TextSurfaceLogicalPixels::new(1.0),
                },
                TextSurfaceScrollAlignment::Nearest,
            ),
            TextSurfaceScrollBounds::from_extents(20, 20, 8, 8),
            f32::NAN,
        )
    );
}

#[path = "tests/bounds_target_assert.rs"]
mod bounds_target_assert;

const CONTENT_EXTENT: u32 = 20;
const TARGET_WIDTH: u32 = 4;
const VIEWPORT_EXTENT: u32 = 8;
const NEAR_LIMIT: i32 = 11;
const MAX_SCROLL: i32 = 12;
const INITIAL_OFFSET: i32 = 10;
const INITIAL_X: i32 = 3;
const BEYOND_LIMIT: i32 = 20;
const VIEWPORT_BOTTOM: i32 = 8;
const INITIAL_Y: i32 = 4;
