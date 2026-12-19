use super::*;
use crate::text_selection::{UiTextCaretHit, UiTextCaretPosition};

#[test]
fn bidi_run_boundaries_keep_both_visual_caret_candidates() {
    let text = "a\u{05d0}\u{05d1}b";
    let model = UiTextSelectionModel::new(
        text,
        vec![UiTextLineBox::new(
            0..text.len(),
            vec![
                UiTextGlyphBox::new(0, 0..1, UiRect::new(0, 0, 10, 10), 10),
                UiTextGlyphBox::new(1, 1..3, UiRect::new(20, 0, 10, 10), 10),
                UiTextGlyphBox::new(2, 3..5, UiRect::new(10, 0, 10, 10), 10),
                UiTextGlyphBox::new(3, 5..6, UiRect::new(30, 0, 10, 10), 10),
            ],
        )],
    );

    assert_eq!(3, model.point_to_caret(11, 5));
    assert_eq!(2, model.point_to_caret(19, 5));
    assert_eq!(2, model.point_to_caret(21, 5));
    assert_eq!(1, model.point_to_caret(29, 5));

    let selection = model.drag_range((11, 5), (19, 5));
    assert_eq!(UiTextSelectionRange::new(3, 2), selection);
    assert_eq!(
        vec![UiRect::new(10, 0, 10, 10)],
        model.highlight_rects(selection)
    );
}

#[test]
fn selected_visual_caret_affinity_is_available_for_rendering() {
    let text = "a\u{05d0}\u{05d1}b";
    let model = UiTextSelectionModel::new(
        text,
        vec![UiTextLineBox::new(
            0..text.len(),
            vec![
                UiTextGlyphBox::new(0, 0..1, UiRect::new(0, 0, 10, 10), 10),
                UiTextGlyphBox::new(1, 1..3, UiRect::new(20, 0, 10, 10), 10),
                UiTextGlyphBox::new(2, 3..5, UiRect::new(10, 0, 10, 10), 10),
                UiTextGlyphBox::new(3, 5..6, UiRect::new(30, 0, 10, 10), 10),
            ],
        )],
    );

    let affinity = model.point_to_caret_position(11, 5);

    assert_eq!(
        UiTextCaretPosition {
            position: 3,
            x: 10,
            line_y: 0,
            glyph_index: Some(2),
        },
        affinity
    );
    assert_eq!(
        UiRect::new(10, 0, 1, 10),
        model.caret_rect_with_affinity(UiTextSelectionRange::caret(3), Some(affinity))
    );
}

#[test]
fn affinity_caret_uses_the_hit_glyph_height_in_mixed_bidi_line() {
    let text = "a\u{05d0}";
    let model = UiTextSelectionModel::new(
        text,
        vec![UiTextLineBox::new(
            0..text.len(),
            vec![
                UiTextGlyphBox::new(0, 0..1, UiRect::new(0, 0, 10, 8), 8),
                UiTextGlyphBox::new(1, 1..3, UiRect::new(10, 0, 10, 24), 24),
            ],
        )],
    );

    let affinity = model.point_to_caret_position(19, 5);

    assert_eq!(
        UiTextCaretPosition {
            position: 1,
            x: 20,
            line_y: 0,
            glyph_index: Some(1),
        },
        affinity,
        "the hit resolves to the RTL glyph's visual candidate"
    );
    assert_eq!(
        UiRect::new(20, 0, 1, 24),
        model.caret_rect_with_affinity(UiTextSelectionRange::caret(1), Some(affinity)),
        "the caret must use the glyph that emitted the hit affinity"
    );
}

#[test]
fn caret_hits_with_different_glyphs_are_not_equal_at_the_same_position() {
    let position = UiTextCaretPosition {
        position: 1,
        x: 20,
        line_y: 0,
        glyph_index: None,
    };
    let first = UiTextCaretHit::from_position_and_glyph(position, Some(0));
    let second = UiTextCaretHit::from_position_and_glyph(position, Some(1));

    assert_ne!(first, second);
}

#[test]
fn caret_hit_and_rect_preserve_glyph_or_default_affinity() {
    let model = UiTextSelectionModel::new(
        "a",
        vec![UiTextLineBox::new(
            0..1,
            vec![UiTextGlyphBox::new(0, 0..1, UiRect::new(10, 4, 8, 12), 16)],
        )],
    );
    let hit = model.caret_hit_for_point(10, 8);
    assert_eq!(Some(0), hit.glyph_index());
    assert_eq!(UiRect::new(10, 4, 1, 12), model.caret_rect_for_hit(hit));

    let empty = UiTextSelectionModel::new("", Vec::new());
    let default_hit = empty.caret_hit_for_point(10, 8);
    assert_eq!(None, default_hit.glyph_index());
    assert_eq!(UiRect::default(), empty.caret_rect_for_hit(default_hit));
}

#[test]
fn resolved_bidi_direction_does_not_change_the_serialized_model_shape() -> serde_json::Result<()> {
    let model = UiTextSelectionModel::new(
        "\u{05d0}",
        vec![UiTextLineBox::new(
            0..2,
            vec![UiTextGlyphBox::new(0, 0..2, UiRect::new(10, 0, 10, 10), 10)],
        )],
    );

    let serialized = serde_json::to_value(&model)?;
    assert_eq!(Some(2), serialized.as_object().map(serde_json::Map::len));
    assert!(
        serialized
            .as_object()
            .is_some_and(|object| object.contains_key("text"))
    );
    assert!(
        serialized
            .as_object()
            .is_some_and(|object| object.contains_key("lines"))
    );
    let restored: UiTextSelectionModel = serde_json::from_value(serialized)?;
    assert_eq!(1, restored.point_to_caret(11, 5));
    assert_eq!(0, restored.point_to_caret(19, 5));
    Ok(())
}

#[test]
fn resolved_bidi_direction_participates_in_model_equality() {
    let ltr = UiTextSelectionModel::new(
        "a",
        vec![UiTextLineBox::new(
            0..1,
            vec![UiTextGlyphBox::new(0, 0..1, UiRect::new(0, 0, 10, 10), 10)],
        )],
    );
    let mut rtl = ltr.clone();
    rtl.resolved_bidi_rtl = Some(true);

    assert_ne!(ltr, rtl);
}

#[test]
fn a_single_rtl_grapheme_uses_its_resolved_direction() {
    let model = UiTextSelectionModel::new(
        "\u{05d0}",
        vec![UiTextLineBox::new(
            0..2,
            vec![UiTextGlyphBox::new(0, 0..2, UiRect::new(10, 0, 10, 10), 10)],
        )],
    );

    assert_eq!(1, model.point_to_caret(11, 5));
    assert_eq!(0, model.point_to_caret(19, 5));
}
