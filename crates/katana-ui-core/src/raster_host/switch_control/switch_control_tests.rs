use super::{draw_switch, draw_switch_with_disabled, switch_thumb_fill, switch_track_fill};
use crate::raster_host::canvas::Canvas;
use crate::raster_host::palette::VisualPalette;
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

#[test]
fn disabled_and_light_switches_keep_their_explicit_visual_tokens() {
    let dark = VisualPalette::from_theme(&ThemeSnapshot::dark());
    assert_eq!(
        super::mix_color(dark.surface, dark.muted, super::COLOR_ALPHA_MAX / 2),
        switch_track_fill(&dark, true, true)
    );
    assert_eq!(dark.muted, switch_thumb_fill(&dark, true));

    let light = VisualPalette::from_theme(&ThemeSnapshot::light());
    assert_eq!(
        super::SWITCH_THUMB_LIGHT_THEME,
        switch_thumb_fill(&light, false)
    );

    let mut canvas = Canvas::new(80, 48, dark.background);
    draw_switch_with_disabled(
        &mut canvas,
        &dark,
        SWITCH_X,
        SWITCH_Y,
        SWITCH_WIDTH,
        SWITCH_HEIGHT,
        false,
        true,
    );
    assert!(canvas.pixels().contains(&dark.muted));
}

fn rendered_switch(palette: &VisualPalette, enabled: bool) -> Canvas {
    let mut canvas = Canvas::new(CANVAS_WIDTH, CANVAS_HEIGHT, palette.background);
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

const CANVAS_WIDTH: usize = 80;
const CANVAS_HEIGHT: usize = 48;
