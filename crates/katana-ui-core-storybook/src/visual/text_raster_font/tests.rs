use super::*;

#[test]
fn proportional_text_uses_export_surface_default_family() {
    assert_eq!(
        Family::SansSerif,
        family_for_text(FontFamily::Proportional, "KatanA", false)
    );
}

#[test]
fn document_body_text_uses_katana_preview_family() {
    let font = FontToken {
        name: DOCUMENT_BODY_FONT_ROLE.to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    };

    assert_eq!(
        Family::Name(MARKDOWN_PROPORTIONAL_FONT_FAMILY),
        family_for_font(&font, "KatanA", false)
    );
}

#[test]
fn document_body_text_uses_katana_preview_light_weight() {
    let font = FontToken {
        name: DOCUMENT_BODY_FONT_ROLE.to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    };

    assert_eq!(
        KATANA_MARKDOWN_PROPORTIONAL_WEIGHT,
        weight_for_font(&font, false)
    );
}

#[test]
fn document_body_bold_text_keeps_bold_weight() {
    let font = FontToken {
        name: DOCUMENT_BODY_FONT_ROLE.to_string(),
        family: FontFamily::Proportional,
        size: 14.0,
        weight: 700,
    };

    assert_eq!(700, weight_for_font(&font, false));
}

#[test]
fn monospace_ascii_uses_export_surface_monospace_family() {
    assert_eq!(
        Family::Monospace,
        family_for_text(FontFamily::Monospace, "fn main() {}", false)
    );
}

#[test]
fn document_code_text_uses_katana_preview_monospace_family() {
    let font = FontToken {
        name: DOCUMENT_CODE_FONT_ROLE.to_string(),
        family: FontFamily::Monospace,
        size: 12.0,
        weight: 400,
    };

    assert_eq!(
        Family::Name(MARKDOWN_MONOSPACE_FONT_FAMILY),
        family_for_font(&font, "fn main() {}", false)
    );
}

#[test]
fn emoji_text_uses_os_emoji_family() {
    assert_eq!(
        Family::Name(APPLE_COLOR_EMOJI_FONT_FAMILY),
        family_for_text(FontFamily::Proportional, "🌏", true)
    );
}
