use super::{
    Digest, EguiStatusBarAdapter, EguiStatusBarError, LINE_HEIGHT_MULTIPLIER, LogicalRasterExtent,
    PlatformTextRasterRequest, Sha256, StatusBarLabelRasterEvidence, StatusBarPaint,
    StatusBarPaintOperation, StatusBarPaintOperationKind, StatusBarPaintPlan,
    StatusBarPaintTexture, StatusBarRenderStyle, UiTextSpan, UiTextSpanStyle, UiTone,
};

impl EguiStatusBarAdapter {
    pub(super) fn append_label_texture(
        &mut self,
        ui: &egui::Ui,
        bounds: egui::Rect,
        tone: UiTone,
        style: &StatusBarRenderStyle,
        label: String,
        paint_plan: &mut StatusBarPaintPlan,
    ) -> Result<(), EguiStatusBarError> {
        if label.is_empty() {
            return Ok(());
        }
        let scale = ui.ctx().pixels_per_point();
        let tone = StatusBarPaint::tone_color(tone, style.neutral_text_rgba);
        let raster = self.text_rasterizer.rasterize(&PlatformTextRasterRequest {
            spans: UiTextSpan::emoji_marked_spans(
                &label,
                UiTextSpanStyle {
                    color_rgba: tone,
                    ..UiTextSpanStyle::default()
                },
            ),
            font: style.font.clone(),
            fallback_color_rgba: tone,
            line_height_px: style.font.size * LINE_HEIGHT_MULTIPLIER,
            max_width_px: None,
            scale_factor: scale,
        })?;
        let pixels: Vec<u8> = raster.rgba_pixels.iter().flatten().copied().collect();
        let fingerprint = hex::encode(Sha256::digest(label.as_bytes()));
        let raster_fingerprint = hex::encode(Sha256::digest(&pixels));
        let identity = format!(
            "status-bar-label:{fingerprint}:{:?}:{scale}:{raster_fingerprint}",
            style.font
        );
        self.last_label_rasters.push(StatusBarLabelRasterEvidence {
            label_fingerprint: fingerprint,
            width: raster.width as u32,
            height: raster.height as u32,
            chromatic_pixel_count: raster.chromatic_pixel_count(),
            sha256: raster_fingerprint,
        });
        let (width, height) = LogicalRasterExtent::size(&raster, scale);
        let image =
            egui::Rect::from_center_size(bounds.center(), egui::vec2(width as f32, height as f32));
        paint_plan.operations.push(StatusBarPaintOperation {
            clip_bounds: StatusBarPaint::ui_rect(bounds),
            kind: StatusBarPaintOperationKind::Texture {
                bounds: StatusBarPaint::ui_rect(image),
                texture: StatusBarPaintTexture {
                    identity,
                    width: raster.width as u32,
                    height: raster.height as u32,
                    rgba_pixels: pixels,
                },
            },
        });
        Ok(())
    }

    pub(in super::super) fn raster_width(
        &mut self,
        label: &str,
        style: &StatusBarRenderStyle,
    ) -> Result<f32, EguiStatusBarError> {
        let raster = self.text_rasterizer.rasterize(&PlatformTextRasterRequest {
            spans: UiTextSpan::emoji_marked_spans(label, UiTextSpanStyle::default()),
            font: style.font.clone(),
            fallback_color_rgba: style.neutral_text_rgba,
            line_height_px: style.font.size * LINE_HEIGHT_MULTIPLIER,
            max_width_px: None,
            scale_factor: 1.0,
        })?;
        Ok(raster.width as f32 + style.segment_padding_px as f32 * 2.0)
    }
}
