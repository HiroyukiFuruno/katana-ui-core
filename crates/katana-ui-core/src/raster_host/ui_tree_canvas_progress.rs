use super::canvas::Canvas;
use super::ui_tree_canvas_hit_metrics::dimension_px;
use super::ui_tree_canvas_palette::UiTreeCanvasPalette;
use katana_ui_core::render_model::{UiNode, UiTone};

const DEFAULT_DIAMETER: usize = 20;
const DEFAULT_LINEAR_WIDTH: usize = 96;
const DEFAULT_LINEAR_HEIGHT: usize = 6;
const PIXEL_CENTER_OFFSET: f32 = 0.5;
const SUCCESS_COLOR: u32 = 0x2d_a4_4e;
const WARNING_COLOR: u32 = 0xbf_87_00;

pub(super) struct UiTreeProgressRenderer;

impl UiTreeProgressRenderer {
    pub(super) fn draw(
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        palette: UiTreeCanvasPalette,
    ) {
        let (width, height) = progress_dimensions(node);
        let percent = if node.props().determinate {
            usize::from(node.props().progress_percent.min(100))
        } else {
            0
        };
        let foreground = tone_color(node.props().tone, palette);
        match node.props().interaction.value.as_str() {
            "Ring" => draw_ring(canvas, x, *y, width, height, percent, foreground, palette),
            "Pie" => draw_pie(canvas, x, *y, width, height, percent, foreground, palette),
            _ => draw_linear(canvas, x, *y, width, height, percent, foreground, palette),
        }
        *y = y.saturating_add(height);
    }
}

pub(super) fn progress_dimensions(node: &UiNode) -> (usize, usize) {
    let requested_width = dimension_px(&node.props().common.width);
    let requested_height = dimension_px(&node.props().common.height);
    let defaults = if node.props().interaction.value == "Linear" {
        (DEFAULT_LINEAR_WIDTH, DEFAULT_LINEAR_HEIGHT)
    } else {
        (DEFAULT_DIAMETER, DEFAULT_DIAMETER)
    };
    (
        if requested_width > 0 {
            requested_width
        } else {
            defaults.0
        },
        if requested_height > 0 {
            requested_height
        } else {
            defaults.1
        },
    )
}

fn draw_linear(
    canvas: &mut Canvas,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    percent: usize,
    foreground: u32,
    palette: UiTreeCanvasPalette,
) {
    canvas.fill_rect(x, y, width, height, palette.code_background);
    canvas.fill_rect(
        x,
        y,
        width.saturating_mul(percent) / 100,
        height,
        foreground,
    );
}

fn draw_ring(
    canvas: &mut Canvas,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    percent: usize,
    foreground: u32,
    palette: UiTreeCanvasPalette,
) {
    draw_radial(
        canvas, x, y, width, height, percent, foreground, palette, false,
    );
}

fn draw_pie(
    canvas: &mut Canvas,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    percent: usize,
    foreground: u32,
    palette: UiTreeCanvasPalette,
) {
    draw_radial(
        canvas, x, y, width, height, percent, foreground, palette, true,
    );
}

fn draw_radial(
    canvas: &mut Canvas,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    percent: usize,
    foreground: u32,
    palette: UiTreeCanvasPalette,
    filled: bool,
) {
    let diameter = width.min(height).max(1);
    let radius = diameter as f32 / 2.0;
    let center_x = x as f32 + radius;
    let center_y = y as f32 + radius;
    let progress = std::f32::consts::TAU * percent as f32 / 100.0;
    for current_y in y..y.saturating_add(diameter) {
        for current_x in x..x.saturating_add(diameter) {
            let dx = current_x as f32 + PIXEL_CENTER_OFFSET - center_x;
            let dy = current_y as f32 + PIXEL_CENTER_OFFSET - center_y;
            let distance = dx.hypot(dy);
            let in_shape = if filled {
                distance <= radius
            } else {
                distance <= radius && distance >= (radius - 2.0).max(0.0)
            };
            if !in_shape {
                continue;
            }
            let angle =
                (dy.atan2(dx) + std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU);
            canvas.set(
                current_x,
                current_y,
                if angle <= progress {
                    foreground
                } else {
                    palette.code_background
                },
            );
        }
    }
}

fn tone_color(tone: UiTone, palette: UiTreeCanvasPalette) -> u32 {
    match tone {
        UiTone::Neutral => palette.visual.accent,
        UiTone::Accent => palette.visual.hover_border,
        UiTone::Success => SUCCESS_COLOR,
        UiTone::Warning => WARNING_COLOR,
        UiTone::Danger => palette.danger_accent,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use katana_ui_core::render_model::{UiDimension, UiInteractionState, UiNodeKind};
    use katana_ui_core::theme::ThemeSnapshot;

    fn progress(kind: &str, tone: UiTone) -> UiNode {
        UiNode::new(UiNodeKind::ProgressBar, "progress")
            .progress(true, 50)
            .tone(tone)
            .interaction(UiInteractionState {
                value: kind.to_owned(),
                ..UiInteractionState::default()
            })
    }

    #[test]
    fn default_linear_and_radial_progress_use_documented_numeric_dimensions() {
        assert_eq!(
            (DEFAULT_LINEAR_WIDTH, DEFAULT_LINEAR_HEIGHT),
            progress_dimensions(&progress("Linear", UiTone::Neutral))
        );
        assert_eq!(
            (DEFAULT_DIAMETER, DEFAULT_DIAMETER),
            progress_dimensions(&progress("Ring", UiTone::Neutral))
        );
        assert_eq!(
            (DEFAULT_DIAMETER, DEFAULT_DIAMETER),
            progress_dimensions(&progress("Pie", UiTone::Neutral))
        );
    }

    #[test]
    fn success_and_warning_progress_paint_their_semantic_foreground_pixels() {
        let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
        for (tone, expected) in [
            (UiTone::Success, SUCCESS_COLOR),
            (UiTone::Warning, WARNING_COLOR),
        ] {
            let node = progress("Linear", tone);
            let mut canvas = Canvas::new(
                DEFAULT_LINEAR_WIDTH,
                DEFAULT_LINEAR_HEIGHT,
                palette.background,
            );
            let mut y = 0;
            UiTreeProgressRenderer::draw(&mut canvas, &node, 0, &mut y, palette);
            assert_eq!(DEFAULT_LINEAR_HEIGHT, y);
            assert!(
                canvas.pixels().contains(&expected),
                "{tone:?} must paint its semantic color"
            );
        }
    }

    #[test]
    fn explicit_progress_dimensions_and_danger_color_are_preserved() {
        let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
        let node = progress("Linear", UiTone::Danger)
            .width(UiDimension::px(32))
            .height(UiDimension::px(8));
        assert_eq!((32, 8), progress_dimensions(&node));
        let mut canvas = Canvas::new(32, 8, palette.background);
        let mut y = 0;
        UiTreeProgressRenderer::draw(&mut canvas, &node, 0, &mut y, palette);
        assert_eq!(8, y);
        assert_eq!(
            32 * 8 / 2,
            canvas
                .pixels()
                .iter()
                .filter(|&&p| p == palette.danger_accent)
                .count()
        );
        assert_eq!(palette.code_background, canvas.pixels()[31]);
    }
}

#[cfg(test)]
#[path = "ui_tree_canvas_progress_coverage_tests.rs"]
mod coverage_tests;
