use super::canvas::Canvas;

use super::text::{RichTextStyle, TextRenderer, TextVerticalBox};

use super::text_test_support::{
    ALIGN_BOX_HEIGHT, BACKGROUND, CANVAS_HEIGHT, CANVAS_WIDTH, MAX_CENTER_DELTA,
    MAX_CODE_GLYPH_CENTER_DELTA, SMALL_CODE_BOX_HEIGHT, SMALL_CODE_TEXT_SIZE, TEXT, TEXT_SIZE,
    TEXT_X, TEXT_Y, WIDGET_LABEL_BOX_HEIGHT, WIDGET_LABEL_TEXT_SIZE, centered_text_delta,
    centered_text_delta_with_size,
};

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::theme::FontFamily;

#[test]
fn measured_width_matches_drawn_ink_right_edge() -> Result<(), String> {
    let facade = UiCoreFacade::default();
    let renderer = TextRenderer::load(&facade, "body");
    let samples = ["abcdefb", "typed 日本語", "emoji 🔷"];

    for sample in samples {
        let mut canvas = Canvas::new(CANVAS_WIDTH, CANVAS_HEIGHT, BACKGROUND);
        renderer.draw(&mut canvas, sample, TEXT_X, TEXT_Y, TEXT_SIZE, TEXT);
        let measured_width = renderer.measure_width(sample, TEXT_SIZE);
        let right =
            ink_right_edge(&canvas).ok_or_else(|| "text should render pixels".to_string())?;

        assert_eq!(
            TEXT_X + measured_width - 1,
            right,
            "{sample} measured width should match ink edge"
        );
    }
    Ok(())
}

#[test]
fn resolves_default_and_code_font_roles_from_theme() {
    let facade = UiCoreFacade::default();
    let default_renderer = TextRenderer::load(&facade, facade.default_font_role());
    let code_renderer = TextRenderer::load(&facade, "code");
    let shortcut_renderer = TextRenderer::load(&facade, "shortcut");

    assert_eq!(FontFamily::Proportional, default_renderer.font_family());
    assert_eq!(FontFamily::Monospace, code_renderer.font_family());
    assert_eq!(FontFamily::Monospace, shortcut_renderer.font_family());
}

fn ink_right_edge(canvas: &Canvas) -> Option<usize> {
    canvas
        .pixels()
        .iter()
        .enumerate()
        .filter_map(|(index, pixel)| {
            if *pixel == BACKGROUND {
                return None;
            }
            Some(index % canvas.width())
        })
        .max()
}

#[test]
fn italic_rich_line_reuses_the_raster_cache() {
    let facade = UiCoreFacade::default();
    let renderer = TextRenderer::load(&facade, "body");
    let mut canvas = Canvas::new(CANVAS_WIDTH, CANVAS_HEIGHT, BACKGROUND);
    let spans = [renderer.rich_line_span(
        "italic cache",
        RichTextStyle::new(TEXT_SIZE, TEXT).italic(true),
    )];

    renderer.draw_rich_line_signed(&mut canvas, &spans, 0, TEXT_Y);
    let first = renderer.cache_stats();
    renderer.draw_rich_line_signed(&mut canvas, &spans, 0, TEXT_Y);
    let second = renderer.cache_stats();

    assert_eq!(first.raster_misses, second.raster_misses);
    assert!(canvas.non_background_pixels(BACKGROUND) > 0);
}

#[test]
fn signed_text_recording_rejects_negative_origins_and_empty_runs() {
    let facade = UiCoreFacade::default();
    let renderer = TextRenderer::load(&facade, "body");
    let mut canvas = Canvas::new(CANVAS_WIDTH, CANVAS_HEIGHT, BACKGROUND);

    renderer.draw_signed_styled(
        &mut canvas,
        "outside",
        -1,
        TEXT_Y,
        RichTextStyle::new(TEXT_SIZE, TEXT),
    );
    renderer.draw_rich_line_signed(&mut canvas, &[], 0, TEXT_Y);

    assert!(canvas.text_runs().is_empty());
}

#[path = "text_tests/text_emoji_japanese.rs"]
mod text_emoji_japanese;
