const TEXT_CANVAS_SIDE: usize = 16;
const FALLBACK_RUN_SIDE: usize = 8;
use super::{
    EMPTY_SELECTION_RECT, first_selectable_text_rect, rect_overlaps, selectable_text_rect,
    selection_pixel_diff, text_keyboard_paste_scenario,
};
use crate::test_assert::KucTestExpect;
use crate::visual::Canvas;
use crate::visual::layout_metrics::LayoutRect;

#[test]
fn text_selection_audit_rejects_paste_for_non_text_pages() {
    let scenario = text_keyboard_paste_scenario("button");

    assert!(!scenario.passed);
}

#[test]
fn selectable_text_lookup_and_pixel_diff_cover_empty_and_fallback_paths() {
    assert_empty_selection_paths();
    assert_selection_pixel_diff();
    assert_fallback_text_run_selection();
    assert_rectangle_overlap_boundaries();
}

fn assert_empty_selection_paths() {
    let blank = Canvas::new(TEXT_CANVAS_SIDE, TEXT_CANVAS_SIDE, 0);
    assert!(first_selectable_text_rect("button", &blank).is_none());
    assert_eq!(EMPTY_SELECTION_RECT, selectable_text_rect("button", &blank));
    assert_eq!(0, selection_pixel_diff("button", &blank, &blank));
}

fn assert_selection_pixel_diff() {
    let before = Canvas::new(TEXT_CANVAS_SIDE, TEXT_CANVAS_SIDE, 0);
    let after = Canvas::new(TEXT_CANVAS_SIDE, TEXT_CANVAS_SIDE, 1);
    assert_eq!(
        TEXT_CANVAS_SIDE * TEXT_CANVAS_SIDE,
        selection_pixel_diff("button", &before, &after)
    );
}

fn assert_fallback_text_run_selection() {
    let mut fallback = Canvas::new(TEXT_CANVAS_SIDE, TEXT_CANVAS_SIDE, 0);
    fallback.record_text_run("fallback", 0, 0, FALLBACK_RUN_SIDE, FALLBACK_RUN_SIDE);
    assert_eq!(
        LayoutRect {
            x: 0,
            y: 0,
            width: FALLBACK_RUN_SIDE,
            height: FALLBACK_RUN_SIDE,
        },
        first_selectable_text_rect("button", &fallback)
            .kuc_expect("fallback text run must be selectable")
    );
}

fn assert_rectangle_overlap_boundaries() {
    assert!(rect_overlaps(
        LayoutRect {
            x: 0,
            y: 0,
            width: 10,
            height: 10,
        },
        LayoutRect {
            x: 9,
            y: 9,
            width: 10,
            height: 10,
        },
    ));
    assert!(!rect_overlaps(
        LayoutRect {
            x: 0,
            y: 0,
            width: 10,
            height: 10,
        },
        LayoutRect {
            x: 10,
            y: 10,
            width: 10,
            height: 10,
        },
    ));
}
