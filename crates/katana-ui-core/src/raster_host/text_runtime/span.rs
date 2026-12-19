use super::{
    CODE_FONT_ROLE, FALLBACK_FONT_NAME, FALLBACK_FONT_SIZE, FontFamily, FontToken, OPAQUE_ALPHA,
    REGULAR_WEIGHT, RGBA_CHANNEL_MASK, RGBA_COMPONENT_COUNT, RGBA_GREEN_BIT_SHIFT,
    RGBA_RED_BIT_SHIFT, RichTextLineSpan, RichTextStyle, SHORTCUT_FONT_ROLE, TextRenderer,
    UiCoreFacade, UiTextSpan, UiTextSpanStyle,
};

impl TextRenderer {
    pub(crate) fn rich_line_span(
        &self,
        text: impl Into<String>,
        style: RichTextStyle,
    ) -> RichTextLineSpan {
        RichTextLineSpan {
            text: text.into(),
            style,
        }
    }

    pub(in super::super) fn normalized_scale_factor(scale_factor: f32) -> f32 {
        if scale_factor.is_finite() && scale_factor >= 1.0 {
            scale_factor
        } else {
            1.0
        }
    }
}

pub(in super::super) fn ui_span(text: &str, style: RichTextStyle) -> UiTextSpan {
    UiTextSpan {
        text: text.to_string(),
        style: UiTextSpanStyle {
            bold: style.bold,
            italic: style.italic,
            monospace: style.monospace,
            underline: false,
            strikethrough: false,
            highlight: false,
            current_highlight: false,
            inline_code: false,
            inline_math: false,
            emoji: style.emoji,
            color_rgba: packed_rgba(style.color),
        },
        link_target: String::new(),
    }
}

pub(super) fn packed_rgba(color: u32) -> [u8; RGBA_COMPONENT_COUNT] {
    [
        ((color >> RGBA_RED_BIT_SHIFT) & RGBA_CHANNEL_MASK) as u8,
        ((color >> RGBA_GREEN_BIT_SHIFT) & RGBA_CHANNEL_MASK) as u8,
        (color & RGBA_CHANNEL_MASK) as u8,
        OPAQUE_ALPHA,
    ]
}

pub(in super::super) fn resolve_font(facade: &UiCoreFacade, role: &str) -> FontToken {
    if let Some(font) = facade.theme().font(role) {
        return font.clone();
    }
    if role == SHORTCUT_FONT_ROLE
        && let Some(font) = facade.theme().font(CODE_FONT_ROLE)
    {
        return font.clone();
    }
    if let Some(font) = facade.font(facade.default_font_role()) {
        return font.clone();
    }
    FontToken {
        name: FALLBACK_FONT_NAME.to_string(),
        family: FontFamily::Proportional,
        size: FALLBACK_FONT_SIZE,
        weight: REGULAR_WEIGHT,
    }
}
