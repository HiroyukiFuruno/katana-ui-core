use super::*;
use crate::atom::{TextArea, TextAreaAction, TextAreaCompositionPhase};
use crate::text_surface::{TextSurface, TextSurfaceAction, TextSurfaceProps, TextSurfaceViewport};

const TEST_VIEWPORT_HEIGHT: u32 = 20;

fn composing_surface(value: &str, start: usize, end: usize) -> TextSurface {
    /* WHY: 通常の入力では作れない不正なバイト境界も復元時の描画で検査する。 */
    let mut saved = serde_json::to_value(TextArea::new("test").value(value)).unwrap();
    saved["state"]["selection"] = serde_json::json!({ "start": start, "end": end });
    saved["state"]["caret"] = serde_json::json!(end);
    let text_area = serde_json::from_value(saved).unwrap();
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        text_area,
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 100, TEST_VIEWPORT_HEIGHT),
    ));
    let _ = surface.apply_action(TextSurfaceAction::TextArea(TextAreaAction::composition(
        TextAreaCompositionPhase::Update,
        "X",
        1,
    )));
    surface
}

#[test]
fn composed_text_orders_reversed_selection_bounds_before_replacing_text() {
    let surface = composing_surface("abcd", 3, 1);
    assert_eq!("aXd", composed_text(&surface));
}

#[test]
fn composed_text_fails_closed_for_non_character_boundary_before_and_after() {
    let before_invalid = composing_surface("あ", 1, 2);
    assert_eq!("あ", composed_text(&before_invalid));

    let after_invalid = composing_surface("あ", 0, 1);
    assert_eq!("あ", composed_text(&after_invalid));
}
