use super::{Canvas, UiTreeCanvasRenderer, UiTreeRenderArea};
use crate::render_model::{
    UiGridCell, UiGridCellAppearance, UiGridProps, UiGridViewport, UiNode, UiNodeKind, UiRect,
};
use crate::theme::ThemeSnapshot;

const BACKGROUND: u32 = 0xFEFEFE;

#[test]
fn grid_wrap_paints_second_line_inside_cell_and_keeps_unwrapped_single_line() {
    let draw = |wrap_text| {
        let rect = UiRect::new(0, 0, 70, 60);
        let cell = UiGridCell {
            bounds: rect,
            clipped_bounds: rect,
            text: "alpha beta gamma delta epsilon".to_owned(),
            appearance: UiGridCellAppearance {
                wrap_text,
                ..Default::default()
            },
            ..Default::default()
        };
        render_grid(
            UiGridProps {
                viewport: UiGridViewport {
                    width: 100,
                    height: 90,
                    ..Default::default()
                },
                show_grid_lines: false,
                cells: vec![cell],
                ..Default::default()
            },
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: 100,
                height: 90,
                scroll_y: 0.0,
            },
            100,
            90,
        )
    };
    let wrapped = draw(true);
    let unwrapped = draw(false);
    let changed = |canvas: &Canvas, ys: std::ops::Range<usize>, xs: std::ops::Range<usize>| {
        ys.flat_map(|y| xs.clone().map(move |x| pixel_at(canvas, x, y)))
            .filter(|pixel| *pixel != BACKGROUND)
            .count()
    };
    assert!(changed(&wrapped, 24..45, 0..70) > 0);
    assert_eq!(changed(&unwrapped, 24..45, 0..70), 0);
    assert_eq!(changed(&wrapped, 0..90, 70..100), 0);
    assert_eq!(changed(&wrapped, 60..90, 0..100), 0);
}

#[test]
fn unwrapped_explicit_newlines_agree_with_public_line_count_and_paint() {
    let appearance = UiGridCellAppearance::default();
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::light());
    let text = "alpha\r\n\nbeta";
    assert_eq!(renderer.grid_cell_line_count(text, &appearance, 70), 3);
    let rect = UiRect::new(0, 0, 70, 90);
    let cell = UiGridCell {
        bounds: rect,
        clipped_bounds: rect,
        text: text.to_owned(),
        appearance,
        ..Default::default()
    };
    let canvas = render_grid(
        UiGridProps {
            viewport: UiGridViewport {
                width: 70,
                height: 90,
                ..Default::default()
            },
            show_grid_lines: false,
            cells: vec![cell],
            ..Default::default()
        },
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 70,
            height: 90,
            scroll_y: 0.0,
        },
        70,
        90,
    );
    let third_line = (40..65)
        .flat_map(|y| (0..70).map(move |x| (x, y)))
        .filter(|(x, y)| pixel_at(&canvas, *x, *y) != BACKGROUND)
        .count();
    assert!(
        third_line > 0,
        "third line must be painted after the empty line"
    );
}

fn render_grid(props: UiGridProps, area: UiTreeRenderArea, width: usize, height: usize) -> Canvas {
    let root = UiNode::new(UiNodeKind::Grid, "grid").grid(props);
    let mut canvas = Canvas::new(width, height, BACKGROUND);
    UiTreeCanvasRenderer::new(ThemeSnapshot::light()).render(&mut canvas, &root, area);
    canvas
}

fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> u32 {
    canvas.pixels()[y * canvas.width() + x]
}
