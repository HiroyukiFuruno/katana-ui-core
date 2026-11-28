use super::{Canvas, UiTreeCanvasPalette, glyph_mask_summary, link_color_mask};
use crate::raster_host::ui_tree_canvas_types::UiTreeHostActionHit;

pub(super) fn assert_inline_code_masks(
    code_width: usize,
    expected: &Canvas,
    actual: &Canvas,
    palette: UiTreeCanvasPalette,
    link_hit: &UiTreeHostActionHit,
) {
    assert_eq!(code_width, link_hit.rect.width, "metrics={link_hit:?}");
    let expected_mask = link_color_mask(expected, palette.link, link_hit.rect, None);
    let (_, Some((_, _, _, last_row))) = glyph_mask_summary(&expected_mask, link_hit.rect.width)
    else {
        panic!("the code renderer must paint opaque link glyph pixels");
    };
    let actual_mask = link_color_mask(actual, palette.link, link_hit.rect, Some(last_row));
    assert_eq!(
        glyph_mask_summary(&expected_mask, link_hit.rect.width),
        glyph_mask_summary(&actual_mask, link_hit.rect.width),
        "the inline-code glyph must occupy the same bounds as the code renderer: {link_hit:?}"
    );
    assert_eq!(
        expected_mask, actual_mask,
        "the inline-code glyph pattern must use the same face as the code renderer: {link_hit:?}"
    );
}

pub(super) fn assert_inline_code_copy(canvas: &Canvas, code_text: &str) {
    let first = canvas.text_runs().first().expect("prefix raster run");
    let last = canvas.text_runs().last().expect("suffix raster run");
    assert_eq!(
        Some(format!("prefix {code_text} suffix")),
        canvas.copy_text_in_selection(
            Some((first.x(), first.y())),
            Some((last.right(), last.bottom()))
        ),
        "raster runs split for the code face must retain their shared logical text line"
    );
}

#[cfg(test)]
mod tests {
    use super::{Canvas, UiTreeCanvasPalette, UiTreeHostActionHit, assert_inline_code_masks};
    use crate::raster_host::ui_tree_canvas_types::UiTreeHitRect;
    use crate::render_model::{
        UiCursor, UiHostActionKind, UiHostActionPlan, UiHostActionSpec, UiNode, UiNodeKind,
    };
    use crate::theme::ThemeSnapshot;

    #[test]
    #[should_panic(expected = "the code renderer must paint opaque link glyph pixels")]
    fn empty_glyph_evidence_cannot_pass_the_inline_code_contract() {
        let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
        let canvas = Canvas::new(1, 1, palette.background);
        let node = UiNode::new(UiNodeKind::Text, "link");
        let hit = UiTreeHostActionHit {
            action: UiHostActionPlan::new(
                node.id().clone(),
                UiHostActionSpec::new(UiHostActionKind::Navigation, "link", "link"),
            ),
            rect: UiTreeHitRect {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
            },
            cursor: UiCursor::Pointer,
        };
        assert_inline_code_masks(1, &canvas, &canvas, palette, &hit);
    }
}
