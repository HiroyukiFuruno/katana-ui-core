use super::{UiTreeHitRect, clip_row_rect, logical_rect_height};

#[test]
fn fractional_row_geometry_rounds_and_clips_at_the_row_edges() {
    assert_eq!(logical_rect_height(3.25, 4), 5);
    assert_eq!(logical_rect_height(-0.5, 4), 4);

    let clipped = clip_row_rect(
        UiTreeHitRect {
            x: 2,
            y: 8,
            width: 20,
            height: 10,
        },
        10,
        14,
    );
    assert_eq!(
        clipped,
        Some(UiTreeHitRect {
            x: 2,
            y: 10,
            width: 20,
            height: 4,
        })
    );
    assert!(
        clip_row_rect(
            UiTreeHitRect {
                x: 0,
                y: 20,
                width: 1,
                height: 2,
            },
            10,
            14,
        )
        .is_none()
    );
}
