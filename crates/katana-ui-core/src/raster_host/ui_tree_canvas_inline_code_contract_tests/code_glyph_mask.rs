use super::*;

pub(super) fn assert_bidi_inline_code_canvas(
    renderer: &UiTreeCanvasRenderer,
    theme: &ThemeSnapshot,
    area: UiTreeRenderArea,
    separator: &str,
    root: &UiNode,
    link_hit: &UiTreeHostActionHit,
) {
    let palette = UiTreeCanvasPalette::from_theme(theme);
    let mut canvas = Canvas::new(AREA_WIDTH, AREA_HEIGHT, palette.background);
    renderer.render(&mut canvas, root, area);
    let run = canvas
        .text_runs()
        .iter()
        .find(|run| run.text().contains("xyz"))
        .expect("the code raster run after the paragraph separator must be emitted");
    let rect = (run.x(), run.y(), run.right(), run.bottom());
    let (left, right) = code_run_glyph_x_bounds(
        &canvas,
        rect,
        palette.background,
        palette.inline_code_background,
    )
    .expect("the code raster run after the paragraph separator must contain glyph pixels");
    assert_eq!(
        left, link_hit.rect.x,
        "the visible code glyph and link hit must start at the same x after {separator:?}"
    );
    assert_eq!(
        right - left,
        link_hit.rect.width,
        "the visible code glyph and link hit must have the same width after {separator:?}"
    );
    assert!(
        run.x() <= link_hit.rect.x
            && link_hit.rect.x.saturating_add(link_hit.rect.width) <= run.right(),
        "the code raster run must contain the link hit after {separator:?}"
    );
    assert_eq!(
        Some(format!("אבג{separator}xyz")),
        canvas.copy_text_in_selection(Some((0, 0)), Some((rect.2, rect.3))),
        "selection copy must retain the code fragment after {separator:?}"
    );
    assert!(
        canvas.draw_text_selection_highlight(
            Some((rect.0, rect.1)),
            Some((rect.2, rect.3)),
            palette.selection
        ),
        "selection highlight must include the code fragment after {separator:?}"
    );
}

pub(super) fn code_run_glyph_x_bounds(
    canvas: &Canvas,
    (left, top, right, bottom): (usize, usize, usize, usize),
    background: u32,
    inline_code_background: u32,
) -> Option<(usize, usize)> {
    let mut glyph_left = right.min(canvas.width());
    let mut glyph_right = left.min(canvas.width());
    for y in top..bottom.min(canvas.height()) {
        for x in left..right.min(canvas.width()) {
            let pixel = canvas.pixels()[y * canvas.width() + x];
            if pixel != background && pixel != inline_code_background {
                glyph_left = glyph_left.min(x);
                glyph_right = glyph_right.max(x.saturating_add(1));
            }
        }
    }
    (glyph_left < glyph_right).then_some((glyph_left, glyph_right))
}

pub(super) fn link_color_mask(
    canvas: &Canvas,
    color: u32,
    rect: UiTreeHitRect,
    max_row: Option<usize>,
) -> Vec<bool> {
    (rect.y..rect.y.saturating_add(rect.height))
        .enumerate()
        .flat_map(|(row, y)| {
            (rect.x..rect.x.saturating_add(rect.width)).map(move |x| {
                x < canvas.width()
                    && y < canvas.height()
                    && max_row.is_none_or(|last_row| row <= last_row)
                    && canvas.pixels()[y * canvas.width() + x] == color
            })
        })
        .collect()
}

pub(super) fn glyph_mask_summary(
    mask: &[bool],
    width: usize,
) -> (usize, Option<(usize, usize, usize, usize)>) {
    let mut count = 0;
    let mut min_x = usize::MAX;
    let mut min_y = usize::MAX;
    let mut max_x = 0;
    let mut max_y = 0;
    for (index, painted) in mask.iter().enumerate() {
        if !painted {
            continue;
        }
        count += 1;
        let x = index % width;
        let y = index / width;
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    let bounds = (count > 0).then_some((min_x, min_y, max_x, max_y));
    (count, bounds)
}
