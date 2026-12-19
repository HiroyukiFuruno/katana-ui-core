use super::*;

use crate::raster_host::text::TextRenderer;

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::render_model::{UiNode, UiNodeKind, UiTextSpanStyle};

use katana_ui_core::text_raster::{PlatformTextFaceSelection, PlatformTextRasterConfig};

use katana_ui_core::theme::ThemeSnapshot;

fn assert_combined_fragments_are_visually_distinct(
    base: &PositionedSpan,
    combining: &PositionedSpan,
) {
    assert_eq!(base.shaping_run_index, combining.shaping_run_index);
    assert!(base.width > 0 && combining.width > 0);
    let base_precedes_combining = base.x.saturating_add(base.width as isize) <= combining.x;
    let combining_precedes_base = combining.x.saturating_add(combining.width as isize) <= base.x;
    assert!(
        base_precedes_combining || combining_precedes_base,
        "styled fragments inside one grapheme must retain distinct decoration and link ranges"
    );
}

fn assert_rlo_inline_code_context(code: &PositionedSpan) {
    assert_eq!("CODE", code.span.text);
    assert_eq!(
        Some("\u{202e}".to_owned()),
        code.bidi_context
            .as_ref()
            .map(|context| context.prefix.clone())
    );
    assert_eq!(
        Some("\u{202c}".to_owned()),
        code.bidi_context
            .as_ref()
            .map(|context| context.suffix.clone())
    );
    assert!(
        code.resolved_rtl,
        "the code fragment must retain the RLO level"
    );
}

#[path = "tests/fragments_grapheme_fragment.rs"]
mod fragments_grapheme_fragment;

#[path = "tests/bidi_fragments_has.rs"]
mod bidi_fragments_has;
