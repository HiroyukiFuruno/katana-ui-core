use super::{Canvas, CanvasBlitRequest};
use katana_ui_core::text_selection::{UiTextLineBox, UiTextSelectionModel, UiTextSelectionRange};

#[test]
fn aligned_blit_ignores_destination_clipped_extent() {
    let source = Canvas::new_scaled(2, 1, 1.25, 0x000000);
    let target = Canvas::new_scaled(1, 1, 1.25, 0x000000);

    assert!(target.has_aligned_logical_blit_boundaries(
        &source,
        CanvasBlitRequest {
            dest_x: 0,
            dest_y: 0,
            width: 2,
            height: 1,
            source_y: 0,
        },
    ));
}

#[test]
fn aligned_blit_keeps_the_final_physical_row_after_a_source_crop() {
    let mut source = Canvas::new_scaled(1, 2, 1.25, 0x000000);
    source.set_physical(0, 1, 0x112233);
    source.set_physical(0, 2, 0x445566);
    let mut target = Canvas::new_scaled_with_logical_phase(1, 2, 1.25, 0, 1.0, 0x000000);

    target.blit_canvas(
        &source,
        CanvasBlitRequest {
            dest_x: 0,
            dest_y: 0,
            width: 1,
            height: 2,
            source_y: 1,
        },
    );

    assert_eq!(&[0x112233, 0x445566, 0x000000], target.pixels());
}

#[test]
fn separate_blits_do_not_share_text_selection_lines() {
    let mut source = Canvas::new(80, 20, 0x000000);
    source.with_text_selection_line(|canvas| {
        canvas.record_text_run("A ", 0, 0, 16, 16);
        canvas.record_text_run("code", 16, 0, 32, 16);
    });
    let mut target = Canvas::new(80, 48, 0x000000);
    for dest_y in [0, 20] {
        target.blit_canvas(
            &source,
            CanvasBlitRequest {
                dest_x: 0,
                dest_y,
                width: 80,
                height: 20,
                source_y: 0,
            },
        );
    }

    assert_eq!(
        Some("A code\nA code".to_string()),
        target.copy_text_in_selection(Some((0, 0)), Some((48, 36)))
    );
}

#[test]
fn blit_preserves_rtl_glyph_geometry_for_partial_selection_and_copy() {
    let mut source = Canvas::new(48, 8, 0x000000);
    source.record_text_run_with_glyph_positions("אבג", 4, 2, 30, 2, &[(20, 10), (10, 10), (0, 10)]);
    let mut target = Canvas::new(80, 12, 0x000000);

    target.blit_canvas(
        &source,
        CanvasBlitRequest {
            dest_x: 30,
            dest_y: 1,
            width: 48,
            height: 8,
            source_y: 0,
        },
    );

    let run = &target.text_runs()[0];
    assert_eq!(
        vec![katana_ui_core::render_model::UiRect::new(34, 3, 10, 2)],
        run.model().highlight_rects(UiTextSelectionRange::new(2, 3))
    );
    assert_eq!(
        Some("ג".to_string()),
        target.copy_text_in_selection(Some((34, 4)), Some((44, 4)))
    );
}

#[test]
fn blit_preserves_resolved_direction_for_a_single_fragment() {
    let mut source = Canvas::new(24, 12, 0x000000);
    source.record_text_run_with_glyph_positions_with_bidi_direction(
        "a",
        4,
        3,
        10,
        10,
        &[(0, 10)],
        Some(true),
    );
    let mut target = Canvas::new(48, 16, 0x000000);

    target.blit_canvas(
        &source,
        CanvasBlitRequest {
            dest_x: 20,
            dest_y: 1,
            width: 24,
            height: 12,
            source_y: 0,
        },
    );

    let run = &target.text_runs()[0];
    assert_eq!(Some(true), run.resolved_bidi_rtl());
    assert_eq!(1, run.model().point_to_caret(25, 5));
    assert_eq!(0, run.model().point_to_caret(33, 5));
}

#[test]
fn scaled_blit_preserves_text_selection_geometry() {
    let mut source = Canvas::new_scaled(24, 12, 1.25, 0x000000);
    source.record_text_run_with_glyph_positions("ab", 4, 3, 16, 8, &[(0, 8), (8, 8)]);
    let mut target = Canvas::new(48, 24, 0x000000);

    target.blit_canvas(
        &source,
        CanvasBlitRequest {
            dest_x: 12,
            dest_y: 4,
            width: 24,
            height: 12,
            source_y: 0,
        },
    );

    assert_eq!(
        Some("ab".to_owned()),
        target.copy_text_in_selection(Some((16, 7)), Some((32, 11)))
    );
    assert_eq!(
        vec![katana_ui_core::render_model::UiRect::new(16, 7, 8, 8)],
        target.text_runs()[0]
            .model()
            .highlight_rects(UiTextSelectionRange::new(0, 1))
    );
}

#[test]
fn blit_falls_back_to_uniform_geometry_when_source_glyphs_are_unavailable() {
    let mut source = Canvas::new(24, 12, 0x000000);
    source.record_text_run("fallback", 4, 3, 16, 8);
    source.text_runs[0].model =
        UiTextSelectionModel::new("fallback", vec![UiTextLineBox::new(0..8, Vec::new())]);
    let mut target = Canvas::new(48, 24, 0x000000);

    target.blit_canvas(
        &source,
        CanvasBlitRequest {
            dest_x: 12,
            dest_y: 4,
            width: 24,
            height: 12,
            source_y: 0,
        },
    );

    assert_eq!(
        Some("fallback".to_owned()),
        target.copy_text_in_selection(Some((16, 7)), Some((32, 11)))
    );
}
