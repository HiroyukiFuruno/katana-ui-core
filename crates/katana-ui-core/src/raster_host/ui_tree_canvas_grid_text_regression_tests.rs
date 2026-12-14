use super::{
    Canvas, UiTreeCanvasRenderer, UiTreeRenderArea, UiTreeStorybookHost, UiTreeSurfaceHost,
};
use crate::render_model::{
    UiGridCell, UiGridCellAppearance, UiGridProps, UiGridViewport, UiGridWrapMode, UiNode,
    UiNodeKind, UiRect,
};
use crate::theme::ThemeSnapshot;

const BACKGROUND: u32 = 0xFEFEFE;

#[test]
fn public_hosts_measure_the_lines_they_paint() {
    let storybook = UiTreeStorybookHost::new(ThemeSnapshot::light());
    let surface = UiTreeSurfaceHost::new(ThemeSnapshot::light());
    for (text, width, wrap, mode) in [
        ("MMMMMMMM", 35, true, UiGridWrapMode::Word),
        ("MMMMMMMM", 36, true, UiGridWrapMode::Grapheme),
        ("abc\r\nXYZ", 90, false, UiGridWrapMode::Word),
        ("漢字かなABC", 45, true, UiGridWrapMode::Grapheme),
    ] {
        let appearance = UiGridCellAppearance {
            wrap_text: wrap,
            wrap_mode: mode,
            ..Default::default()
        };
        let count = surface.grid_cell_line_count(text, &appearance, width);
        assert_eq!(
            count,
            storybook.grid_cell_line_count(text, &appearance, width)
        );
        let height = 200;
        let root = measurement_grid(text, width as u32, height, appearance);
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width,
            height: height as usize,
            scroll_y: 0.0,
        };
        let mut first = Canvas::new(width, height as usize, BACKGROUND);
        let mut second = Canvas::new(width, height as usize, BACKGROUND);
        surface.render(&mut first, &root, area);
        storybook.render(&mut second, &root, area);
        assert_eq!(first.pixels(), second.pixels());
        for line in 0..count {
            let painted = (line * 21..(line + 1) * 21)
                .any(|y| (0..width).any(|x| pixel_at(&first, x, y) != BACKGROUND));
            assert!(painted, "missing line {line} for {text:?} at width {width}");
        }
        assert!(
            (count * 21..height as usize)
                .all(|y| (0..width).all(|x| pixel_at(&first, x, y) == BACKGROUND))
        );
    }
}

fn measurement_grid(
    text: &str,
    width: u32,
    height: u32,
    appearance: UiGridCellAppearance,
) -> UiNode {
    let rect = UiRect::new(0, 0, width, height);
    UiNode::new(UiNodeKind::Grid, "grid").grid(UiGridProps {
        viewport: UiGridViewport {
            width,
            height,
            ..Default::default()
        },
        show_grid_lines: false,
        cells: vec![UiGridCell {
            bounds: rect,
            clipped_bounds: rect,
            text: text.to_owned(),
            appearance,
            ..Default::default()
        }],
        ..Default::default()
    })
}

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
