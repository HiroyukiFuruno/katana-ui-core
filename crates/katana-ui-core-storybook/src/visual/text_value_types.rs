impl RichTextStyle {
    pub(crate) const fn new(size: f32, color: u32) -> Self {
        Self {
            size,
            color,
            bold: false,
            italic: false,
            emoji: false,
            raster_vertical_scale: 1.0,
        }
    }

    pub(crate) const fn bold(mut self, value: bool) -> Self {
        self.bold = value;
        self
    }

    pub(crate) const fn italic(mut self, value: bool) -> Self {
        self.italic = value;
        self
    }

    pub(crate) const fn emoji(mut self, value: bool) -> Self {
        self.emoji = value;
        self
    }

    pub(crate) const fn raster_vertical_scale(mut self, value: f32) -> Self {
        self.raster_vertical_scale = value;
        self
    }
}

impl TextBox {
    pub(crate) const fn new(x: usize, y: usize, width: usize, height: usize) -> Self {
        Self {
            x,
            y,
            width,
            height,
            horizontal_align: TextHorizontalAlign::Start,
            vertical_align: TextVerticalAlign::Top,
        }
    }

    pub(crate) const fn centered(x: usize, y: usize, width: usize, height: usize) -> Self {
        Self::new(x, y, width, height)
            .justify_content(TextHorizontalAlign::Center)
            .align_items(TextVerticalAlign::Center)
    }

    pub(crate) const fn justify_content(mut self, align: TextHorizontalAlign) -> Self {
        self.horizontal_align = align;
        self
    }

    pub(crate) const fn align_items(mut self, align: TextVerticalAlign) -> Self {
        self.vertical_align = align;
        self
    }
}

impl TextVerticalBox {
    pub(crate) const fn new(y: usize, height: f32) -> Self {
        Self { y, height }
    }
}

fn resolve_font(facade: &UiCoreFacade, role: &str) -> FontToken {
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

#[cfg(test)]
mod tests {
    use super::*;
    use katana_ui_core::theme::ThemeSnapshot;

    #[test]
    fn scale_and_font_resolution_cover_invalid_and_empty_theme_fallbacks() {
        assert_eq!(1.0, normalized_scale_factor(f32::NAN));
        assert_eq!(1.0, normalized_scale_factor(0.5));
        assert_eq!(2.0, normalized_scale_factor(2.0));

        let mut theme = ThemeSnapshot::dark();
        theme.fonts.clear();
        let font = resolve_font(&UiCoreFacade::new(theme), "missing");
        assert_eq!(FALLBACK_FONT_NAME, font.name);
        assert_eq!(FontFamily::Proportional, font.family);
        assert_eq!(FALLBACK_FONT_SIZE, font.size);
        assert_eq!(REGULAR_WEIGHT, font.weight);
    }
}
