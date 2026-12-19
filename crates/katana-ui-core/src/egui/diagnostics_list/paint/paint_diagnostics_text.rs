use super::{
    ALPHA_CHANNEL_INDEX, COLOR_CHANNEL_COUNT, CodeDiffLineKind, DIAGNOSTICS_SMALL_INSET,
    DIAGNOSTICS_TEXT_LINE_HEIGHT_SCALE, DiagnosticsListPaintOperation,
    DiagnosticsListPaintOperationKind, DiagnosticsListPaintPlan, DiagnosticsListPaintTexture,
    DiagnosticsListRasterEvidence, DiagnosticsListStyle, DiagnosticsPaint, Digest,
    EguiDiagnosticsListAdapter, EguiDiagnosticsListError, LogicalRasterExtent,
    PlatformTextRasterRequest, Sha256, UiRect, UiTextSpan, UiTextSpanStyle,
};

impl DiagnosticsPaint {
    pub(crate) fn fill(
        clip_bounds: UiRect,
        bounds: UiRect,
        color_rgba: [u8; COLOR_CHANNEL_COUNT],
    ) -> DiagnosticsListPaintOperation {
        DiagnosticsListPaintOperation {
            clip_bounds,
            kind: DiagnosticsListPaintOperationKind::Fill { bounds, color_rgba },
        }
    }

    #[must_use]
    pub(crate) fn egui_rect(rect: UiRect) -> egui::Rect {
        egui::Rect::from_min_size(
            egui::pos2(rect.x as f32, rect.y as f32),
            egui::vec2(rect.width as f32, rect.height as f32),
        )
    }

    #[must_use]
    pub(crate) fn ui_rect(rect: egui::Rect) -> UiRect {
        UiRect::new(
            rect.min.x.round() as i32,
            rect.min.y.round() as i32,
            rect.width().round().max(0.0) as u32,
            rect.height().round().max(0.0) as u32,
        )
    }

    #[must_use]
    pub(crate) fn color(rgba: [u8; COLOR_CHANNEL_COUNT]) -> egui::Color32 {
        egui::Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[ALPHA_CHANNEL_INDEX])
    }
}

impl EguiDiagnosticsListAdapter {
    pub(in super::super) fn paint_text(
        &mut self,
        plan: &mut DiagnosticsListPaintPlan,
        bounds: egui::Rect,
        text: &str,
        style: &DiagnosticsListStyle,
        scale: f32,
    ) -> Result<(), EguiDiagnosticsListError> {
        let raster = self.text_rasterizer.rasterize(&diagnostics_text_request(
            text,
            style,
            Some(bounds.width()),
            scale,
        ))?;
        let pixels: Vec<u8> = raster.rgba_pixels.iter().flatten().copied().collect();
        let pixel_hash = hex::encode(Sha256::digest(&pixels));
        self.raster_evidence.push(DiagnosticsListRasterEvidence {
            text: text.to_string(),
            width: raster.width as u32,
            height: raster.height as u32,
            chromatic_pixel_count: raster.chromatic_pixel_count(),
            sha256: pixel_hash.clone(),
        });
        let (width, height) = LogicalRasterExtent::size(&raster, scale);
        let image = egui::Rect::from_min_size(
            bounds.left_top() + egui::vec2(DIAGNOSTICS_SMALL_INSET, DIAGNOSTICS_SMALL_INSET),
            egui::vec2(width as f32, height as f32),
        );
        plan.operations.push(DiagnosticsListPaintOperation {
            clip_bounds: DiagnosticsPaint::ui_rect(bounds),
            kind: DiagnosticsListPaintOperationKind::Texture {
                bounds: DiagnosticsPaint::ui_rect(image),
                texture: DiagnosticsListPaintTexture {
                    identity: format!(concat!("diagnostics-text:", "{}"), pixel_hash),
                    width: raster.width as u32,
                    height: raster.height as u32,
                    rgba_pixels: pixels,
                },
            },
        });
        Ok(())
    }

    pub(in super::super) fn paint_preview(
        &mut self,
        plan: &mut DiagnosticsListPaintPlan,
        viewport: egui::Rect,
        bounds: egui::Rect,
        preview: &crate::molecule::DiagnosticFixPreview,
        style: &DiagnosticsListStyle,
        scale: f32,
    ) -> Result<(), EguiDiagnosticsListError> {
        let lines = preview.diff.lines();
        if lines.is_empty() {
            self.paint_text(plan, bounds, "差分なし", style, scale)?;
            return Ok(());
        }
        for (line_index, line) in lines.iter().enumerate() {
            let line_bounds = egui::Rect::from_min_size(
                egui::pos2(
                    bounds.left(),
                    bounds.top() + line_index as f32 * style.preview_line_height,
                ),
                egui::vec2(bounds.width(), style.preview_line_height),
            );
            let line_color = match line.kind {
                CodeDiffLineKind::Added => style.preview_added,
                CodeDiffLineKind::Removed => style.preview_removed,
                CodeDiffLineKind::Context | CodeDiffLineKind::Placeholder => style.preview_context,
            };
            plan.operations.push(DiagnosticsPaint::fill(
                DiagnosticsPaint::ui_rect(viewport),
                DiagnosticsPaint::ui_rect(line_bounds),
                line_color,
            ));
            let old_number = line
                .old_number
                .map_or_else(|| "    ".to_string(), |value| format!("{value:>4}"));
            let new_number = line
                .new_number
                .map_or_else(|| "    ".to_string(), |value| format!("{value:>4}"));
            let prefix = match line.kind {
                CodeDiffLineKind::Added => "+",
                CodeDiffLineKind::Removed => "-",
                CodeDiffLineKind::Context => " ",
                CodeDiffLineKind::Placeholder => "…",
            };
            let line_text = format!("{old_number} {new_number} {prefix} {}", line.text);
            self.paint_text(plan, line_bounds, &line_text, style, scale)?;
        }
        Ok(())
    }
}

pub(in super::super) fn diagnostics_text_request(
    text: &str,
    style: &DiagnosticsListStyle,
    max_width_px: Option<f32>,
    scale: f32,
) -> PlatformTextRasterRequest {
    PlatformTextRasterRequest {
        spans: UiTextSpan::emoji_marked_spans(
            text,
            UiTextSpanStyle {
                color_rgba: style.text,
                ..UiTextSpanStyle::default()
            },
        ),
        font: style.font.clone(),
        fallback_color_rgba: style.text,
        line_height_px: style.font.size * DIAGNOSTICS_TEXT_LINE_HEIGHT_SCALE,
        max_width_px,
        scale_factor: scale,
    }
}
