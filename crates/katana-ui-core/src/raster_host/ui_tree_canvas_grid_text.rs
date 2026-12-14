use crate::raster_host::text::TextRenderer;
use katana_ui_core::render_model::{UiGridCellAppearance, UiGridWrapMode};
use unicode_segmentation::UnicodeSegmentation;

pub(super) const CELL_TEXT_INSET_PX: usize = 3;
const DEFAULT_TEXT_SIZE_PX: f32 = 14.0;

pub(super) fn font_size(appearance: &UiGridCellAppearance) -> f32 {
    if appearance.font_size_px == 0 {
        DEFAULT_TEXT_SIZE_PX
    } else {
        f32::from(appearance.font_size_px)
    }
}

pub(super) fn lines(
    renderer: &TextRenderer,
    text: &str,
    appearance: &UiGridCellAppearance,
    width: usize,
) -> Vec<String> {
    if !appearance.wrap_text {
        return vec![text.to_owned()];
    }
    let available = width.saturating_sub(CELL_TEXT_INSET_PX * 2).max(1);
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut result = Vec::new();
    for paragraph in normalized.split('\n') {
        let segments: Vec<&str> = match appearance.wrap_mode {
            UiGridWrapMode::Word => paragraph.split_word_bounds().collect(),
            UiGridWrapMode::Grapheme => paragraph.graphemes(true).collect(),
        };
        let mut line = String::new();
        for segment in segments {
            let candidate = format!("{line}{segment}");
            if !line.is_empty()
                && renderer.measure_width(&candidate, font_size(appearance)) > available
            {
                result.push(std::mem::take(&mut line));
            }
            if renderer.measure_width(segment, font_size(appearance)) > available {
                push_graphemes(
                    renderer,
                    segment,
                    font_size(appearance),
                    available,
                    &mut line,
                    &mut result,
                );
            } else {
                line.push_str(segment);
            }
        }
        result.push(line);
    }
    result
}

fn push_graphemes(
    renderer: &TextRenderer,
    segment: &str,
    size: f32,
    available: usize,
    line: &mut String,
    result: &mut Vec<String>,
) {
    for grapheme in segment.graphemes(true) {
        let candidate = format!("{line}{grapheme}");
        if !line.is_empty() && renderer.measure_width(&candidate, size) > available {
            result.push(std::mem::take(line));
        }
        line.push_str(grapheme);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use katana_ui_core::facade::UiCoreFacade;

    #[test]
    fn wrapping_preserves_graphemes_and_explicit_empty_lines() {
        let renderer = TextRenderer::load(&UiCoreFacade::default(), "body");
        let appearance = UiGridCellAppearance {
            wrap_text: true,
            wrap_mode: UiGridWrapMode::Grapheme,
            ..Default::default()
        };
        let source = "e\u{301}e\u{301}\r\n\r\nend";
        let wrapped = lines(&renderer, source, &appearance, 16);
        assert!(wrapped.iter().all(|line| !line.starts_with('\u{301}')));
        assert!(wrapped.iter().any(String::is_empty));
        assert_eq!(wrapped.concat(), "e\u{301}e\u{301}end");
        let unwrapped = UiGridCellAppearance {
            wrap_text: false,
            ..appearance
        };
        assert_eq!(lines(&renderer, source, &unwrapped, 16), [source]);
    }

    #[test]
    fn public_line_count_uses_the_same_role_and_width_as_grid_layout() {
        let canvas_renderer = crate::raster_host::UiTreeCanvasRenderer::new(
            katana_ui_core::theme::ThemeSnapshot::light(),
        );
        for role in ["", "document-body", "document-export-body", "code"] {
            let appearance = UiGridCellAppearance {
                wrap_text: true,
                wrap_mode: UiGridWrapMode::Grapheme,
                font_role: role.to_owned(),
                ..Default::default()
            };
            let expected = lines(
                canvas_renderer.grid_text_renderer(role),
                "one two three\r\nfour",
                &appearance,
                52,
            );
            assert_eq!(
                canvas_renderer.grid_cell_line_count("one two three\r\nfour", &appearance, 52),
                expected.len()
            );
            assert!(expected.len() > 1);
        }
        let unwrapped = UiGridCellAppearance::default();
        assert_eq!(
            canvas_renderer.grid_cell_line_count("one\r\n\ntwo", &unwrapped, 52),
            3
        );
    }

    #[test]
    fn word_wrap_handles_long_words_empty_lines_and_configured_size() {
        let renderer = TextRenderer::load(&UiCoreFacade::default(), "body");
        let appearance = UiGridCellAppearance {
            wrap_text: true,
            font_size_px: 16,
            ..Default::default()
        };
        let wrapped = lines(
            &renderer,
            "alpha supercalifragilistic\n\nlast",
            &appearance,
            48,
        );
        assert!(wrapped.len() > 4);
        assert!(wrapped.iter().any(String::is_empty));
        assert_eq!(wrapped.concat(), "alpha supercalifragilisticlast");
        assert_eq!(font_size(&appearance), 16.0);
        assert_eq!(lines(&renderer, "", &appearance, 48), [""]);
    }
}
