use super::{
    KucBounds, KucCaretObservation, KucRgbaCropEvidence, KucUnicodeColorGlyphEvidence,
    KucUnicodeColorGlyphEvidenceOptions, PlatformTextRasterConfig, RGBA_CHANNEL_COUNT, UiRect,
};

impl Default for KucUnicodeColorGlyphEvidenceOptions {
    fn default() -> Self {
        Self {
            root_identity: "kuc.unicode-color-glyph-evidence".to_string(),
            config: PlatformTextRasterConfig::default(),
        }
    }
}

impl KucCaretObservation {
    #[must_use]
    pub fn from_ui_rect(bounds: UiRect) -> Self {
        Self {
            bounds: KucBounds::from_ui_rect(bounds),
        }
    }
}

impl KucBounds {
    #[must_use]
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    #[must_use]
    pub fn from_ui_rect(rect: UiRect) -> Self {
        Self::new(
            rect.x.max(0) as u32,
            rect.y.max(0) as u32,
            rect.width,
            rect.height,
        )
    }
}

impl KucRgbaCropEvidence {
    #[must_use]
    pub fn new(bounds: KucBounds, pixels: Vec<[u8; RGBA_CHANNEL_COUNT]>) -> Self {
        Self { bounds, pixels }
    }
}

impl KucUnicodeColorGlyphEvidence {
    #[must_use = "serialize the evidence before writing it"]
    pub fn canonical_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    #[must_use]
    pub fn artifact_sha256(&self) -> &str {
        &self.artifact_sha256
    }
}
