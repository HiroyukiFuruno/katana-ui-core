const SWITCH_CANVAS_WIDTH: usize = 80;
const SWITCH_CANVAS_HEIGHT: usize = 48;
use super::{draw_switch, switch_thumb_fill};
use crate::visual::canvas::Canvas;
use crate::visual::palette::VisualPalette;
use katana_ui_core::theme::ThemeSnapshot;
use std::collections::HashSet;

const SWITCH_X: usize = 8;
const SWITCH_Y: usize = 8;
const SWITCH_WIDTH: usize = 48;
const SWITCH_HEIGHT: usize = 22;
const MIN_SMOOTH_COLOR_COUNT: usize = 6;

#[test]
fn switch_surface_has_smooth_edge_pixels() {
    let palette = VisualPalette::from_theme(&ThemeSnapshot::dark());
    let canvas = rendered_switch(&palette, true);
    let colors = switch_colors(&canvas);

    assert!(colors.len() >= MIN_SMOOTH_COLOR_COUNT);
}

#[test]
fn switch_thumb_is_filled_instead_of_cut_out_from_background() {
    let palette = VisualPalette::from_theme(&ThemeSnapshot::dark());
    let canvas = rendered_switch(&palette, true);
    let thumb_center_x = SWITCH_X + SWITCH_WIDTH - 11;
    let thumb_center_y = SWITCH_Y + SWITCH_HEIGHT / 2;
    let color = canvas.pixels()[thumb_center_y * canvas.width() + thumb_center_x];

    assert_eq!(switch_thumb_fill(&palette, false), color);
    assert_ne!(palette.background, color);
}

fn rendered_switch(palette: &VisualPalette, enabled: bool) -> Canvas {
    let mut canvas = Canvas::new(
        SWITCH_CANVAS_WIDTH,
        SWITCH_CANVAS_HEIGHT,
        palette.background,
    );
    draw_switch(
        &mut canvas,
        palette,
        SWITCH_X,
        SWITCH_Y,
        SWITCH_WIDTH,
        SWITCH_HEIGHT,
        enabled,
    );
    canvas
}

fn switch_colors(canvas: &Canvas) -> HashSet<u32> {
    let mut colors = HashSet::new();
    for y in SWITCH_Y..SWITCH_Y + SWITCH_HEIGHT {
        for x in SWITCH_X..SWITCH_X + SWITCH_WIDTH {
            colors.insert(canvas.pixels()[y * canvas.width() + x]);
        }
    }
    colors
}
